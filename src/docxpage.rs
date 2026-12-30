//! What belongs to the page in a DOCX (round 2.0.13, issue 56): margins
//! set by codes at the top of the document become the margins of the
//! section; `[Pg Numbering]` becomes a PAGE field in the header or footer;
//! `[Suppress]` and `[Center Pg]` at the top of a page that starts the
//! document or follows a `[HPg]` become a section of their own with a
//! first page header and footer (`w:titlePg`) and `w:vAlign`.
//!
//! Word has nothing for one page in the middle of flowing text: a
//! `[Suppress]` or `[Center Pg]` on a page that a soft page break starts
//! stays in the private stream only.

use crate::doc::{Code, Document, El, Occurrence};
use crate::fmt::{Fmt, NumMethod, NumOp, SUP_PG_BC, SUP_PGNUM};

/// How many elements at the start of `els` come before the first text
/// (a character, a table, columns, a box, a note).
fn lead_len(els: &[El]) -> usize {
    els.iter()
        .position(|e| match e {
            El::Ch(_) => true,
            El::Code(c) => matches!(c, Code::TblDef { .. } | Code::ColOn | Code::GBox(_) | Code::GLine(_) | Code::Note { .. }),
        })
        .unwrap_or(els.len())
}

/// The codes in force before the first text of the document: the Initial
/// Codes, then the codes at its top.
fn lead_codes(doc: &Document) -> impl Iterator<Item = &Code> {
    doc.initial_codes.iter().chain(doc.els[..lead_len(&doc.els)].iter()).filter_map(|e| e.code())
}

/// The document with the margins its first codes set as the margins it
/// starts with (`[L/R Mar]` and `[T/B Mar]` before any text): in Word
/// they are the margins of the page, not indents of every paragraph.
/// `None`: there are none.
pub fn page_setup(doc: &Document) -> Option<Document> {
    let (mut lr, mut tb) = (None, None);
    for c in lead_codes(doc) {
        match c {
            Code::LRMargin { left, right } => lr = Some((*left, *right)),
            Code::TBMargin { top, bottom } => tb = Some((*top, *bottom)),
            _ => {}
        }
    }
    if lr.is_none() && tb.is_none() {
        return None;
    }
    let mut d = doc.clone();
    if let Some((l, r)) = lr {
        (d.init.left, d.init.right) = (l, r);
    }
    if let Some((t, b)) = tb {
        (d.init.top, d.init.bottom) = (t, b);
    }
    Some(d)
}

/// A stretch of the main text that is a section in Word because of what
/// its first page asks for.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct PageSect {
    /// Index of its first element (0, or the one behind a `[HPg]`).
    pub start: usize,
    /// `[Suppress]` bits of its first page.
    pub suppress: u8,
    /// `[Center Pg]`: the section is that page alone.
    pub center: bool,
    /// `[Cntr Pgs:On]` in force.
    pub pages: bool,
    /// `[Force:Odd]` (true) or `[Force:Even]` at its top (not for the first).
    pub force: Option<bool>,
    /// `[Pg Num:n]` at its top (not for the first: `start_numbering`).
    pub number: Option<u32>,
    /// How its page numbers are written.
    pub method: NumMethod,
    /// The headers and footers of its first page and of the pages behind
    /// it (indices of their codes).
    pub top: Vec<usize>,
    pub heads: Vec<usize>,
}

/// A header or footer code changes what is in force.
fn head(els: &[El], k: usize, now: &mut Vec<usize>) {
    let which = |k: usize| if let El::Code(Code::HeadFoot { which, .. }) = &els[k] { *which } else { 255 };
    match &els[k] {
        El::Code(Code::HeadFoot { which: w, occ, .. }) if *w < crate::doc::HF_WATERMARK => match now.iter().position(|x| which(*x) == *w) {
            Some(p) if *occ == Occurrence::Discontinue => {
                now.remove(p);
            }
            Some(p) => now[p] = k,
            None if *occ == Occurrence::Discontinue => {}
            None => now.push(k),
        },
        _ => {}
    }
}

/// How page numbers are written, and `[Cntr Pgs]`, behind the code `c`.
fn follow(c: &Code, method: &mut NumMethod, pages: &mut bool) {
    match c {
        Code::PageNumber(_) => *method = NumMethod::Numbers,
        Code::Fmt(Fmt::PgNumRoman(_)) => *method = NumMethod::LowerRoman,
        Code::Fmt(Fmt::PgNum { which: 0, op: NumOp::Method(m) }) => *method = *m,
        Code::Fmt(Fmt::CenterPages(on)) => *pages = *on,
        _ => {}
    }
}

/// The sections of the main text: the first, and one at every `[HPg]`
/// behind which the page asks for something of its own before its text,
/// has other headers, footers or page numbers than the page before, or
/// in front of which a centred page ends.  `method`, `pages`: what is in
/// force at the start.
pub fn plan(els: &[El], method: NumMethod, pages: bool) -> Vec<PageSect> {
    let mut out: Vec<PageSect> = vec![];
    let mut start = 0;
    let mut cols = false;
    let (mut method, mut pages, mut heads) = (method, pages, vec![]);
    loop {
        let mut s = PageSect { start, ..Default::default() };
        let mut lead = start + lead_len(&els[start..]);
        for k in start..lead {
            match els[k].code() {
                Some(Code::Suppress(b)) => s.suppress |= *b,
                Some(Code::CenterPage) => s.center = true,
                Some(Code::Fmt(Fmt::Force { odd })) if start > 0 => s.force = Some(*odd),
                Some(Code::HPg) => {
                    lead = k;
                    break;
                }
                Some(c) => {
                    // (those of the first are in `method` and `pages`)
                    if start > 0 {
                        s.number = match c {
                            Code::PageNumber(n) | Code::Fmt(Fmt::PgNumRoman(n) | Fmt::PgNum { which: 0, op: NumOp::Set(n) }) => Some(*n),
                            _ => s.number,
                        };
                        follow(c, &mut method, &mut pages);
                    }
                    head(els, k, &mut heads);
                }
                None => {}
            }
        }
        // the next [HPg] that is a page break (not one between columns),
        // and what the text up to it changes for the pages behind; a
        // header behind the first lines is that of the second page
        s.top = heads.clone();
        let mut near = None;
        let mut next = None;
        let mut text = 0;
        // (still the first line of the page, as far as that can be told
        // here: a header in it is that of this page)
        let mut line = true;
        for (k, e) in els.iter().enumerate().skip(start) {
            match e {
                El::Code(Code::ColOn) => cols = true,
                El::Code(Code::ColOff) => cols = false,
                El::Code(Code::HPg) if !cols => {
                    next = Some(k + 1);
                    break;
                }
                El::Ch(_) => {
                    text += 1;
                    line &= text <= 60;
                }
                // (a table takes lines of its own)
                El::Code(Code::HRt | Code::TblDef { .. }) => line = false,
                El::Code(Code::HeadFoot { .. }) if k >= lead => {
                    head(els, k, &mut heads);
                    if line {
                        s.top = heads.clone();
                    } else if text < 2500 {
                        near = Some(heads.clone());
                    }
                }
                _ => {}
            }
        }
        s.heads = near.unwrap_or_else(|| s.top.clone());
        (s.method, s.pages) = (method, pages);
        for c in els[lead..next.unwrap_or(els.len())].iter().filter_map(|e| e.code()) {
            follow(c, &mut method, &mut pages);
        }
        let own = s.suppress != 0 || s.center || s.force.is_some() || s.number.is_some() || s.top != s.heads;
        if start == 0 || own || out.last().is_some_and(|p| p.center || p.pages != s.pages || p.method != s.method || p.heads != s.top) {
            out.push(s);
        }
        match next {
            Some(n) => start = n,
            None => break,
        }
    }
    out
}

/// Do all sections have the same headers and footers on all pages?
pub fn same_heads(plan: &[PageSect]) -> bool {
    plan.iter().all(|s| s.top == s.heads && s.heads == plan[0].heads)
}

/// `[Pg Numbering]` in force at the top of the document: the position
/// (1–8) and the `[Pg Num Style]` (`\u{2}` where the number stands).
pub fn numbering(doc: &Document) -> Option<(u8, String)> {
    let (mut pos, mut style) = (0u8, String::from("\u{2}"));
    for c in lead_codes(doc) {
        match c {
            Code::PageNumberPos(p) => pos = *p,
            Code::Fmt(Fmt::PgNumStyle(s)) => style = s.replace("^B", "\u{2}"),
            _ => {}
        }
    }
    (1..=8).contains(&pos).then_some((pos, style))
}

/// Word's PAGE field (the current page number), as runs with the run
/// properties `rpr` (`<w:rPr>…</w:rPr>` or nothing).
pub fn page_field(rpr: &str) -> String {
    let r = |x: &str| format!("<w:r>{rpr}{x}</w:r>");
    [r("<w:fldChar w:fldCharType=\"begin\"/>"), r("<w:instrText xml:space=\"preserve\"> PAGE </w:instrText>"), r("<w:fldChar w:fldCharType=\"separate\"/>"), r("<w:t>1</w:t>"), r("<w:fldChar w:fldCharType=\"end\"/>")].concat()
}

/// A page number format as runs: its text, a PAGE field where the number
/// stands (the other numbers of 6.x have no field in Word: left out).
pub fn styled_number(style: &str, rpr: &str) -> String {
    let mut out = String::new();
    let mut text = String::new();
    let flush = |text: &mut String, out: &mut String| {
        if !text.is_empty() {
            out.push_str(&format!("<w:r>{rpr}<w:t xml:space=\"preserve\">{}</w:t></w:r>", crate::docx::xml_esc(text)));
            text.clear();
        }
    };
    for ch in style.replace("^B", "\u{2}").chars() {
        if ch == '\u{2}' {
            flush(&mut text, &mut out);
            out.push_str(&page_field(rpr));
        } else {
            text.push(ch);
        }
    }
    flush(&mut text, &mut out);
    out
}

/// An empty line in a header or footer.
const EMPTY: &str = "<w:p><w:pPr><w:spacing w:before=\"0\" w:after=\"0\"/></w:pPr></w:p>";

/// An empty line below the paragraphs `body`, set like the last of them
/// (a reader then sees no change of format in it, and drops it).
pub fn empty_line(body: &str) -> String {
    let last = body.rfind("<w:p><w:pPr>").and_then(|a| body[a..].find("</w:pPr>").map(|b| &body[a..a + b + 8]));
    match last {
        Some(p) if !["<w:numPr>", "<w:sectPr", "<w:framePr", "<w:pBdr>"].iter().any(|x| p.contains(x)) => format!("{p}</w:p>"),
        _ => EMPTY.to_string(),
    }
}

/// The paragraph of the page number: `side` 0 left, 1 centre, 2 right.
fn number_para(style: &str, side: u8) -> String {
    let jc = ["left", "center", "right"][side.min(2) as usize];
    format!("<w:p><w:pPr><w:spacing w:before=\"0\" w:after=\"0\"/><w:jc w:val=\"{jc}\"/></w:pPr>{}</w:p>", styled_number(style, ""))
}

/// A header (`top`) or footer text with the page number: the number on
/// the first line of the page above the header, or on its last line
/// below the footer; with no header or footer an empty line between the
/// number and the text of the page, as 5.1 prints it.
fn with_number(body: &str, style: &str, side: u8, top: bool) -> String {
    let num = number_para(style, side);
    match (top, body.is_empty() || body == "<w:p/>") {
        (true, true) => format!("{num}{EMPTY}"),
        (true, false) => format!("{num}{body}"),
        (false, true) => format!("{EMPTY}{num}"),
        (false, false) => format!("{body}{num}"),
    }
}

/// Where the number of position `pos` stands: at the top?, and its side
/// on odd and on even pages.
fn place(pos: u8) -> (bool, u8, u8) {
    match pos {
        1 => (true, 0, 0),
        2 => (true, 1, 1),
        3 => (true, 2, 2),
        4 => (true, 2, 0),
        5 => (false, 0, 0),
        6 => (false, 1, 1),
        7 => (false, 2, 2),
        _ => (false, 2, 0),
    }
}

/// `[Pg Numbering]` into the headers or footers (`hf`: which 0–3,
/// occurrence, paragraphs): each of the kind gets the number; with none
/// there is one for it alone; alternating sides: one for odd and one for
/// even pages.
pub fn place_numbers(doc: &Document, hf: &mut Vec<(u8, Occurrence, String)>) {
    let Some((pos, style)) = numbering(doc) else { return };
    let (top, odd, even) = place(pos);
    let kind = |w: u8| (w < 2) == top;
    let base = if top { 0u8 } else { 2 };
    if !hf.iter().any(|x| kind(x.0) && x.1 != Occurrence::Even) {
        let occ = if hf.iter().any(|x| x.1 == Occurrence::Even) { Occurrence::Odd } else { Occurrence::Every };
        hf.push((base, occ, String::new()));
    }
    // (odd and even pages differ, here or in the other kind: Word then
    // shows what is for all pages on odd pages only)
    let split = odd != even || hf.iter().any(|x| x.1 == Occurrence::Even);
    if split && !hf.iter().any(|x| kind(x.0) && x.1 == Occurrence::Even) {
        let twin = hf.iter().find(|x| kind(x.0) && x.1 == Occurrence::Every).map(|x| x.2.clone()).unwrap_or_default();
        hf.push((base + 1, Occurrence::Even, twin));
    }
    for (_, occ, body) in hf.iter_mut().filter(|x| kind(x.0)) {
        *body = with_number(body, &style, if *occ == Occurrence::Even { even } else { odd }, top);
    }
}

/// The header and the footer of a first page with `[Suppress]` bits
/// `bits`, from the headers and footers as they are without the page
/// number (`hf`): what is not suppressed of those for odd or all pages,
/// and the number where it is not (`SUP_PG_BC`: at the bottom centre).
pub fn first_page(doc: &Document, hf: &[(u8, Occurrence, String)], bits: u8) -> (String, String) {
    let text = |top: bool| -> String {
        hf.iter().filter(|x| (x.0 < 2) == top && x.1 != Occurrence::Even && bits & (4 << x.0.min(3)) == 0).map(|x| x.2.as_str()).collect()
    };
    let (mut head, mut foot) = (text(true), text(false));
    let style = numbering(doc);
    if bits & SUP_PG_BC != 0 {
        let style = style.map_or(String::from("\u{2}"), |s| s.1);
        foot = with_number(&foot, &style, 1, false);
    } else if let (Some((pos, style)), true) = (style, bits & SUP_PGNUM == 0) {
        let (top, odd, _) = place(pos);
        if top {
            head = with_number(&head, &style, odd, true);
        } else {
            foot = with_number(&foot, &style, odd, false);
        }
    }
    (head, foot)
}

/// The mark in a `w:sectPr` where the references to the header and
/// footer of its first page go (`\u{1}FIRST<bits>\u{1}`).
pub fn first_mark(bits: u8) -> String {
    format!("\u{1}FIRST{bits}\u{1}")
}

/// The marks of `first_mark` in `body` put right: for every set of bits
/// a header and a footer part (added to `hf`, behind those the
/// references of the sections name) and the references to them.
pub fn resolve_first(doc: &Document, body: &str, plain: &[(u8, Occurrence, String)], hf: &mut Vec<(u8, Occurrence, String)>) -> String {
    let mut out = body.to_string();
    if !out.contains("\u{1}FIRST") {
        return out;
    }
    for bits in 1..=255u8 {
        let mark = first_mark(bits);
        if !out.contains(&mark) {
            continue;
        }
        let (head, foot) = first_page(doc, plain, bits);
        let k = hf.len();
        hf.push((0, Occurrence::Every, head));
        hf.push((2, Occurrence::Every, foot));
        out = out.replace(&mark, &first_refs(k));
    }
    out
}

/// The references to the header part `k` and the footer part behind it,
/// for a first page.
pub fn first_refs(k: usize) -> String {
    format!("<w:headerReference w:type=\"first\" r:id=\"rIdHF{k}\"/><w:footerReference w:type=\"first\" r:id=\"rIdHF{}\"/>", k + 1)
}
