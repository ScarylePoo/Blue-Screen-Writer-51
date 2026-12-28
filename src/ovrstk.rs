//! Overstrike: several characters printed on top of each other, each
//! with attributes of its own (`[Ovrstk:[SUBSCPT][BOLD].[bold][subscpt]H]`
//! is an H with a dot below).
//!
//! The content of `Fmt::Ovrstk` is a string: the characters, and between
//! them one private character per attribute code (`ON + n` turns
//! attribute `n` of `Attr::ALL` on, `OFF + n` turns it off).  A string
//! without such characters is the plain overstrike of older files.

use crate::doc::{Attr, AttrSet, Code, El};
use crate::fmt::Fmt;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::screens::Next;
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};

/// First of the private characters that turn an attribute on / off.
const ON: u32 = 0xF5100;
const OFF: u32 = 0xF5140;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Ch(char),
    On(Attr),
    Off(Attr),
}

fn item(c: char) -> Item {
    let n = c as u32;
    let attr = |k: u32| Attr::ALL.get(k as usize).copied();
    match n {
        _ if (ON..ON + 0x40).contains(&n) => attr(n - ON).map_or(Item::Ch(' '), Item::On),
        _ if (OFF..OFF + 0x40).contains(&n) => attr(n - OFF).map_or(Item::Ch(' '), Item::Off),
        _ => Item::Ch(c),
    }
}

/// The content of an overstrike as characters and attribute codes.
pub fn items(s: &str) -> Vec<Item> {
    s.chars().map(item).collect()
}

/// … and back.
pub fn build(items: &[Item]) -> String {
    items
        .iter()
        .map(|i| match i {
            Item::Ch(c) => *c,
            Item::On(a) => char::from_u32(ON + *a as u32).unwrap_or(' '),
            Item::Off(a) => char::from_u32(OFF + *a as u32).unwrap_or(' '),
        })
        .collect()
}

/// What an item looks like in Reveal Codes and in the prompt.
fn shown(i: &Item) -> String {
    match i {
        Item::Ch(c) => c.to_string(),
        Item::On(a) => format!("[{}]", a.mnemonic()),
        Item::Off(a) => format!("[{}]", a.mnemonic().to_lowercase()),
    }
}

/// The content as Reveal Codes shows it: `[SUBSCPT][BOLD].[bold][subscpt]H`.
pub fn reveal(s: &str) -> String {
    items(s).iter().map(shown).collect()
}

/// The content from text as [`reveal`] writes it (`[BOLD]` turns bold on,
/// `[bold]` off; any other text stands for itself).
pub fn parse(text: &str) -> String {
    let mut out = vec![];
    let mut rest = text;
    'outer: while let Some(c) = rest.chars().next() {
        if c == '[' {
            if let Some(end) = rest.find(']') {
                let name = &rest[1..end];
                if let Some(a) = Attr::ALL.into_iter().find(|a| a.mnemonic() == name || a.mnemonic().to_lowercase() == name) {
                    out.push(if a.mnemonic() == name { Item::On(a) } else { Item::Off(a) });
                    rest = &rest[end + 1..];
                    continue 'outer;
                }
            }
        }
        out.push(item(c));
        rest = &rest[c.len_utf8()..];
    }
    build(&out)
}

/// The characters, each with the attributes it is printed in (`base`:
/// those of the text around the code).
pub fn chars(s: &str, base: AttrSet) -> Vec<(char, AttrSet)> {
    let mut a = base;
    let mut v = vec![];
    for i in items(s) {
        match i {
            Item::Ch(c) => v.push((c, a)),
            Item::On(x) => a.set(x, true),
            Item::Off(x) => a.set(x, base.has(x)),
        }
    }
    v
}

/// What the text screen shows: the last character, as 5.1 does.
pub fn last(s: &str, base: AttrSet) -> (char, AttrSet) {
    chars(s, base).last().copied().unwrap_or((' ', base))
}

// ------------------------------------------------------- single characters

/// Base letters and the characters they make with a combining mark.
#[rustfmt::skip]
const PRE: &[(char, &str, &str)] = &[
    ('\u{300}', "AEIOUaeiouÜüNnЕИеиĒēŌōWwÂâĂăÊêÔôƠơƯưYy", "ÀÈÌÒÙàèìòùǛǜǸǹЀЍѐѝḔḕṐṑẀẁẦầẰằỀềỒồỜờỪừỲỳ"),
    ('\u{301}', "AEIOUYaeiouyCcLlNnRrSsZzÜüGgÅåÆæØøГКгкÇçĒēÏïKkMmÕõŌōPpŨũWwÂâĂăÊêÔôƠơƯư", "ÁÉÍÓÚÝáéíóúýĆćĹĺŃńŔŕŚśŹźǗǘǴǵǺǻǼǽǾǿЃЌѓќḈḉḖḗḮḯḰḱḾḿṌṍṒṓṔṕṸṹẂẃẤấẮắẾếỐốỚớỨứ"),
    ('\u{302}', "AEIOUaeiouCcGgHhJjSsWwYyZzẠạẸẹỌọ", "ÂÊÎÔÛâêîôûĈĉĜĝĤĥĴĵŜŝŴŵŶŷẐẑẬậỆệỘộ"),
    ('\u{303}', "ANOanoIiUuVvÂâĂăEeÊêÔôƠơƯưYy", "ÃÑÕãñõĨĩŨũṼṽẪẫẴẵẼẽỄễỖỗỠỡỮữỸỹ"),
    ('\u{304}', "AaEeIiOoUuÜüÄäȦȧÆæǪǫÖöÕõȮȯYyИиУуGgḶḷṚṛ", "ĀāĒēĪīŌōŪūǕǖǞǟǠǡǢǣǬǭȪȫȬȭȰȱȲȳӢӣӮӯḠḡḸḹṜṝ"),
    ('\u{306}', "AaEeGgIiOoUuУИиуЖжАаЕеȨȩẠạ", "ĂăĔĕĞğĬĭŎŏŬŭЎЙйўӁӂӐӑӖӗḜḝẶặ"),
    ('\u{307}', "CcEeGgIZzAaOoBbDdFfHhMmNnPpRrSsŚśŠšṢṣTtWwXxYyſ", "ĊċĖėĠġİŻżȦȧȮȯḂḃḊḋḞḟḢḣṀṁṄṅṖṗṘṙṠṡṤṥṦṧṨṩṪṫẆẇẊẋẎẏẛ"),
    ('\u{308}', "AEIOUaeiouyYЕІеіАаӘәЖжЗзИиОоӨөЭэУуЧчЫыHhÕõŪūWwXxt", "ÄËÏÖÜäëïöüÿŸЁЇёїӒӓӚӛӜӝӞӟӤӥӦӧӪӫӬӭӰӱӴӵӸӹḦḧṎṏṺṻẄẅẌẍẗ"),
    ('\u{309}', "AaÂâĂăEeÊêIiOoÔôƠơUuƯưYy", "ẢảẨẩẲẳẺẻỂểỈỉỎỏỔổỞởỦủỬửỶỷ"),
    ('\u{30A}', "AaUuwy", "ÅåŮůẘẙ"),
    ('\u{30B}', "OoUuУу", "ŐőŰűӲӳ"),
    ('\u{30C}', "CcDdEeLlNnRrSsTtZzAaIiOoUuÜüGgKkƷʒjHh", "ČčĎďĚěĽľŇňŘřŠšŤťŽžǍǎǏǐǑǒǓǔǙǚǦǧǨǩǮǯǰȞȟ"),
    ('\u{30F}', "AaEeIiOoRrUuѴѵ", "ȀȁȄȅȈȉȌȍȐȑȔȕѶѷ"),
    ('\u{311}', "AaEeIiOoRrUu", "ȂȃȆȇȊȋȎȏȒȓȖȗ"),
    ('\u{31B}', "OoUu", "ƠơƯư"),
    ('\u{323}', "BbDdHhKkLlMmNnRrSsTtVvWwZzAaEeIiOoƠơUuƯưYy", "ḄḅḌḍḤḥḲḳḶḷṂṃṆṇṚṛṢṣṬṭṾṿẈẉẒẓẠạẸẹỊịỌọỢợỤụỰựỴỵ"),
    ('\u{324}', "Uu", "Ṳṳ"),
    ('\u{325}', "Aa", "Ḁḁ"),
    ('\u{326}', "SsTt", "ȘșȚț"),
    ('\u{327}', "CcGgKkLlNnRrSsTtEeDdHh", "ÇçĢģĶķĻļŅņŖŗŞşŢţȨȩḐḑḨḩ"),
    ('\u{328}', "AaEeIiUuOo", "ĄąĘęĮįŲųǪǫ"),
    ('\u{32D}', "DdEeLlNnTtUu", "ḒḓḘḙḼḽṊṋṰṱṶṷ"),
    ('\u{32E}', "Hh", "Ḫḫ"),
    ('\u{330}', "EeIiUu", "ḚḛḬḭṴṵ"),
    ('\u{331}', "BbDdKkLlNnRrTtZzh", "ḆḇḎḏḴḵḺḻṈṉṞṟṮṯẔẕẖ"),
];

/// Characters with a stroke through them (not a combining mark in Unicode).
const STROKES: &[(char, &str, &str)] = &[('/', "oOlLc=<>", "øØłŁ¢≠≮≯"), ('-', "dDhHtTLY", "đĐħĦŧŦ£¥")];

fn lookup(table: &[(char, &str, &str)], base: char, mark: char) -> Option<char> {
    let (_, bases, made) = table.iter().find(|t| t.0 == mark)?;
    made.chars().nth(bases.chars().position(|b| b == base)?)
}

/// The combining marks a character of an overstrike may stand for, the
/// likeliest first (`below`: it is a subscript, `above`: a superscript).
fn marks_of(c: char, below: bool, above: bool) -> &'static str {
    if below {
        return match c {
            '.' | '˙' | '\u{307}' => "\u{323}",
            '¨' | '"' | ':' | '\u{308}' => "\u{324}",
            '˚' | '°' | '\u{30A}' => "\u{325}",
            ',' => "\u{326}\u{327}",
            '¸' => "\u{327}",
            '˛' => "\u{328}",
            '^' | '\u{302}' => "\u{32D}",
            '˘' | '\u{306}' => "\u{32E}",
            '~' | '\u{303}' => "\u{330}",
            '¯' | '-' | '_' | '\u{304}' => "\u{331}",
            _ => "",
        };
    }
    match c {
        '´' | '\'' => "\u{301}",
        '`' => "\u{300}",
        '^' => "\u{302}",
        '~' => "\u{303}",
        '¯' => "\u{304}",
        '˘' => "\u{306}",
        '˙' => "\u{307}",
        '¨' | '"' => "\u{308}",
        '˚' | '°' => "\u{30A}",
        '˝' => "\u{30B}",
        'ˇ' => "\u{30C}",
        '¸' => "\u{327}",
        '˛' => "\u{328}",
        '.' if above => "\u{307}",
        '-' if above => "\u{304}",
        ',' if !above => "\u{327}\u{326}",
        '_' if !above => "\u{331}",
        '\u{300}' => "\u{300}",
        '\u{301}' => "\u{301}",
        '\u{302}' => "\u{302}",
        '\u{303}' => "\u{303}",
        '\u{304}' => "\u{304}",
        '\u{306}' => "\u{306}",
        '\u{307}' => "\u{307}",
        '\u{308}' => "\u{308}",
        '\u{30A}' => "\u{30A}",
        '\u{30B}' => "\u{30B}",
        '\u{30C}' => "\u{30C}",
        '\u{323}' => "\u{323}",
        '\u{327}' => "\u{327}",
        '\u{328}' => "\u{328}",
        '\u{331}' => "\u{331}",
        _ => "",
    }
}

/// The overstrike as ordinary text, when it is one base character with
/// marks that Unicode has as combining marks: the character made of them
/// where there is one (`H` over a subscript `.` is `Ḥ`), else the base
/// followed by the combining marks.  A mark may be a superscript or a
/// subscript (that says where it stands), bold or of another size; any
/// other attribute, or an attribute of the base, makes it no such text.
pub fn composed(s: &str) -> Option<String> {
    let cs = chars(s, AttrSet::default());
    if cs.len() < 2 {
        return None;
    }
    let allowed = [Attr::Superscript, Attr::Subscript, Attr::Bold, Attr::Fine, Attr::Small, Attr::Large, Attr::VeryLarge, Attr::ExtraLarge];
    let mark = |(c, a): (char, AttrSet)| {
        if a.iter().any(|x| !allowed.contains(&x)) {
            return "";
        }
        marks_of(c, a.has(Attr::Subscript), a.has(Attr::Superscript))
    };
    // (a stroke is no mark of its own: it makes a character with some letters)
    let stroke = |(c, a): (char, AttrSet)| a.is_empty() && matches!(c, '/' | '-');
    let bases: Vec<usize> = (0..cs.len()).filter(|&k| mark(cs[k]).is_empty() && !stroke(cs[k])).collect();
    let [b] = bases[..] else { return None };
    if !cs[b].1.is_empty() {
        return None;
    }
    let mut base = cs[b].0;
    let mut rest = String::new();
    for (k, &ca) in cs.iter().enumerate() {
        if k == b {
            continue;
        }
        let cand = mark(ca);
        if cand.is_empty() {
            base = lookup(STROKES, base, ca.0).filter(|_| rest.is_empty())?;
            continue;
        }
        match cand.chars().find_map(|m| lookup(PRE, base, m)).filter(|_| rest.is_empty()) {
            Some(made) => base = made,
            None => rest.push(cand.chars().next()?),
        }
    }
    Some(format!("{base}{rest}"))
}

/// The one character an overstrike can be replaced by, if Unicode has it.
pub fn single(s: &str) -> Option<char> {
    let t = composed(s)?;
    let mut it = t.chars();
    it.next().filter(|_| it.next().is_none())
}

/// The elements with every overstrike written out as text, for file
/// formats without such a thing: [`composed`] where that applies, else
/// the last character (what the screen shows).  `None`: nothing to do.
pub fn flatten(els: &[El]) -> Option<Vec<El>> {
    fn has(els: &[El]) -> bool {
        els.iter().any(|e| match e {
            El::Code(Code::Fmt(Fmt::Ovrstk(_))) => true,
            El::Code(Code::Note { els, .. } | Code::HeadFoot { els, .. }) => has(els),
            _ => false,
        })
    }
    fn walk(els: &[El]) -> Vec<El> {
        let mut v = Vec::with_capacity(els.len());
        for e in els {
            match e {
                El::Code(Code::Fmt(Fmt::Ovrstk(s))) => v.extend(text_of(s).chars().map(El::Ch)),
                El::Code(Code::Note { kind, els }) => v.push(El::Code(Code::Note { kind: *kind, els: walk(els) })),
                El::Code(Code::HeadFoot { which, occ, els }) => v.push(El::Code(Code::HeadFoot { which: *which, occ: *occ, els: walk(els) })),
                e => v.push(e.clone()),
            }
        }
        v
    }
    has(els).then(|| walk(els))
}

/// The document with its overstrikes written out ([`flatten`]), for the
/// writers of file formats that have no overstrike.
pub fn flat_doc(doc: &crate::doc::Document) -> Option<crate::doc::Document> {
    let els = flatten(&doc.els)?;
    let mut d = doc.clone();
    d.els = els;
    Some(d)
}

/// An overstrike as text: see [`flatten`].
pub fn text_of(s: &str) -> String {
    composed(s).unwrap_or_else(|| last(s, AttrSet::default()).0.to_string())
}

/// Word's field for an overstrike: `EQ \o\al(a,b)`, as pieces of field
/// code each with the attributes of its characters.
pub fn eq_field(s: &str, base: AttrSet) -> Vec<(String, AttrSet)> {
    let mut v = vec![(" EQ \\o\\al(".to_string(), base)];
    for (k, (c, a)) in chars(s, base).into_iter().enumerate() {
        if k > 0 {
            v.push((",".into(), base));
        }
        let t = if matches!(c, ',' | ';' | '(' | ')' | '\\') { format!("\\{c}") } else { c.to_string() };
        v.push((t, a));
    }
    v.push((")".into(), base));
    // (pieces with the same attributes as one)
    let mut out: Vec<(String, AttrSet)> = vec![];
    for (t, a) in v {
        match out.last_mut() {
            Some(l) if l.1 == a => l.0.push_str(&t),
            _ => out.push((t, a)),
        }
    }
    out
}

/// The overstrike of an `EQ \o(a,b)` field: its instruction as pieces of
/// text with their attributes (`base`: those of the text around it).
/// The elements may be separated by commas or semicolons; an element of
/// several characters gives its characters one after the other.
pub fn from_eq_field(pieces: &[(String, AttrSet)], base: AttrSet) -> Option<String> {
    let cs: Vec<(char, AttrSet)> = pieces.iter().flat_map(|(t, a)| t.chars().map(|c| (c, *a))).collect();
    let text: String = cs.iter().map(|c| c.0).collect();
    let t = text.trim_start();
    let lead = text.len() - t.len();
    if !t.get(..2).is_some_and(|h| h.eq_ignore_ascii_case("EQ")) {
        return None;
    }
    let lower = t.to_ascii_lowercase();
    let o = lower.find("\\o")?;
    let open = o + lower[o..].find('(')?;
    // (only the alignment switches may stand between \o and the bracket)
    if !lower[o + 2..open].split('\\').all(|p| matches!(p.trim(), "" | "al" | "ac" | "ar")) || !lower[2..o].trim().is_empty() {
        return None;
    }
    // (all ASCII up to here: bytes are characters)
    let mut k = lead + open + 1;
    let mut out = vec![];
    let mut cur = base;
    let mut depth = 0;
    let mut closed = false;
    while k < cs.len() {
        let (c, a) = cs[k];
        k += 1;
        let c = match c {
            // (a switch inside, as `\s\up8(x)`: more than an overstrike)
            '\\' if k < cs.len() && cs[k].0.is_ascii_alphabetic() => return None,
            '\\' if k < cs.len() => {
                k += 1;
                cs[k - 1].0
            }
            '(' => {
                depth += 1;
                c
            }
            ')' if depth == 0 => {
                closed = true;
                break;
            }
            ')' => {
                depth -= 1;
                c
            }
            ',' | ';' if depth == 0 => continue,
            c => c,
        };
        for x in Attr::ALL {
            if cur.has(x) != a.has(x) {
                out.push(if a.has(x) { Item::On(x) } else { Item::Off(x) });
            }
        }
        cur = a;
        out.push(Item::Ch(c));
    }
    for x in Attr::ALL {
        if cur.has(x) != base.has(x) {
            out.push(if base.has(x) { Item::On(x) } else { Item::Off(x) });
        }
    }
    (closed && out.iter().any(|i| matches!(i, Item::Ch(_)))).then(|| build(&out))
}

// ------------------------------------------------------------- the menu

/// The overstrike Edit works on: the next one from the cursor, or the one before it.
pub fn find(wp: &Wp) -> Option<usize> {
    let e = wp.ed_ref();
    let els = &e.doc.els;
    let is = |i: &usize| matches!(els[*i], El::Code(Code::Fmt(Fmt::Ovrstk(_))));
    (e.cursor.min(els.len())..els.len()).find(is).or_else(|| (0..e.cursor.min(els.len())).rev().find(is))
}

/// Overstrike: 0 Create, 1 Edit (the next one, or the one before the
/// cursor), 2 Convert to a single character (not in 5.1 or 6.x).
pub fn menu_do(wp: &mut Wp, k: usize) -> Next {
    let at = if k == 0 { None } else { Some(find(wp)) };
    if at == Some(None) {
        wp.flash("* Not found *");
        return None;
    }
    let at = at.flatten();
    let init = match at.map(|i| &wp.ed_ref().doc.els[i]) {
        Some(El::Code(Code::Fmt(Fmt::Ovrstk(s)))) => s.clone(),
        _ => String::new(),
    };
    if k == 2 {
        match (at, single(&init)) {
            (Some(i), Some(c)) => {
                let e = wp.ed();
                e.doc.els[i] = El::Ch(c);
                e.modified = true;
                e.relayout();
                wp.after_edit();
            }
            _ => wp.flash("* There is no single character for this overstrike *"),
        }
        return None;
    }
    Some(Box::new(OvrPrompt::new(k == 1, &init, move |wp, s| {
        let s = s?;
        let e = wp.ed();
        match at {
            Some(i) if matches!(e.doc.els.get(i), Some(El::Code(Code::Fmt(Fmt::Ovrstk(_))))) => {
                e.doc.els[i] = El::Code(Code::Fmt(Fmt::Ovrstk(s)));
                e.modified = true;
                e.relayout();
            }
            _ => e.insert_code(Code::Fmt(Fmt::Ovrstk(s))),
        }
        wp.after_edit();
        None
    })))
}

// ----------------------------------------------------------- the prompt

const SIZE: [(&str, &str, Attr); 7] = [
    ("Su~prscpt", "Superscript", Attr::Superscript),
    ("Su~bscpt", "Subscript", Attr::Subscript),
    ("~Fine", "Fine", Attr::Fine),
    ("~Small", "Small", Attr::Small),
    ("~Large", "Large", Attr::Large),
    ("~Vry Large", "Very Large", Attr::VeryLarge),
    ("~Ext Large", "Extra Large", Attr::ExtraLarge),
];
const APPEAR: [(&str, &str, Attr); 9] = [
    ("~Bold", "Bold", Attr::Bold),
    ("~Undln", "Underline", Attr::Underline),
    ("~Dbl Und", "Double Underline", Attr::DblUnderline),
    ("~Italc", "Italic", Attr::Italic),
    ("~Outln", "Outline", Attr::Outline),
    ("Sh~adw", "Shadow", Attr::Shadow),
    ("Sm ~Cap", "Small Capitals", Attr::SmallCaps),
    ("~Redln", "Redline", Attr::Redline),
    ("~Stkout", "Strikeout", Attr::Strikeout),
];

#[derive(Clone, Copy, PartialEq)]
enum Menu {
    None,
    /// 5.1: 1 Size; 2 Appearance; 3 Normal.  6.x: the box Overstrike
    /// Attributes before a group is chosen.
    Font,
    /// 5.1: the Size menu.  6.x: 1 Position.
    Size,
    Appear,
    /// 6.x only: 2 Size (Fine … Extra Large).
    Rel,
    /// 5.1, a note number style: the code menus of Shift-F8, the level
    /// shown (stylecodes.rs).
    Codes(u8),
}

/// The prompt of Create and Edit Overstrike: characters, and attribute
/// codes from Bold, Underline and the Font key, shown as `[BOLD]`.
pub struct OvrPrompt {
    edit: bool,
    pub items: Vec<Item>,
    pub pos: usize,
    menu: Menu,
    /// Compose: waiting for the first (`Some(None)`) or second character.
    compose: Option<Option<char>>,
    on_done: Option<Box<dyn FnOnce(&mut Wp, Option<String>) -> Next>>,
    /// Another field with the same keys (a style for note numbers): its
    /// 5.1 prompt, 6.x box title and field label, and the codes it holds
    /// besides attributes (a private character, how it shows, its key).
    other: Option<Other>,
    /// the focus of the 6.x box: 0 the characters, 1 Attributes, 2 OK, 3 Cancel
    focus: crate::dlg::Focus,
    /// the focus of the box Overstrike Attributes (6.x): its three groups
    /// and Cancel, or in an open group its choices and Cancel
    box_focus: crate::dlg::Focus,
}

pub struct Other {
    pub prompt: String,
    pub title: String,
    pub field: String,
    pub codes: &'static [(char, &'static str, Option<Func>)],
}

impl OvrPrompt {
    pub fn new(edit: bool, init: &str, f: impl FnOnce(&mut Wp, Option<String>) -> Next + 'static) -> OvrPrompt {
        let items = items(init);
        OvrPrompt { edit, pos: items.len(), items, menu: Menu::None, compose: None, on_done: Some(Box::new(f)), other: None, focus: crate::dlg::Focus::new(0), box_focus: crate::dlg::Focus::new(3) }
    }

    /// The same prompt for another field (see [`Other`]).
    pub fn other(init: &str, other: Other, f: impl FnOnce(&mut Wp, Option<String>) -> Next + 'static) -> OvrPrompt {
        let mut p = OvrPrompt::new(true, init, f);
        p.other = Some(other);
        p
    }

    fn shown(&self, i: &Item) -> String {
        match (i, &self.other) {
            (Item::Ch(c), Some(_)) if crate::stylecodes::name(*c).is_some() => crate::stylecodes::name(*c).unwrap_or_default().to_string(),
            (Item::Ch(c), Some(o)) => o.codes.iter().find(|x| x.0 == *c).map_or_else(|| shown(i), |x| x.1.to_string()),
            _ => shown(i),
        }
    }

    fn finish(&mut self, wp: &mut Wp, ok: bool) -> Outcome {
        let ok = ok && self.items.iter().any(|i| matches!(i, Item::Ch(_)));
        let Some(cb) = self.on_done.take() else { return Outcome::Close };
        match cb(wp, ok.then(|| build(&self.items))) {
            Some(n) => Outcome::Replace(n),
            None => Outcome::Close,
        }
    }

    /// The attributes on at the cursor.
    fn on_at(&self) -> AttrSet {
        let mut a = AttrSet::default();
        for i in &self.items[..self.pos] {
            match i {
                Item::On(x) => a.set(*x, true),
                Item::Off(x) => a.set(*x, false),
                Item::Ch(_) => {}
            }
        }
        a
    }

    fn put(&mut self, i: Item) {
        self.items.insert(self.pos, i);
        self.pos += 1;
    }

    /// An attribute key: the on code, or the off code where it is on.
    fn toggle(&mut self, a: Attr) {
        let on = self.on_at().has(a);
        self.put(if on { Item::Off(a) } else { Item::On(a) });
    }

    /// Normal: every attribute that is on is turned off.
    fn normal(&mut self) {
        let on: Vec<Attr> = self.on_at().iter().collect();
        for a in on.into_iter().rev() {
            self.put(Item::Off(a));
        }
    }

    fn menu_key(&mut self, c: char) {
        // (the code menus of a note number style: another line of
        // choices, or the code goes in at the cursor)
        if let Menu::Codes(level) = self.menu {
            self.menu = match crate::stylecodes::pick(level, c) {
                Some(crate::stylecodes::Pick::Menu(l)) => Menu::Codes(l),
                Some(crate::stylecodes::Pick::Code(name)) => {
                    if let Some(ch) = crate::stylecodes::ch(name) {
                        self.put(Item::Ch(ch));
                    }
                    Menu::None
                }
                None => Menu::None,
            };
            return;
        }
        let c = c.to_ascii_lowercase();
        let pick = |list: &[(&str, &str, Attr)], six: bool| {
            c.to_digit(10)
                .and_then(|d| list.get((d as usize).wrapping_sub(1)))
                .or_else(|| list.iter().find(|l| !six && crate::dlg::mnemonic(l.0) == Some(c)))
                .map(|l| l.2)
        };
        let six = crate::dlg::on();
        let (next, attr) = match self.menu {
            Menu::Font if six => match c {
                '1' | 'p' => (Menu::Size, None),
                '2' | 's' => (Menu::Rel, None),
                '3' | 'a' => (Menu::Appear, None),
                _ => (Menu::Font, None),
            },
            Menu::Font => match c {
                '1' | 's' => (Menu::Size, None),
                '2' | 'a' => (Menu::Appear, None),
                '3' | 'n' => {
                    self.normal();
                    (Menu::None, None)
                }
                _ => (Menu::None, None),
            },
            Menu::Size if six => (Menu::None, pick(&SIZE[..2], true)),
            Menu::Rel => (Menu::None, pick(&SIZE[2..], true)),
            Menu::Size => (Menu::None, pick(&SIZE, false)),
            Menu::Appear => (Menu::None, pick(&APPEAR, six)),
            Menu::None | Menu::Codes(_) => (Menu::None, None),
        };
        self.menu = next;
        if let Some(a) = attr {
            self.toggle(a);
        }
    }

    /// The text of the prompt and the column of the cursor in it.
    fn text(&self) -> (String, usize) {
        let mut s = String::new();
        let mut col = 0;
        for (k, i) in self.items.iter().enumerate() {
            if k == self.pos {
                col = s.chars().count();
            }
            s.push_str(&self.shown(i));
        }
        if self.pos >= self.items.len() {
            col = s.chars().count();
        }
        (s, col)
    }
}

impl Screen for OvrPrompt {
    fn kind(&self) -> ScreenKind {
        if self.menu == Menu::None { ScreenKind::Prompt } else { ScreenKind::Menu(0) }
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // (6.x, the box Overstrike Attributes) the focus: Tab and the
        // arrows move it, Enter or Space chooses what has it
        if self.menu != Menu::None && crate::dlg::on() {
            let n = self.box_places();
            if self.box_focus.key(i, n) {
                return Outcome::Keep;
            }
            if matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
                let at = self.box_focus.at;
                let k = if at + 1 >= n { Input::Func(Func::Cancel) } else { Input::Char(char::from(b'1' + at as u8)) };
                return self.input(wp, &k);
            }
        }
        if self.menu != Menu::None {
            let was = self.menu;
            match i {
                Input::Char(c) => self.menu_key(*c),
                // (6.x: a group left with Cancel is the box again)
                Input::Func(Func::Cancel | Func::Esc) if crate::dlg::on() && self.menu != Menu::Font => self.menu = Menu::Font,
                _ => self.menu = Menu::None,
            }
            // (a box or group opened: the box on Cancel, a group on its first choice)
            if self.menu != was {
                self.box_focus = crate::dlg::Focus::new(if self.menu == Menu::Font { 3 } else { 0 });
            }
            return Outcome::Keep;
        }
        if let Some(first) = self.compose.take() {
            if let Input::Char(c) = i {
                match first {
                    None => self.compose = Some(Some(*c)),
                    Some(a) => {
                        if let Some(ch) = crate::menus::compose_pair(a, *c) {
                            self.put(Item::Ch(ch));
                        }
                    }
                }
            }
            return Outcome::Keep;
        }
        // the 6.x box: Tab, Shift-Tab, Up and Down move the focus (Left and
        // Right stay the keys of the characters); Enter or Space presses
        // the button with it
        // (a key that is a code of the other field, Tab in a note number
        // style, stays a code)
        let code = matches!(i, Input::Func(f) if self.other.as_ref().is_some_and(|o| o.codes.iter().any(|x| x.2 == Some(*f))));
        if crate::dlg::on() && !code {
            let at = self.focus.at;
            if !(at == 0 && matches!(i, Input::Func(Func::Left | Func::Right))) && self.focus.key(i, 4) {
                return Outcome::Keep;
            }
            if at > 0 && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
                match at {
                    1 => {
                        self.menu = Menu::Font;
                        self.box_focus = crate::dlg::Focus::new(3);
                    }
                    2 => return self.finish(wp, true),
                    _ => return self.finish(wp, false),
                }
                return Outcome::Keep;
            }
        }
        match i {
            Input::Char(c) if *c >= ' ' => self.put(Item::Ch(*c)),
            Input::Char(_) => {}
            Input::Func(f) if self.other.as_ref().and_then(|o| o.codes.iter().find(|x| x.2 == Some(*f))).is_some() => {
                let c = self.other.as_ref().and_then(|o| o.codes.iter().find(|x| x.2 == Some(*f))).map_or(' ', |x| x.0);
                self.put(Item::Ch(c));
            }
            Input::Func(f) => match f {
                Func::Enter | Func::Exit => return self.finish(wp, true),
                Func::Cancel | Func::Esc => return self.finish(wp, false),
                Func::Bold => self.toggle(Attr::Bold),
                Func::Underline => self.toggle(Attr::Underline),
                Func::CtrlLetter(c @ ('B' | 'I' | 'U' | 'N')) if crate::compat::is62("shortcuts") => match c {
                    'B' => self.toggle(Attr::Bold),
                    'I' => self.toggle(Attr::Italic),
                    'U' => self.toggle(Attr::Underline),
                    _ => self.normal(),
                },
                Func::Font => {
                    self.menu = Menu::Font;
                    self.box_focus = crate::dlg::Focus::new(3);
                }
                // (5.1, a note number style: 1 Line; 2 Page; 3 Other)
                Func::Format if self.other.is_some() && !crate::dlg::on() => self.menu = Menu::Codes(0),
                Func::Compose => self.compose = Some(None),
                Func::Left => self.pos = self.pos.saturating_sub(1),
                Func::Right => self.pos = (self.pos + 1).min(self.items.len()),
                Func::Home => self.pos = 0,
                Func::End => self.pos = self.items.len(),
                Func::Backspace => {
                    if self.pos > 0 {
                        self.pos -= 1;
                        self.items.remove(self.pos);
                    }
                }
                Func::Del => {
                    if self.pos < self.items.len() {
                        self.items.remove(self.pos);
                    }
                }
                Func::DelEol => self.items.truncate(self.pos),
                _ => {}
            },
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (text, col) = self.text();
        if crate::dlg::on() {
            let field = g.cols.saturating_sub(34).clamp(20, 44);
            let w = (field + 31).min(g.cols);
            let (x, y) = crate::dlg::place(g, w, 7);
            let (title, label) = match &self.other {
                Some(o) => (o.title.as_str(), o.field.as_str()),
                None => (if self.edit { "Edit Overstrike" } else { "Create Overstrike" }, "Overstrike Characters: "),
            };
            crate::dlg::frame(g, x, y, w, 7, title);
            let c = g.text(x + 3, y + 2, label, crate::dlg::BOX);
            let st = crate::dlg::BTN;
            g.fill_row(y + 2, c, c + field, ' ', st);
            let avail = field - 1;
            let start = col.saturating_sub(avail);
            let s: String = text.chars().skip(start).take(avail).collect();
            g.text(c, y + 2, &s, st);
            let at = self.focus.at;
            let e = crate::dlg::label(g, x + 3, y + 4, "Attributes... Ctrl+F8", at == 1);
            wp.hit(y + 4, x + 3, e, HitAction::Input(Input::Func(Func::Font)));
            let b = crate::dlg::ok_cancel(wp, g, x, w, y + 4, at != 3, at == 3, Input::Func(Func::Exit)) + 8;
            g.cursor = Some(match at {
                1 => (x + 3, y + 4),
                2 => (x + w - 19, y + 4),
                3 => (b + 3, y + 4),
                _ => (c + col - start, y + 2),
            });
            if self.menu != Menu::None {
                self.draw_box(wp, g);
            }
            return;
        }
        let row = g.rows - 1;
        let st = wp.theme.normal;
        g.fill_row(row, 0, g.cols, ' ', st);
        if let Menu::Codes(level) = self.menu {
            return crate::stylecodes::draw(wp, g, level);
        }
        if self.menu != Menu::None {
            // the menu of the Font key, in place of the prompt
            let list: Vec<&str> = match self.menu {
                Menu::Font => vec!["~Size", "~Appearance", "~Normal"],
                Menu::Appear => APPEAR.iter().map(|l| l.0).collect(),
                _ => SIZE.iter().map(|l| l.0).collect(),
            };
            let hi = wp.mnemonic_style();
            let mut c = 0;
            for (k, it) in list.iter().enumerate() {
                let c0 = c;
                c = g.text(c, row, &format!("{} ", k + 1), wp.theme.bold);
                c = g.text_mn(c, row, it, st, hi);
                wp.hit(row, c0, c, HitAction::Input(Input::Char(char::from_digit(k as u32 + 1, 10).unwrap_or('0'))));
                if k + 1 < list.len() {
                    c = g.text(c, row, "; ", st);
                }
            }
            c = g.text(c, row, ": ", st);
            g.text(c, row, "0", wp.strong());
            g.cursor = Some((c, row));
            return;
        }
        let c = g.text(0, row, self.other.as_ref().map_or("[Ovrstk] ", |o| o.prompt.as_str()), wp.strong());
        let avail = g.cols.saturating_sub(c + 1);
        let start = col.saturating_sub(avail);
        let s: String = text.chars().skip(start).take(avail).collect();
        g.text(c, row, &s, st);
        if let Some(first) = self.compose {
            let t = format!("Key = {}", first.map(String::from).unwrap_or_default());
            if c + s.chars().count() + t.len() + 4 < g.cols {
                g.text(g.cols - t.len() - 2, row, &t, st);
            }
        }
        g.cursor = Some((c + col - start, row));
    }
}

impl OvrPrompt {
    /// The places of the focus of the box Overstrike Attributes.
    fn box_places(&self) -> usize {
        1 + match self.menu {
            Menu::Size => 2,
            Menu::Rel => SIZE.len() - 2,
            Menu::Appear => APPEAR.len(),
            _ => 3,
        }
    }

    /// 6.x: the box Overstrike Attributes (1 Position, 2 Size, 3 Appearance).
    fn draw_box(&self, wp: &Wp, g: &mut Grid) {
        use crate::dlg::{BOX, MN};
        let (w, h) = (51, 16);
        let (x, y) = crate::dlg::place(g, w, h);
        crate::dlg::frame(g, x, y, w, h, "Overstrike Attributes");
        let groups: [(Menu, char, &str, &[(&str, &str, Attr)], usize, usize, usize); 3] =
            [(Menu::Size, '1', "Position", &SIZE[..2], x + 2, y + 2, 4), (Menu::Rel, '2', "Size", &SIZE[2..], x + 2, y + 6, 7), (Menu::Appear, '3', "Appearance", &APPEAR, x + 26, y + 2, 11)];
        let fo = self.box_focus;
        let cancel = fo.at + 1 >= self.box_places();
        g.cursor = Some((x + w - 10, y + h - 2));
        for (n, (m, key, title, list, gx, gy, gh)) in groups.into_iter().enumerate() {
            crate::dlg::inner(g, gx, gy, 23, gh, "");
            let open = self.menu == m;
            let c = if open { gx + 4 } else { g.text(gx + 1, gy, &format!("{key}. "), MN) };
            if self.menu == Menu::Font {
                crate::dlg::label(g, c, gy, title, fo.is(n));
                wp.hit(gy, gx, gx + 23, HitAction::Input(Input::Char(key)));
                if fo.is(n) {
                    g.cursor = Some((c, gy));
                }
            } else {
                g.text(c, gy, title, if open { MN } else { BOX });
            }
            for (k, l) in list.iter().enumerate() {
                let row = gy + 1 + k;
                if open {
                    g.text(gx + 2, row, &format!("{}.", k + 1), MN);
                    wp.hit(row, gx + 1, gx + 22, HitAction::Input(Input::Char(char::from_digit(k as u32 + 1, 10).unwrap_or('0'))));
                }
                let focused = open && fo.is(k);
                g.text(gx + 5, row, l.1, if focused { crate::dlg::SEL } else { BOX });
                if focused {
                    g.cursor = Some((gx + 5, row));
                }
            }
        }
        crate::dlg::button(wp, g, x + w - 11, y + h - 2, "Cancel", cancel, Input::Func(Func::Cancel));
    }
}
