//! Styles and paragraph numbering in .docx: our styles ↔ `word/styles.xml`
//! (pStyle / rStyle), `[Par Num]` / `[Par Num Def]` ↔ `word/numbering.xml`
//! (abstractNum / num, numPr ilvl / numId).

use crate::doc::*;
use crate::docx::{get_attr, local, toggle_on, xml_esc};
use quick_xml::Reader;
use quick_xml::events::Event;
use std::collections::HashMap;

/// Word style id for one of our style names ("Heading 1" → "Heading1").
pub fn style_id(name: &str) -> String {
    let id: String = name.chars().filter(|c| c.is_alphanumeric()).collect();
    if id.is_empty() { "BSWStyle".into() } else { id }
}

/// Built-in Word names are lower case ("heading 1"); keep Word's own name
/// for headings so Word treats them as real headings.
fn word_name(name: &str) -> String {
    if heading_level(name).is_some() { name.to_lowercase() } else { name.to_string() }
}

fn heading_level(name: &str) -> Option<u8> {
    let l = name.to_lowercase();
    let n = l.strip_prefix("heading ").or_else(|| l.strip_prefix("überschrift "))?;
    n.trim().parse::<u8>().ok().filter(|n| (1..=9).contains(n))
}

/// Our name for a Word style name ("heading 1" → "Heading 1").
fn our_name(word: &str) -> String {
    let mut c = word.chars();
    match c.next() {
        Some(f) if f.is_ascii_lowercase() => f.to_ascii_uppercase().to_string() + c.as_str(),
        _ => word.to_string(),
    }
}

fn props_xml(on: &[El], base: &FontSpec) -> (String, String) {
    let mut a = AttrSet::default();
    let mut forms = AttrSet::default();
    let mut font: Option<FontSpec> = None;
    let mut jc: Option<Justify> = None;
    for e in on {
        if let El::Code(c) = e {
            match c {
                Code::AttrOn(x) => a.set(*x, true),
                Code::AttrOff(x) => a.set(*x, false),
                Code::Font(f) => font = Some(f.clone()),
                Code::Just(j) => jc = Some(*j),
                Code::Fmt(f) => forms.follow(f),
                _ => {}
            }
        }
    }
    let mut r = String::new();
    if let Some(f) = &font {
        if f.name != base.name {
            let n = xml_esc(&f.name);
            r.push_str(&format!("<w:rFonts w:ascii=\"{n}\" w:hAnsi=\"{n}\" w:cs=\"{n}\"/>"));
        }
    }
    for (at, x) in [(Attr::Bold, "<w:b/>"), (Attr::Italic, "<w:i/>"), (Attr::SmallCaps, "<w:smallCaps/>"), (Attr::Strikeout, "<w:strike/>"), (Attr::Outline, "<w:outline/>"), (Attr::Shadow, "<w:shadow/>")] {
        if a.has(at) {
            r.push_str(x);
        }
    }
    let size = font.as_ref().map(|f| f.size_cpt).unwrap_or(base.size_cpt);
    let pct = if a.has(Attr::ExtraLarge) {
        200
    } else if a.has(Attr::VeryLarge) {
        150
    } else if a.has(Attr::Large) {
        120
    } else if a.has(Attr::Small) {
        80
    } else if a.has(Attr::Fine) {
        60
    } else {
        100
    };
    let hp = size * pct / 100 / 50;
    if hp != base.size_cpt / 50 {
        r.push_str(&format!("<w:sz w:val=\"{hp}\"/><w:szCs w:val=\"{hp}\"/>"));
    }
    if a.has(Attr::DblUnderline) {
        r.push_str("<w:u w:val=\"double\"/>");
    } else if a.has(Attr::Underline) {
        r.push_str("<w:u w:val=\"single\"/>");
    }
    if a.has(Attr::Superscript) {
        r.push_str("<w:vertAlign w:val=\"superscript\"/>");
    } else if a.has(Attr::Subscript) {
        r.push_str("<w:vertAlign w:val=\"subscript\"/>");
    }
    for (_, x) in crate::docx::NUM_FORMS.iter().filter(|f| forms.forms() & f.0 != 0) {
        r.push_str(x);
    }
    let mut p = String::new();
    if let Some(j) = jc {
        let v = match j {
            Justify::Left => "left",
            Justify::Center => "center",
            Justify::Right => "right",
            Justify::Full => "both",
            Justify::FullAll => "distribute",
        };
        p.push_str(&format!("<w:jc w:val=\"{v}\"/>"));
    }
    (p, r)
}

/// Has the style a paragraph style / a character style in Word?  A
/// paired style of 5.1 has both, linked; a paragraph style and a
/// character style of 6.x have the one.
fn word_types(k: StyleKind) -> (bool, bool) {
    match k {
        StyleKind::Open => (false, false),
        StyleKind::Paragraph => (true, false),
        StyleKind::Character => (false, true),
        StyleKind::Paired | StyleKind::Outline => (true, true),
    }
}

/// `<w:style>` elements for the document's styles: a paragraph style and
/// a character style ("…Char") for every paired style, the one or the
/// other for the paragraph and character styles of 6.x.  Based On is
/// `w:basedOn` where Word can follow it (the base has a style of the
/// same type); else the base's codes are written into the style.
pub fn styles_xml(doc: &Document) -> String {
    let base = &doc.init.font;
    let mut x = String::new();
    for s in &doc.styles {
        let (as_para, as_char) = word_types(s.kind);
        if !as_para && !as_char {
            continue;
        }
        let id = style_id(&s.name);
        let name = xml_esc(&word_name(&s.name));
        // the style it is based on, when Word has it in every type this one has
        let parent = doc.styles.iter().find(|b| !s.based.is_empty() && b.name == s.based && b.name != s.name).filter(|b| {
            let (bp, bc) = word_types(b.kind);
            (!as_para || bp) && (!as_char || bc) && !crate::styles_sys::cycle(&doc.styles, &s.name, &b.name)
        });
        let (ppr, rpr) = match parent {
            Some(_) => props_xml(&s.on, base),
            None => props_xml(&crate::styles_sys::on_els(&doc.styles, s), base),
        };
        let pid = parent.map(|b| style_id(&b.name));
        let based_p = pid.clone().unwrap_or_else(|| "Normal".into());
        let based_c = pid.map(|p| format!("<w:basedOn w:val=\"{p}Char\"/>")).unwrap_or_default();
        if !as_para {
            x.push_str(&format!("<w:style w:type=\"character\" w:customStyle=\"1\" w:styleId=\"{id}Char\"><w:name w:val=\"{}\"/>{based_c}<w:qFormat/>{}</w:style>", xml_esc(&s.name), if rpr.is_empty() { String::new() } else { format!("<w:rPr>{rpr}</w:rPr>") }));
            continue;
        }
        let link_p = if as_char { format!("<w:link w:val=\"{id}Char\"/>") } else { String::new() };
        let next = if s.kind == StyleKind::Paragraph && !s.link.is_empty() && doc.styles.iter().any(|b| b.name == s.link && word_types(b.kind).0) {
            style_id(&s.link)
        } else if s.kind == StyleKind::Paragraph && s.enter != EnterAction::Off {
            id.clone()
        } else {
            "Normal".into()
        };
        let outline = heading_level(&s.name).map(|l| format!("<w:outlineLvl w:val=\"{}\"/>", l - 1)).unwrap_or_default();
        let keep = if heading_level(&s.name).is_some() { "<w:keepNext/>" } else { "" };
        let ppr = format!("{keep}{ppr}{outline}");
        let ppr = if ppr.is_empty() { String::new() } else { format!("<w:pPr>{ppr}</w:pPr>") };
        let rpr = if rpr.is_empty() { String::new() } else { format!("<w:rPr>{rpr}</w:rPr>") };
        x.push_str(&format!(
            "<w:style w:type=\"paragraph\" w:customStyle=\"{}\" w:styleId=\"{id}\"><w:name w:val=\"{name}\"/><w:basedOn w:val=\"{based_p}\"/><w:next w:val=\"{next}\"/>{link_p}<w:qFormat/>{ppr}{rpr}</w:style>",
            if heading_level(&s.name).is_some() { 0 } else { 1 }
        ));
        if as_char {
            x.push_str(&format!(
                "<w:style w:type=\"character\" w:customStyle=\"1\" w:styleId=\"{id}Char\"><w:name w:val=\"{} Char\"/>{based_c}<w:link w:val=\"{id}\"/>{rpr}</w:style>",
                xml_esc(&s.name)
            ));
        }
    }
    x
}

fn fmt_val(f: NumFmt) -> &'static str {
    match f {
        NumFmt::Decimal => "decimal",
        NumFmt::LowerLetter => "lowerLetter",
        NumFmt::UpperLetter => "upperLetter",
        NumFmt::LowerRoman => "lowerRoman",
        NumFmt::UpperRoman => "upperRoman",
        NumFmt::Bullet => "bullet",
        NumFmt::Decimal2 => "decimalZero",
    }
}

/// word/numbering.xml: one abstractNum + num per `[Par Num Def]` used
/// (numId = index + 1).
pub fn numbering_xml(defs: &[ParNumDef]) -> String {
    let w_ns = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
    let mut x = format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:numbering xmlns:w=\"{w_ns}\">");
    for (k, d) in defs.iter().enumerate() {
        x.push_str(&format!("<w:abstractNum w:abstractNumId=\"{k}\"><w:multiLevelType w:val=\"multilevel\"/>"));
        for (l, lv) in d.levels.iter().enumerate() {
            x.push_str(&format!(
                "<w:lvl w:ilvl=\"{l}\"><w:start w:val=\"{}\"/><w:numFmt w:val=\"{}\"/><w:lvlText w:val=\"{}\"/><w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"{}\" w:hanging=\"720\"/></w:pPr></w:lvl>",
                // (a start of 0 counts as 1; `styles::explicit_starts` leaves no level that goes on)
                if lv.start == crate::styles::GO_ON { 1 } else { lv.start.max(1) },
                fmt_val(lv.fmt),
                xml_esc(&lv.text),
                (l + 1) * 720
            ));
        }
        x.push_str("</w:abstractNum>");
    }
    for k in 0..defs.len() {
        x.push_str(&format!("<w:num w:numId=\"{}\"><w:abstractNumId w:val=\"{k}\"/></w:num>", k + 1));
    }
    x.push_str("</w:numbering>");
    x
}

// ----------------------------------------------------------------- read

#[derive(Clone, Debug, Default)]
pub struct WStyle {
    pub name: String,
    pub character: bool,
    pub default: bool,
    attrs: AttrSet,
    /// The attributes the style says something of (also "off").
    said: AttrSet,
    font: Option<String>,
    size: Option<u32>,
    pub jc: Option<Justify>,
    pub ind: Ind,
    based_on: Option<String>,
    /// `w:link`: the id of the style of the other type that goes with it.
    link: Option<String>,
    /// `w:next`: the id of the style of the paragraph after.
    next: Option<String>,
    /// The id of the style it is based on, when that becomes a style of
    /// ours too (not Normal, not the default); then `own` is what this
    /// style adds to it.
    pub base: Option<String>,
    own: Option<Box<WStyle>>,
    /// `w:numPr` of a paragraph style: the list its paragraphs are items
    /// of (numId), and the level when the style names it.
    pub num_id: Option<String>,
    pub ilvl: Option<u8>,
    /// `w14:numForm`, `w14:numSpacing`: as `[Num Form]` has them
    forms: [Option<u8>; 2],
}

/// All styles defined in word/styles.xml, by style id.
pub fn read_word_styles(xml: &str) -> HashMap<String, WStyle> {
    let mut out: HashMap<String, WStyle> = HashMap::new();
    let mut r = Reader::from_str(xml);
    let mut cur: Option<(String, WStyle)> = None;
    let mut in_rpr = false;
    let mut in_ppr = false;
    loop {
        let ev = r.read_event();
        match ev {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                let empty = matches!(ev, Ok(Event::Empty(_)));
                match local(e.name().as_ref()) {
                    b"style" => {
                        let ty = get_attr(e, b"type").unwrap_or_default();
                        let id = get_attr(e, b"styleId").unwrap_or_default();
                        let ws = WStyle { character: ty == "character", default: get_attr(e, b"default").is_some_and(|v| v == "1" || v == "true"), ..Default::default() };
                        if ty == "paragraph" || ty == "character" {
                            cur = Some((id, ws));
                        }
                        if empty {
                            cur = None;
                        }
                    }
                    b"name" => {
                        if let Some((_, s)) = cur.as_mut() {
                            s.name = get_attr(e, b"val").unwrap_or_default();
                        }
                    }
                    b"basedOn" => {
                        if let Some((_, s)) = cur.as_mut() {
                            s.based_on = get_attr(e, b"val");
                        }
                    }
                    b"link" => {
                        if let Some((_, s)) = cur.as_mut() {
                            s.link = get_attr(e, b"val");
                        }
                    }
                    b"next" => {
                        if let Some((_, s)) = cur.as_mut() {
                            s.next = get_attr(e, b"val");
                        }
                    }
                    b"rPr" if !empty => in_rpr = true,
                    b"pPr" if !empty => in_ppr = true,
                    n => {
                        if let Some((_, s)) = cur.as_mut() {
                            if in_rpr {
                                match n {
                                    b"b" => s.said.set(Attr::Bold, true),
                                    b"i" => s.said.set(Attr::Italic, true),
                                    b"smallCaps" => s.said.set(Attr::SmallCaps, true),
                                    b"strike" => s.said.set(Attr::Strikeout, true),
                                    b"u" => s.said.0 |= Attr::Underline.bit() | Attr::DblUnderline.bit(),
                                    b"vertAlign" => s.said.0 |= Attr::Superscript.bit() | Attr::Subscript.bit(),
                                    _ => {}
                                }
                                match n {
                                    b"b" => s.attrs.set(Attr::Bold, toggle_on(e)),
                                    b"i" => s.attrs.set(Attr::Italic, toggle_on(e)),
                                    b"smallCaps" => s.attrs.set(Attr::SmallCaps, toggle_on(e)),
                                    b"strike" => s.attrs.set(Attr::Strikeout, toggle_on(e)),
                                    b"u" => match get_attr(e, b"val").as_deref() {
                                        Some("none") | Some("0") => {}
                                        Some("double") => s.attrs.set(Attr::DblUnderline, true),
                                        _ => s.attrs.set(Attr::Underline, true),
                                    },
                                    b"vertAlign" => match get_attr(e, b"val").as_deref() {
                                        Some("superscript") => s.attrs.set(Attr::Superscript, true),
                                        Some("subscript") => s.attrs.set(Attr::Subscript, true),
                                        _ => {}
                                    },
                                    b"rFonts" => s.font = get_attr(e, b"ascii").or_else(|| get_attr(e, b"hAnsi")),
                                    b"sz" => s.size = half_points(e),
                                    b"numForm" => s.forms[0] = num_form(e),
                                    b"numSpacing" => s.forms[1] = num_form(e),
                                    _ => {}
                                }
                            } else if in_ppr && n == b"numId" {
                                s.num_id = get_attr(e, b"val");
                            } else if in_ppr && n == b"ind" {
                                s.ind = Ind::read(e);
                            } else if in_ppr && n == b"ilvl" {
                                s.ilvl = get_attr(e, b"val").and_then(|v| v.parse().ok());
                            } else if in_ppr && n == b"jc" {
                                s.jc = match get_attr(e, b"val").as_deref() {
                                    Some("center") => Some(Justify::Center),
                                    Some("right") | Some("end") => Some(Justify::Right),
                                    Some("both") => Some(Justify::Full),
                                    Some("distribute") => Some(Justify::FullAll),
                                    _ => Some(Justify::Left),
                                };
                            }
                        }
                    }
                }
            }
            Ok(Event::End(ref e)) => match local(e.name().as_ref()) {
                b"style" => {
                    if let Some((id, s)) = cur.take() {
                        out.insert(id, s);
                    }
                }
                b"rPr" => in_rpr = false,
                b"pPr" => in_ppr = false,
                _ => {}
            },
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    // inheritance (Heading 2 based on Heading 1 …), not Normal; what a
    // style says itself counts, also that an attribute is off
    let snapshot = out.clone();
    for (id, s) in out.iter_mut() {
        if let Some((bid, b)) = s.based_on.as_ref().and_then(|b| snapshot.get(b).map(|x| (b, x))) {
            if b.default || b.name.eq_ignore_ascii_case("normal") {
                continue;
            }
            // a base that becomes a style of ours is named, and this
            // style keeps what it adds (unless the chain comes round)
            if importable(bid, b) && b.character == s.character && !comes_round(&snapshot, id) {
                s.own = Some(Box::new(s.clone()));
                s.base = Some(bid.clone());
            }
            let mut next = Some(b);
            for _ in 0..snapshot.len() {
                let Some(b) = next.filter(|b| !b.default && !b.name.eq_ignore_ascii_case("normal")) else { break };
                s.attrs.0 |= b.attrs.0 & !s.said.0;
                s.said.0 |= b.said.0;
                s.font = s.font.clone().or(b.font.clone());
                s.size = s.size.or(b.size);
                s.jc = s.jc.or(b.jc);
                s.forms = [s.forms[0].or(b.forms[0]), s.forms[1].or(b.forms[1])];
                s.ind = s.ind.or(b.ind);
                next = b.based_on.as_ref().and_then(|x| snapshot.get(x));
            }
        }
    }
    out
}

/// The list a paragraph style makes its paragraphs items of (`w:numPr`
/// of the style or of a style it is based on): numId and level (the
/// first, when the style names none).
pub fn style_list(all: &HashMap<String, WStyle>, id: &str) -> Option<(String, u8)> {
    let mut cur = id;
    for _ in 0..=all.len() {
        let s = all.get(cur)?;
        if let Some(n) = &s.num_id {
            return Some((n.clone(), s.ilvl.unwrap_or(0)));
        }
        cur = s.based_on.as_deref()?;
    }
    None
}

fn comes_round(all: &HashMap<String, WStyle>, id: &str) -> bool {
    let mut cur = id;
    for _ in 0..=all.len() {
        match all.get(cur).and_then(|s| s.based_on.as_deref()) {
            Some(b) if b == id => return true,
            Some(b) => cur = b,
            None => return false,
        }
    }
    true
}

/// `w14:numForm` or `w14:numSpacing` as `[Num Form]` counts them.
pub fn num_form(e: &quick_xml::events::BytesStart) -> Option<u8> {
    let v = get_attr(e, b"val")?;
    Some(["lining", "oldStyle", "proportional", "tabular"].iter().position(|x| *x == v).map_or(0, |k| k as u8 % 2 + 1))
}

/// A size in half points (`w:sz`), between those Word takes (1 to 1638
/// points).
pub fn half_points(e: &quick_xml::events::BytesStart) -> Option<u32> {
    Some(get_attr(e, b"val")?.parse::<u64>().ok()?.clamp(2, 3276) as u32)
}

/// `w:ind`: left, right, and how far the first line begins behind the
/// left one (`w:hanging`: in front of it), in twips; None: not said.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ind {
    pub left: Option<i32>,
    pub right: Option<i32>,
    pub first: Option<i32>,
}

impl Ind {
    pub fn read(e: &quick_xml::events::BytesStart) -> Ind {
        let g = |k: &[u8]| get_attr(e, k).and_then(|v| v.parse::<i32>().ok()).filter(|v| v.abs() <= 31680);
        Ind { left: g(b"left").or(g(b"start")), right: g(b"right").or(g(b"end")), first: g(b"hanging").map(|h| -h).or(g(b"firstLine")) }
    }
    /// What this one does not say, as `b` has it.
    pub fn or(self, b: Ind) -> Ind {
        Ind { left: self.left.or(b.left), right: self.right.or(b.right), first: self.first.or(b.first) }
    }
}

/// `w:spacing` of a paragraph: the room behind it and the height of its
/// lines in twips (`Rule::Auto`: in 240ths of a line); None: not said.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spacing {
    after: Option<i32>,
    line: Option<(i32, Rule)>,
    /// `w:contextualSpacing`
    close: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rule {
    Auto,
    Exact,
    AtLeast,
}

impl Spacing {
    /// `w:spacing` or `w:contextualSpacing`, on top of what is known.
    pub fn read(&mut self, e: &quick_xml::events::BytesStart) {
        if local(e.name().as_ref()) == b"contextualSpacing" {
            self.close = Some(toggle_on(e));
            return;
        }
        let g = |k: &[u8]| get_attr(e, k).and_then(|v| v.parse::<i32>().ok()).filter(|v| (0..=31680).contains(v));
        let rule = match get_attr(e, b"lineRule").as_deref() {
            Some("exact") => Rule::Exact,
            Some("atLeast") => Rule::AtLeast,
            _ => Rule::Auto,
        };
        self.after = g(b"after").or(self.after);
        self.line = g(b"line").filter(|l| *l > 0).map(|l| (l, rule)).or(self.line);
    }
    /// What this one does not say, as `b` has it.
    pub fn or(self, b: Spacing) -> Spacing {
        Spacing { after: self.after.or(b.after), line: self.line.or(b.line), close: self.close.or(b.close) }
    }
    /// The spacing in hundredths of a line, for lines of an own height it
    /// in twips, and the room behind the paragraph in hundredths of a line
    /// (100: none), for text in `font`.
    pub fn of(self, font: &crate::doc::FontSpec) -> (u32, Option<i32>, u32) {
        let own = font.size_cpt.max(100) as i64 / 5;
        let (spacing, fixed) = match self.line {
            None => (100, None),
            Some((l, Rule::Auto)) => (((l as i64 * 100 + 120) / 240).clamp(10, 2000) as u32, None),
            // (at least: lines as high as this only where the text is lower)
            Some((l, Rule::AtLeast)) if l as i64 * 10 <= own * 12 => (100, None),
            Some((l, _)) => (100, Some(l)),
        };
        let after = if self.close == Some(true) { 0 } else { self.after.unwrap_or(0) };
        let line = crate::layout::para_line(font, spacing, fixed.map(crate::docx::wpu_of_twips));
        (spacing, fixed, crate::layout::spacing_of_room(line, after))
    }
}

/// The paragraph spacing of all styles (of tables too), of the default
/// paragraph style and of the document's defaults.
#[derive(Default)]
pub struct Spacings {
    own: HashMap<String, (Spacing, Option<String>)>,
    normal: Option<String>,
    all: Spacing,
}

impl Spacings {
    pub fn read(xml: &str) -> Spacings {
        let mut out = Spacings::default();
        let mut r = Reader::from_str(xml);
        let (mut cur, mut in_ppr): (Option<String>, bool) = (None, false);
        loop {
            match r.read_event() {
                Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => match local(e.name().as_ref()) {
                    b"style" => {
                        let id = get_attr(e, b"styleId").unwrap_or_default();
                        if get_attr(e, b"type").as_deref() == Some("paragraph") && get_attr(e, b"default").is_some_and(|v| v == "1" || v == "true") {
                            out.normal = Some(id.clone());
                        }
                        out.own.insert(id.clone(), Default::default());
                        cur = Some(id);
                    }
                    b"basedOn" => {
                        if let Some(s) = cur.as_ref().and_then(|c| out.own.get_mut(c)) {
                            s.1 = get_attr(e, b"val");
                        }
                    }
                    b"pPr" => in_ppr = true,
                    // (what a table style says of its first row, last column …)
                    b"tblStylePr" => cur = Some(String::new()),
                    b"spacing" | b"contextualSpacing" if in_ppr => match cur.as_ref() {
                        None => out.all.read(e),
                        Some(c) => {
                            if let Some(s) = out.own.get_mut(c) {
                                s.0.read(e);
                            }
                        }
                    },
                    _ => {}
                },
                Ok(Event::End(ref e)) if local(e.name().as_ref()) == b"pPr" => in_ppr = false,
                Ok(Event::Eof) | Err(_) => break,
                _ => {}
            }
        }
        out.own.remove("");
        out
    }
    fn chain(&self, id: Option<&str>) -> Spacing {
        let (mut s, mut next) = (Spacing::default(), id);
        for _ in 0..32 {
            let Some((own, base)) = next.and_then(|n| self.own.get(n)) else { break };
            s = s.or(*own);
            next = base.as_deref();
        }
        s
    }
    /// That of a paragraph which itself says `own`, with the style `par`
    /// (none: the default one), in a table with the style `table`.
    pub fn of(&self, own: Spacing, par: Option<&str>, table: Option<&str>) -> Spacing {
        own.or(self.chain(par.or(self.normal.as_deref()))).or(self.chain(table)).or(self.all)
    }
}

/// What a style gives the characters.
#[derive(Clone, Debug, Default)]
pub struct Look {
    pub attrs: AttrSet,
    /// the attributes it says something of
    pub said: AttrSet,
    name: Option<String>,
    size: Option<u32>,
}

impl Look {
    /// The font with this style, on top of `base`.
    pub fn font(&self, base: &FontSpec) -> FontSpec {
        FontSpec { name: self.name.clone().unwrap_or_else(|| base.name.clone()), size_cpt: self.size.map_or(base.size_cpt, |h| h * 50) }
    }
}

impl WStyle {
    pub fn look(&self) -> Look {
        Look { attrs: self.attrs, said: self.said, name: self.font.clone(), size: self.size }
    }
}

/// Should a Word style become one of our styles?
pub fn importable(id: &str, s: &WStyle) -> bool {
    !(s.default
        || s.name.is_empty()
        || matches!(id, "Normal" | "ListParagraph" | "DefaultParagraphFont" | "Hyperlink" | "FootnoteReference" | "EndnoteReference" | "FootnoteText" | "EndnoteText" | "Header" | "Footer"))
}

/// Our style definition for a Word style.
pub fn style_def(ws: &WStyle, base: &FontSpec) -> StyleDef {
    // (with a base of ours: only what the style adds to it)
    let s = ws.own.as_deref().unwrap_or(ws);
    // a style with a linked partner of the other type is a paired style
    // of 5.1; alone it is a paragraph or a character style of 6.x
    let kind = match (ws.link.is_some(), ws.character) {
        (true, _) => StyleKind::Paired,
        (false, true) => StyleKind::Character,
        (false, false) => StyleKind::Paragraph,
    };
    let mut on = vec![];
    let mut off = vec![];
    if s.font.is_some() || s.size.is_some() {
        let f = ws.look().font(base);
        if f != *base || ws.own.is_some() {
            on.push(El::Code(Code::Font(f)));
            off.push(El::Code(Code::Font(base.clone())));
        }
    }
    if s.forms.iter().any(|v| v.is_some()) && ws.forms.iter().flatten().any(|v| *v != 0) {
        let code = |f: [u8; 2]| El::Code(Code::Fmt(crate::fmt::Fmt::NumForm { figures: f[0], width: f[1] }));
        on.push(code(ws.forms.map(|v| v.unwrap_or(0))));
        off.push(code([0, 0]));
    }
    if let Some(j) = s.jc {
        on.push(El::Code(Code::Just(j)));
        off.push(El::Code(Code::Just(Justify::Left)));
    }
    for a in s.attrs.iter() {
        on.push(El::Code(Code::AttrOn(a)));
    }
    // (what the style it is based on has, and this one has not)
    if ws.own.is_some() {
        for a in AttrSet(s.said.0 & !s.attrs.0).iter() {
            on.push(El::Code(Code::AttrOff(a)));
        }
    }
    for a in Attr::ALL.iter().rev().filter(|a| s.attrs.has(**a)) {
        off.insert(0, El::Code(Code::AttrOff(*a)));
    }
    StyleDef { name: style_name(ws), kind, description: String::new(), on, off, enter: if kind == StyleKind::Paragraph { EnterAction::Off } else { EnterAction::HRt }, ..StyleDef::default() }
}

/// Our name for a Word style; a linked character style ("Heading 1
/// Char") is the same style as its paragraph style.
pub fn style_name(ws: &WStyle) -> String {
    let n = our_name(&ws.name);
    match n.strip_suffix(" Char") {
        Some(b) if ws.character && ws.link.is_some() => b.to_string(),
        _ => n,
    }
}

impl WStyle {
    /// `w:next`, when it is another style or this one (for a paragraph
    /// style: what Enter goes on with).
    pub fn next_id(&self) -> Option<&str> {
        self.next.as_deref()
    }
}

/// word/numbering.xml: numId → its 8 levels.
#[derive(Default, Debug)]
pub struct WNumbering {
    /// the levels of an abstractNum, by `w:ilvl` (None: not written)
    abs: HashMap<String, Vec<Option<NumLevel>>>,
    num: HashMap<String, String>,
    /// `w:lvlOverride` of a numId: the level, `w:startOverride`, and the
    /// level written anew (`w:lvl`)
    over: HashMap<String, Vec<(usize, Option<u32>, Option<NumLevel>)>>,
    /// `w:ind w:left` of the levels of an abstractNum
    left: HashMap<(String, usize), i32>,
}

fn bullet_char(text: &str) -> String {
    let t: String = text
        .chars()
        .map(|c| match c as u32 {
            0xF0B7 | 0xF06C => '\u{2022}',
            0xF0A7 | 0xF06E => '\u{25a0}',
            0xF0D8 => '\u{27a2}',
            0xF0FC => '\u{2713}',
            0xF076 => '\u{2756}',
            0xF000..=0xF0FF => '\u{2022}',
            _ => c,
        })
        .collect();
    if t.trim().is_empty() { "\u{2022}".into() } else { t }
}

pub fn read_numbering(xml: &str) -> WNumbering {
    let mut n = WNumbering::default();
    let mut r = Reader::from_str(xml);
    let mut abs: Option<(String, Vec<Option<NumLevel>>)> = None;
    let mut lvl: Option<NumLevel> = None;
    // (the level being read: its `w:ilvl`)
    let mut ilvl: Option<usize> = None;
    let mut num: Option<String> = None;
    // (inside w:num: the level of the w:lvlOverride being read)
    let mut over: Option<usize> = None;
    loop {
        let ev = r.read_event();
        match ev {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => match local(e.name().as_ref()) {
                b"abstractNum" => abs = Some((get_attr(e, b"abstractNumId").unwrap_or_default(), vec![])),
                b"lvl" => {
                    lvl = Some(NumLevel { fmt: NumFmt::Decimal, text: String::new(), start: 1 });
                    ilvl = get_attr(e, b"ilvl").and_then(|v| v.parse::<usize>().ok());
                }
                b"start" => {
                    if let Some(l) = lvl.as_mut() {
                        // (below `styles::GO_ON`, which is no number to start at)
                        l.start = get_attr(e, b"val").and_then(|v| v.parse::<u32>().ok()).unwrap_or(1).clamp(1, crate::styles::GO_ON - 1);
                    }
                }
                b"numFmt" => {
                    if let Some(l) = lvl.as_mut() {
                        l.fmt = match get_attr(e, b"val").as_deref() {
                            Some("lowerLetter") => NumFmt::LowerLetter,
                            Some("upperLetter") => NumFmt::UpperLetter,
                            Some("lowerRoman") => NumFmt::LowerRoman,
                            Some("upperRoman") => NumFmt::UpperRoman,
                            Some("bullet") => NumFmt::Bullet,
                            Some("decimalZero") => NumFmt::Decimal2,
                            _ => NumFmt::Decimal,
                        };
                    }
                }
                b"lvlText" => {
                    if let Some(l) = lvl.as_mut() {
                        l.text = get_attr(e, b"val").unwrap_or_default();
                    }
                }
                b"ind" => {
                    if let (Some((id, v)), true, Some(l)) = (abs.as_ref(), lvl.is_some(), Ind::read(e).left) {
                        n.left.insert((id.clone(), ilvl.unwrap_or(v.len())), l);
                    }
                }
                b"num" => num = get_attr(e, b"numId"),
                b"abstractNumId" => {
                    if let (Some(id), Some(a)) = (num.as_ref(), get_attr(e, b"val")) {
                        n.num.insert(id.clone(), a);
                    }
                }
                b"lvlOverride" => {
                    over = get_attr(e, b"ilvl").and_then(|v| v.parse::<usize>().ok());
                    if let (Some(id), Some(l)) = (num.as_ref(), over) {
                        n.over.entry(id.clone()).or_default().push((l, None, None));
                    }
                }
                b"startOverride" => {
                    if let (Some(id), Some(_), Some(v)) = (num.as_ref(), over, get_attr(e, b"val").and_then(|v| v.parse::<u32>().ok())) {
                        if let Some(o) = n.over.get_mut(id).and_then(|v| v.last_mut()) {
                            o.1 = Some(v.clamp(1, crate::styles::GO_ON - 1));
                        }
                    }
                }
                _ => {}
            },
            Ok(Event::End(ref e)) => match local(e.name().as_ref()) {
                b"lvl" => {
                    let Some(mut l) = lvl.take() else { continue };
                    if l.fmt == NumFmt::Bullet {
                        l.text = bullet_char(&l.text);
                    }
                    if let Some((_, v)) = abs.as_mut() {
                        // (by its `w:ilvl`, wherever it stands; without one: the next)
                        let k = ilvl.unwrap_or(v.len());
                        if k < 9 {
                            if v.len() <= k {
                                v.resize(k + 1, None);
                            }
                            v[k] = Some(l);
                        }
                    } else if let (Some(id), Some(_)) = (num.as_ref(), over) {
                        if let Some(o) = n.over.get_mut(id).and_then(|v| v.last_mut()) {
                            o.2 = Some(l);
                        }
                    }
                }
                b"abstractNum" => {
                    if let Some((id, v)) = abs.take() {
                        n.abs.insert(id, v);
                    }
                }
                b"lvlOverride" => over = None,
                b"num" => num = None,
                _ => {}
            },
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    n
}

impl WNumbering {
    /// The definition of a list (numId), or None for "no list" (numId 0).
    pub fn def(&self, num_id: &str) -> Option<ParNumDef> {
        if num_id == "0" {
            return None;
        }
        let mut d = crate::styles::preset(0);
        if let Some(levels) = self.num.get(num_id).and_then(|a| self.abs.get(a)) {
            for (k, l) in levels.iter().enumerate().take(8) {
                if let Some(l) = l {
                    d.levels[k] = l.clone();
                }
            }
        }
        // (a level the list writes anew for itself)
        for (k, _, l) in self.over.get(num_id).into_iter().flatten() {
            if let (Some(l), true) = (l, *k < 8) {
                d.levels[*k] = l.clone();
            }
        }
        Some(d)
    }

    /// Does numbering.xml say what the list looks like: the numId is
    /// there, with a level of its abstractNum or one of its own?  (Not: a
    /// numId that is missing, no numbering.xml, an abstractNum that only
    /// names a list style, `w:numStyleLink`.)
    pub fn defined(&self, num_id: &str) -> bool {
        self.num.get(num_id).and_then(|a| self.abs.get(a)).is_some_and(|v| v.iter().any(|l| l.is_some())) || self.over.get(num_id).is_some_and(|v| v.iter().any(|o| o.2.is_some()))
    }

    /// How far level `k` of the list is indented (twips).
    pub fn level_left(&self, num_id: &str, k: usize) -> Option<i32> {
        self.left.get(&(self.num.get(num_id)?.clone(), k)).copied()
    }

    /// Where level `k` of this list starts the first time the list uses
    /// it, when the list says so itself (`w:startOverride`; a level
    /// written anew changes the pattern and goes on counting).
    fn first_start(&self, num_id: &str, k: usize) -> Option<u32> {
        self.over.get(num_id)?.iter().rev().find(|o| o.0 == k)?.1
    }

    /// Where each level starts again when a level above it counts (what
    /// the abstractNum says, also behind a `w:startOverride`).
    fn starts(&self, num_id: &str) -> [u32; 8] {
        let mut own = [1u32; 8];
        if let Some(levels) = self.num.get(num_id).and_then(|a| self.abs.get(a)) {
            for (o, l) in own.iter_mut().zip(levels) {
                *o = l.as_ref().map_or(1, |l| l.start.max(1));
            }
        }
        own
    }

    /// What counts together: Word counts the lists (numIds) of one
    /// abstractNum as one list.
    fn group(&self, num_id: &str) -> String {
        match self.num.get(num_id) {
            Some(a) => format!("a{a}"),
            None => format!("n{num_id}"),
        }
    }
}

/// Import state for lists.  Word keeps the numbers of every list while
/// other lists and text stand between its items; with us one definition
/// counts at a time and every `[Par Num Def]` sets the numbers.  So a list
/// taken up again gets a definition that starts at its next numbers, and
/// before the next item above a level that would then start again at the
/// wrong number, a further definition (the levels up to the item going
/// on, those below it starting where the list starts them).
#[derive(Default)]
pub struct ListState {
    /// what our own numbers do at this place of the text
    num: crate::styles::Numberer,
    /// a definition stands in this text (the one of `num`)
    known: bool,
    /// the last number of each level, for the lists of Word that count together
    counts: HashMap<String, [u32; 8]>,
    /// (numId, level) that had an item
    used: std::collections::HashSet<(String, usize)>,
    /// the levels that have a number in their list (since a level above
    /// them counted last), for the lists that count together
    counted: HashMap<String, [bool; 8]>,
}

impl ListState {
    /// Another text begins (a note, a header): its numbers start with no
    /// definition of the lists; the lists of Word count on.
    pub fn new_text(&mut self) {
        self.known = false;
    }

    /// Codes to put at the start of a list paragraph.
    pub fn para(&mut self, nb: &WNumbering, num_id: &str, ilvl: u8) -> Vec<El> {
        use crate::styles::{restart_of, GO_ON};
        let Some(mut def) = nb.def(num_id) else { return vec![] };
        let mut out = vec![];
        let l = (ilvl as usize).min(7);
        // where each level starts again when a level above it counts
        let own = nb.starts(num_id);
        let cnt = self.counts.entry(nb.group(num_id)).or_insert(own.map(|s| s - 1));
        // (a list that says where it starts: the first time it has an item of the level)
        if self.used.insert((num_id.to_string(), l)) {
            if let Some(v) = nb.first_start(num_id, l) {
                cnt[l] = v - 1;
            }
        }
        let have = self.num.counters();
        let same = self.known && self.num.def.levels.iter().zip(&def.levels).all(|(a, b)| a.fmt == b.fmt && a.text == b.text);
        // (a level above the item that has no number yet in its list
        // shows the number it starts with there; with us a level shows
        // its last number: the number before the start, at least 1)
        let counted = self.counted.entry(nb.group(num_id)).or_insert([false; 8]);
        let mut want = *cnt;
        for k in 0..l {
            if !counted[k] && cnt[k] + 1 == own[k] && own[k] > 1 {
                want[k] = own[k];
            }
        }
        if !same || (0..=l).any(|k| have[k] != want[k]) || (l + 1..8).any(|m| restart_of(&self.num.def.levels[m]) != own[m]) {
            for (k, lv) in def.levels.iter_mut().enumerate() {
                lv.start = if k > l || want[k] + 1 == own[k] {
                    own[k]
                } else if k > 0 && same && have[k] == want[k] && own[k] == 1 {
                    // (it goes on, and starts at 1 again under the next number above it)
                    GO_ON
                } else {
                    want[k] + 1
                };
            }
            self.num.set_def(&def);
            self.known = true;
            out.push(El::Code(Code::ParNumDef(def)));
        }
        counted[l] = true;
        for c in counted.iter_mut().skip(l + 1) {
            *c = false;
        }
        cnt[l] += 1;
        for (m, c) in cnt.iter_mut().enumerate().skip(l + 1) {
            *c = own[m] - 1;
        }
        self.num.next(l as u8 + 1);
        for _ in 0..l {
            out.push(El::Code(Code::Tab));
        }
        out.push(El::Code(Code::ParNum(None)));
        out.push(El::Code(Code::Indent));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::docx::{document_xml, parse_document_xml_full, Parts};

    fn list_doc() -> Document {
        let mut d = Document::new();
        d.styles.push(StyleDef {
            name: "Heading 1".into(),
            kind: StyleKind::Paired,
            description: String::new(),
            on: vec![El::Code(Code::Font(FontSpec { name: "Courier New".into(), size_cpt: 1600 })), El::Code(Code::AttrOn(Attr::Bold))],
            off: vec![El::Code(Code::AttrOff(Attr::Bold)), El::Code(Code::Font(FontSpec::default_font()))],
            enter: EnterAction::HRt,
            ..Default::default()
        });
        d.els.push(El::Code(Code::StyleOn("Heading 1".into())));
        d.els.extend("Titel".chars().map(El::Ch));
        d.els.push(El::Code(Code::StyleOff("Heading 1".into())));
        d.els.push(El::Code(Code::HRt));
        d.els.push(El::Code(Code::ParNumDef(crate::styles::preset(3))));
        for (tabs, t) in [(0, "eins"), (1, "zwei"), (0, "drei")] {
            for _ in 0..tabs {
                d.els.push(El::Code(Code::Tab));
            }
            d.els.push(El::Code(Code::ParNum(None)));
            d.els.push(El::Code(Code::Indent));
            d.els.extend(t.chars().map(El::Ch));
            d.els.push(El::Code(Code::HRt));
        }
        d.els.extend("Ende".chars().map(El::Ch));
        d
    }

    #[test]
    fn export_styles_and_lists() {
        let d = list_doc();
        let mut parts = Parts::default();
        let xml = document_xml(&d, &mut parts);
        assert!(xml.contains("<w:pStyle w:val=\"Heading1\"/>"), "{xml}");
        assert!(xml.contains("<w:numPr><w:ilvl w:val=\"1\"/><w:numId w:val=\"1\"/></w:numPr>"), "{xml}");
        assert!(!xml.contains("<w:tab/>"), "{xml}");
        let st = styles_xml(&d);
        assert!(st.contains("w:styleId=\"Heading1\"") && st.contains("heading 1") && st.contains("<w:b/>") && st.contains("w:val=\"32\""), "{st}");
        let nx = numbering_xml(&parts.nums);
        assert!(nx.contains("w:val=\"bullet\"") && nx.contains("\u{2022}"), "{nx}");

        // and back
        let styles = format!("<w:styles>{st}</w:styles>");
        let d2 = parse_document_xml_full(&xml, Some(&styles), Some(&nx), &Default::default(), &Default::default(), true);
        assert_eq!(d2.styles.len(), 1, "{:?}", d2.styles);
        assert_eq!(d2.styles[0].name, "Heading 1");
        assert!(d2.styles[0].on.contains(&El::Code(Code::AttrOn(Attr::Bold))));
        assert_eq!(d2.els[0], El::Code(Code::StyleOn("Heading 1".into())));
        let pn = d2.els.iter().filter(|e| matches!(e, El::Code(Code::ParNum(None)))).count();
        assert_eq!(pn, 3);
        assert!(d2.els.iter().any(|e| matches!(e, El::Code(Code::ParNumDef(def)) if def.levels[0].fmt == NumFmt::Bullet)));
        let l = crate::layout::layout(&d2, &crate::layout::MonoMetrics);
        let lines: Vec<String> = l.lines.iter().map(|x| x.cells.iter().map(|c| c.ch).collect::<String>()).collect();
        assert_eq!(lines[0], "Titel");
        assert_eq!(lines[1], "\u{2022}eins");
        assert_eq!(lines[2], "ozwei");
    }

    #[test]
    fn style_types_and_based_on_round_trip() {
        let on = |a: Attr| vec![El::Code(Code::AttrOn(a))];
        let off = |a: Attr| vec![El::Code(Code::AttrOff(a))];
        let st = |n: &str, kind, a: Attr, based: &str| StyleDef { name: n.into(), kind, on: on(a), off: off(a), based: based.into(), ..Default::default() };
        let mut d = Document::new();
        d.styles = vec![
            st("Base", StyleKind::Paragraph, Attr::Italic, ""),
            StyleDef { enter: EnterAction::OffOn, ..st("Quote", StyleKind::Paragraph, Attr::Bold, "Base") },
            st("Mark", StyleKind::Character, Attr::Underline, ""),
            st("Strong Mark", StyleKind::Character, Attr::Bold, "Mark"),
            st("Old", StyleKind::Paired, Attr::SmallCaps, ""),
            // based on an open style: Word cannot follow that, the codes are written into the style
            st("Mixed", StyleKind::Paragraph, Attr::Bold, "Open"),
            st("Open", StyleKind::Open, Attr::Italic, ""),
        ];
        let c = |x| El::Code(x);
        let t = |s: &str| s.chars().map(El::Ch).collect::<Vec<El>>();
        d.els = [vec![c(Code::StyleOn("Quote".into()))], t("para"), vec![c(Code::StyleOff("Quote".into())), c(Code::HRt), c(Code::StyleOn("Strong Mark".into()))], t("chr"), vec![c(Code::StyleOff("Strong Mark".into()))], t(" rest"), vec![c(Code::HRt), c(Code::StyleOn("Mixed".into()))], t("m"), vec![c(Code::StyleOff("Mixed".into()))]].concat();
        let sx = styles_xml(&d);
        // a paragraph style has no character twin, a character style no paragraph twin
        assert!(sx.contains("<w:style w:type=\"paragraph\" w:customStyle=\"1\" w:styleId=\"Quote\"><w:name w:val=\"Quote\"/><w:basedOn w:val=\"Base\"/><w:next w:val=\"Quote\"/><w:qFormat/>"), "{sx}");
        assert!(!sx.contains("QuoteChar") && !sx.contains("w:styleId=\"Mark\""), "{sx}");
        assert!(sx.contains("<w:style w:type=\"character\" w:customStyle=\"1\" w:styleId=\"StrongMarkChar\"><w:name w:val=\"Strong Mark\"/><w:basedOn w:val=\"MarkChar\"/>"), "{sx}");
        assert!(sx.contains("w:styleId=\"Old\"") && sx.contains("w:styleId=\"OldChar\"") && sx.contains("<w:link w:val=\"OldChar\"/>"), "{sx}");
        // only its own codes when the base is named: Quote is bold, the italic comes from Base
        let quote = &sx[sx.find("w:styleId=\"Quote\"").unwrap()..];
        let quote = &quote[..quote.find("</w:style>").unwrap()];
        assert!(quote.contains("<w:b/>") && !quote.contains("<w:i/>"), "{quote}");
        let mixed = &sx[sx.find("w:styleId=\"Mixed\"").unwrap()..];
        let mixed = &mixed[..mixed.find("</w:style>").unwrap()];
        assert!(mixed.contains("<w:basedOn w:val=\"Normal\"/>") && mixed.contains("<w:b/>") && mixed.contains("<w:i/>"), "{mixed}");
        let mut parts = Parts::default();
        let xml = document_xml(&d, &mut parts);
        assert!(xml.contains("<w:pStyle w:val=\"Quote\"/>") && xml.contains("<w:rStyle w:val=\"StrongMarkChar\"/>"), "{xml}");
        assert!(!xml.contains("<w:pStyle w:val=\"StrongMark\"/>"), "{xml}");

        // and back
        let styles = format!("<w:styles>{sx}</w:styles>");
        let d2 = parse_document_xml_full(&xml, Some(&styles), None, &Default::default(), &Default::default(), true);
        let get = |n: &str| d2.styles.iter().find(|s| s.name == n).unwrap_or_else(|| panic!("{n}: {:?}", d2.styles));
        assert_eq!((get("Quote").kind, get("Quote").based.as_str(), get("Quote").enter), (StyleKind::Paragraph, "Base", EnterAction::OffOn));
        assert_eq!((get("Base").kind, get("Base").based.as_str()), (StyleKind::Paragraph, ""));
        assert_eq!(get("Quote").on, on(Attr::Bold), "what the style adds to its base");
        assert_eq!(get("Base").on, on(Attr::Italic));
        assert_eq!((get("Strong Mark").kind, get("Strong Mark").based.as_str()), (StyleKind::Character, "Mark"));
        assert_eq!(get("Mark").kind, StyleKind::Character);
        assert!(d2.els.contains(&El::Code(Code::StyleOn("Quote".into()))) && d2.els.contains(&El::Code(Code::StyleOn("Strong Mark".into()))));
        // the layout of both is the same: bold and italic in the first paragraph
        let l = crate::layout::layout(&d2, &crate::layout::MonoMetrics);
        let a = l.lines[0].cells[0].attrs;
        assert!(a.has(Attr::Bold) && a.has(Attr::Italic));
        let b = l.lines[1].cells[0].attrs;
        assert!(b.has(Attr::Bold) && b.has(Attr::Underline) && !b.has(Attr::Italic));

        // a paired style of 5.1 comes back as one
        let mut d = Document::new();
        d.styles = vec![st("Old", StyleKind::Paired, Attr::SmallCaps, "")];
        d.els = [vec![c(Code::StyleOn("Old".into()))], t("x"), vec![c(Code::StyleOff("Old".into()))]].concat();
        let sx = format!("<w:styles>{}</w:styles>", styles_xml(&d));
        let xml = document_xml(&d, &mut Parts::default());
        let d2 = parse_document_xml_full(&xml, Some(&sx), None, &Default::default(), &Default::default(), true);
        assert_eq!((d2.styles.len(), d2.styles[0].kind), (1, StyleKind::Paired));

        // Word styles based on each other in a ring are read without hanging
        let ring = "<w:styles><w:style w:type=\"paragraph\" w:styleId=\"A\"><w:name w:val=\"A\"/><w:basedOn w:val=\"B\"/></w:style><w:style w:type=\"paragraph\" w:styleId=\"B\"><w:name w:val=\"B\"/><w:basedOn w:val=\"A\"/></w:style></w:styles>";
        let ws = read_word_styles(ring);
        assert!(ws["A"].base.is_none() && ws["B"].base.is_none());
    }

    #[test]
    fn import_word_numbering() {
        let numbering = r#"<w:numbering><w:abstractNum w:abstractNumId="0"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:lvlText w:val="%1."/></w:lvl><w:lvl w:ilvl="1"><w:start w:val="1"/><w:numFmt w:val="lowerLetter"/><w:lvlText w:val="%2)"/></w:lvl></w:abstractNum><w:abstractNum w:abstractNumId="1"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/><w:lvlText w:val=""/></w:lvl></w:abstractNum><w:num w:numId="5"><w:abstractNumId w:val="0"/></w:num><w:num w:numId="6"><w:abstractNumId w:val="1"/></w:num></w:numbering>"#;
        let p = |id: &str, l: u8, t: &str| format!("<w:p><w:pPr><w:pStyle w:val=\"ListParagraph\"/><w:numPr><w:ilvl w:val=\"{l}\"/><w:numId w:val=\"{id}\"/></w:numPr></w:pPr><w:r><w:t>{t}</w:t></w:r></w:p>");
        let body = format!("<w:document><w:body>{}{}{}{}{}</w:body></w:document>", p("5", 0, "A"), p("5", 1, "B"), p("6", 0, "X"), p("5", 1, "C"), p("5", 0, "D"));
        let d = parse_document_xml_full(&body, None, Some(numbering), &Default::default(), &Default::default(), true);
        let l = crate::layout::layout(&d, &crate::layout::MonoMetrics);
        let lines: Vec<String> = l.lines.iter().map(|x| x.cells.iter().map(|c| c.ch).collect::<String>()).collect();
        assert_eq!(lines, vec!["1.A", "a)B", "\u{2022}X", "b)C", "2.D"]);
    }
}
