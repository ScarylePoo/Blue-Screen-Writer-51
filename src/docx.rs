//! .docx (Office Open XML) writer and reader.
//!
//! Writing: the WP code stream is converted to paragraphs and runs that
//! Word understands.  A private part `wp51/stream.txt` keeps the exact
//! codes; it is only trusted on reading if document.xml is unchanged
//! (hash check), i.e. nobody edited the file in another program since.

use crate::doc::*;
use crate::stream;
use quick_xml::Reader;
use quick_xml::events::Event;
use std::io::{Read, Write};

const W_NS: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const STREAM_PART: &str = "wp51/stream.txt";
const STREAM_REL: &str = "http://wp51-native.local/relationships/codestream";

fn fnv(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in data {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub(crate) fn xml_esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            c if (c as u32) < 0x20 && c != '\t' && c != '\n' && c != '\r' => {}
            c => o.push(c),
        }
    }
    o
}

fn twips(wpu: i32) -> i32 {
    // 1 twip = 1/1440 inch; WPU = 1/1200 inch
    (wpu as i64 * 1440 / 1200) as i32
}

fn wpu_from_twips(t: i32) -> i32 {
    (t as i64 * 1200 / 1440) as i32
}

/// A measure of a file in twips (nothing when it is no measure a page of
/// up to 60 inches can have: such numbers say nothing).
fn file_twips(v: String) -> Option<i32> {
    v.trim().parse::<i32>().ok().filter(|t| t.unsigned_abs() <= 60 * 1440)
}

/// The same in our units.
fn file_wpu(v: String) -> Option<i32> {
    file_twips(v).map(wpu_from_twips)
}

/// The inverse of `twips`: a measure comes back as it was written.
pub fn wpu_of_twips(t: i32) -> i32 {
    t.signum() * (-((-(t.unsigned_abs() as i64) * 1200).div_euclid(1440))) as i32
}

/// How far the `n`-th `[->Indent]` of a paragraph goes behind the left
/// margin at `left`: to the tab stops, and every 0.5" behind the last.
fn indent_stop(ts: &TabSet, left: i32, n: usize) -> i32 {
    let mut p: Vec<i32> = ts.stops.iter().map(|t| t.pos - if ts.relative { 0 } else { left }).filter(|p| *p > 0).collect();
    p.sort();
    match (n, p.last()) {
        (0, _) => 0,
        (n, _) if n <= p.len() => p[n - 1],
        (n, last) => (last.map_or(0, |l| l / 600) + (n - p.len()) as i32) * 600,
    }
}

/// `w:ind` of a paragraph as codes: other margins than those of the page
/// (how far they are moved), a first line indent, and `[->Indent]`,
/// `[->Indent<-]` and `[<-Mar Rel]` in front of the text.
#[derive(Clone, Debug, Default, PartialEq)]
struct ParIndent {
    moved: (i32, i32),
    first: i32,
    codes: Vec<El>,
}

/// What our own files say of an indent `w:ind` alone does not: the name of
/// a hidden bookmark at the start of the paragraph (`_bsw`, a number of its
/// own, `_`; Word shows no name that begins with `_`).  Behind it the left,
/// right and first line indent it was written for (somebody who sets others
/// in Word means those), how far the left margin is moved, `s` or `d` for
/// `[->Indent]` or `[->Indent<-]`, how many of them, and how many
/// `[<-Mar Rel]`.
fn ind_mark(id: u32, (l, r, first): (i32, i32, i32), moved: i32, both: bool, steps: usize, back: usize) -> String {
    let b36 = |mut n: u32, len: usize| {
        let mut s = vec![];
        while n > 0 || s.len() < len {
            s.push(char::from_digit(n % 36, 36).unwrap_or('0'));
            n /= 36;
        }
        s.iter().rev().collect::<String>()
    };
    let at = |t: i32| b36((t + MARK_ZERO).clamp(0, 2 * MARK_ZERO) as u32, 4);
    format!("_bsw{}_{}{}{}{}{}{}{}", b36(id, 1), at(l), at(r), at(first), at(moved), if both { 'd' } else { 's' }, b36(steps.min(35) as u32, 1), b36(back.min(35) as u32, 1))
}

/// (a number of `ind_mark` is never negative: this one is 0)
const MARK_ZERO: i32 = 100_000;

/// The indent of a paragraph whose text starts with the bookmark of
/// `ind_mark` in `xml`, if it is still the one written there.
fn marked_indent(xml: &str, ind: crate::docx_styles::Ind) -> Option<ParIndent> {
    let name = xml.split("\"_bsw").nth(1)?.split('"').next()?.split('_').nth(1)?.as_bytes();
    if name.len() != 19 || !name.is_ascii() {
        return None;
    }
    let num = |a: usize, b: usize| u32::from_str_radix(std::str::from_utf8(&name[a..b]).ok()?, 36).ok();
    let at = |k: usize| Some(num(k * 4, k * 4 + 4)? as i32 - MARK_ZERO);
    let (l, r, first) = (ind.left.unwrap_or(0), ind.right.unwrap_or(0), ind.first.unwrap_or(0));
    let same = |k: usize, v: i32| at(k).is_some_and(|w| (w - v).abs() <= 1);
    if !(same(0, l) && same(1, r) && same(2, first)) {
        return None;
    }
    let (moved, both) = (at(3)?, name[16].eq_ignore_ascii_case(&b'd'));
    let (steps, back) = (num(17, 18)? as usize, num(18, 19)? as usize);
    let right = if both { r - (l - moved) } else { r };
    Some(ParIndent { moved: (wpu_of_twips(moved), wpu_of_twips(right)), first: if steps + back > 0 { 0 } else { wpu_of_twips(first) }, codes: indent_codes(steps, both, back) })
}

/// Whether the bookmark of `ind_mark` in the paragraph `xml` stands in
/// front of its text (the number of a note and the space behind it are
/// none of it).
fn mark_leads(xml: &str) -> bool {
    let front = xml.split("\"_bsw").next().unwrap_or("");
    front.split('<').all(|x| x.split_once('>').is_none_or(|(_, text)| text.trim().is_empty()))
}

fn indent_codes(n: usize, both: bool, back: usize) -> Vec<El> {
    let c = if both { Code::DblIndent } else { Code::Indent };
    vec![El::Code(c); n].into_iter().chain(vec![El::Code(Code::MarRel); back]).collect()
}

/// An indent at a tab stop is `[->Indent]`, any other one the margins
/// (where our own files mean something else they say so: `ind_mark`).
/// `now`: how far the margins are moved in the paragraph before.
fn par_indent(ind: crate::docx_styles::Ind, stop: &dyn Fn(usize) -> i32, now: (i32, i32)) -> ParIndent {
    let (l, r, first) = (ind.left.unwrap_or(0), ind.right.unwrap_or(0), ind.first.unwrap_or(0));
    // `[<-Mar Rel]` for a first line that begins half inches further left
    let back_of = |first: i32| if first <= 0 && first % 720 == 0 { Some((-first / 720) as usize) } else { None };
    let back = back_of(first);
    if let Some(back) = back.filter(|_| l > 0) {
        for n in 1..=8usize {
            let s = twips(stop(n));
            if (s - l).abs() <= 1 && back <= n && (r == 0 || (r - l).abs() <= 1) {
                return ParIndent { codes: indent_codes(n, r != 0, back), ..Default::default() };
            }
        }
        // (behind margins that are moved already)
        for n in 1..=8usize {
            let (nl, nr, s) = (twips(now.0), twips(now.1), twips(stop(n)));
            if now != (0, 0) && (nl + s - l).abs() <= 1 && back <= n && ((r - nr).abs() <= 1 || (r - nr - s).abs() <= 1) {
                return ParIndent { moved: now, first: 0, codes: indent_codes(n, (r - nr).abs() > 1, back) };
            }
        }
    }
    let one = back == Some(1);
    ParIndent { moved: (wpu_of_twips(l), wpu_of_twips(r)), first: if one { 0 } else { wpu_of_twips(first) }, codes: if one { indent_codes(0, false, 1) } else { vec![] } }
}

/// The tab stops of a paragraph of Word as ours (none: `init`).
fn word_tabs(para: &[TabStop], init: &TabSet) -> TabSet {
    if para.is_empty() {
        return init.clone();
    }
    // Word continues with default stops every 0.5" after the last one
    let mut stops = para.to_vec();
    stops.sort_by_key(|t| t.pos);
    let last = stops.last().map(|t| t.pos).unwrap_or(0);
    let mut p = (last / 600 + 1) * 600;
    while p <= 9600 {
        stops.push(TabStop { pos: p, kind: TabKind::Left, dot_leader: false });
        p += 600;
    }
    TabSet { stops, relative: true }
}

#[derive(Clone, PartialEq)]
struct RunProps {
    attrs: AttrSet,
    font: FontSpec,
    /// tracked change: (deleted?, author, date)
    rev: Option<(bool, String, String)>,
    /// inside a hyperlink (gets Word's "Hyperlink" character style)
    link: bool,
    /// character style (a paired style used inside a paragraph)
    rstyle: Option<String>,
    /// print colour `0xRRGGBB` (0 = none)
    color: u32,
    /// after a [Speller/Grammatik:Off]: Word's "do not check spelling or grammar"
    noproof: bool,
}

static REV_ID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);

fn rpr_xml(rp: &RunProps, base: &FontSpec, gray: bool) -> String {
    let a = rp.attrs;
    let mut s = String::new();
    if rp.link {
        s.push_str("<w:rStyle w:val=\"Hyperlink\"/>");
    }
    if let Some(st) = &rp.rstyle {
        s.push_str(&format!("<w:rStyle w:val=\"{}Char\"/>", crate::docx_styles::style_id(st)));
    }
    if rp.font.name != base.name {
        let n = xml_esc(&rp.font.name);
        s.push_str(&format!("<w:rFonts w:ascii=\"{n}\" w:hAnsi=\"{n}\" w:cs=\"{n}\" w:eastAsia=\"{n}\"/>"));
    }
    if a.has(Attr::Bold) {
        s.push_str("<w:b/><w:bCs/>");
    }
    if a.has(Attr::Italic) {
        s.push_str("<w:i/><w:iCs/>");
    }
    if a.has(Attr::SmallCaps) {
        s.push_str("<w:smallCaps/>");
    }
    if a.has(Attr::Strikeout) {
        s.push_str("<w:strike/>");
    }
    if a.has(Attr::Outline) {
        s.push_str("<w:outline/>");
    }
    if a.has(Attr::Shadow) {
        s.push_str("<w:shadow/>");
    }
    if rp.noproof {
        s.push_str("<w:noProof/>");
    }
    if a.has(Attr::Hidden) {
        s.push_str("<w:vanish/>");
    }
    if a.has(Attr::Redline) {
        s.push_str("<w:color w:val=\"C00000\"/>");
    } else if rp.color != 0 {
        s.push_str(&format!("<w:color w:val=\"{}\"/>", crate::pcolor::hex(rp.color)));
    } else if gray {
        let g = crate::page::WATERMARK_GRAY;
        s.push_str(&format!("<w:color w:val=\"{g:02X}{g:02X}{g:02X}\"/>"));
    }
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
    let half_pts = (rp.font.size_cpt as i64 * pct / 100 / 50) as i64;
    if rp.font.size_cpt != base.size_cpt || pct != 100 {
        s.push_str(&format!("<w:sz w:val=\"{half_pts}\"/><w:szCs w:val=\"{half_pts}\"/>"));
    }
    if a.has(Attr::DblUnderline) {
        s.push_str("<w:u w:val=\"double\"/>");
    } else if a.has(Attr::Underline) {
        s.push_str("<w:u w:val=\"single\"/>");
    }
    if a.has(Attr::Superscript) {
        s.push_str("<w:vertAlign w:val=\"superscript\"/>");
    } else if a.has(Attr::Subscript) {
        s.push_str("<w:vertAlign w:val=\"subscript\"/>");
    }
    // ([Num Form]: what Word has beside its first set of properties)
    for (bit, x) in NUM_FORMS {
        if a.forms() & bit != 0 {
            s.push_str(x);
        }
    }
    if s.is_empty() { s } else { format!("<w:rPr>{s}</w:rPr>") }
}

/// The number forms of `[Num Form]` as run properties of Word 2010.
pub(crate) const NUM_FORMS: [(u32, &str); 4] = [
    (AttrSet::LINING, "<w14:numForm w14:val=\"lining\"/>"),
    (AttrSet::OLD_STYLE, "<w14:numForm w14:val=\"oldStyle\"/>"),
    (AttrSet::PROPORTIONAL, "<w14:numSpacing w14:val=\"proportional\"/>"),
    (AttrSet::TABULAR, "<w14:numSpacing w14:val=\"tabular\"/>"),
];

/// The names a part needs for what `body` holds besides `w:` (a program
/// that does not know them is told to pass over them).
fn w14_names(body: &str) -> &'static str {
    if body.contains("<w14:") {
        " xmlns:w14=\"http://schemas.microsoft.com/office/word/2010/wordml\" xmlns:mc=\"http://schemas.openxmlformats.org/markup-compatibility/2006\" mc:Ignorable=\"w14\""
    } else {
        ""
    }
}

/// A paragraph that starts with `[Drop Cap]` and a letter (only codes
/// that take no room in between): the indices of the code and the letter.
pub(crate) fn drop_cap_at(els: &[El]) -> Option<(usize, usize)> {
    let mut code = None;
    for (k, e) in els.iter().enumerate() {
        match e {
            El::Code(Code::Fmt(crate::fmt::Fmt::DropCap { lines, .. })) if *lines > 1 => code = Some(k),
            El::Ch(c) if *c != ' ' => return code.map(|c| (c, k)),
            e if crate::editor::is_invisible(e) => {}
            _ => return None,
        }
    }
    None
}

/// Word's drop cap: a paragraph that holds only the letter, in a frame
/// `lines` lines high which the following paragraph flows around.
fn drop_cap_xml(text: &str, lines: u8, margin: bool, opt: &crate::fmt::DropOpt, rp: &RunProps, spacing: u32, base: &FontSpec) -> String {
    let size = rp.font.size_cpt;
    let line_h = (size as i64 * 12 / 72 * spacing as i64 / 100) as i32;
    let big = crate::layout::drop_cap_size(size, lines, line_h);
    let mut rp = rp.clone();
    rp.font.size_cpt = big;
    // [Drop Cap Def]: the cap's own font and attributes; Word has the cap
    // in the text or in the margin, nothing between (half or more of it
    // out: in the margin), and no text through it but `through`
    if !opt.font.is_empty() {
        rp.font.name = opt.font.clone();
    }
    rp.attrs.0 |= opt.attrs.0;
    let margin = margin || opt.pct >= 50;
    let wrap = if opt.wrap { "around" } else { "through" };
    // the enlarged letter hangs lower in its line: lift it onto the base line
    let lower = ((big as i64 - size as i64) * 4 / 1000).max(0);
    let rpr = rpr_xml(&rp, base, false).replacen("<w:sz ", &format!("<w:position w:val=\"-{lower}\"/><w:sz "), 1);
    let line = 240 * spacing as i64 / 100 * lines as i64;
    let (kind, anchor) = if margin { ("margin", "page") } else { ("drop", "text") };
    // (Shift Text Right: the room between the cap and the text; Word has
    // no shift to the left)
    let hspace = if opt.shift > 0 { format!(" w:hSpace=\"{}\"", opt.shift as i64 * 1440 / crate::doc::WPU_PER_INCH as i64) } else { String::new() };
    format!(
        "<w:p><w:pPr><w:keepNext/><w:framePr w:dropCap=\"{kind}\" w:lines=\"{lines}\"{hspace} w:wrap=\"{wrap}\" w:vAnchor=\"text\" w:hAnchor=\"{anchor}\"/><w:spacing w:before=\"0\" w:after=\"0\" w:line=\"{line}\" w:lineRule=\"exact\"/><w:textAlignment w:val=\"baseline\"/></w:pPr><w:r>{rpr}<w:t>{}</w:t></w:r></w:p>",
        xml_esc(text)
    )
}

struct ParaFmt {
    just: Justify,
    left: i32,
    right: i32,
    spacing: u32,
    tabs: TabSet,
    /// paragraph margins: left and right adjustment, first line indent
    /// (WPU), paragraph spacing (hundredths of a line)
    par: (i32, i32, i32, u32),
    /// `[Ln Height]`
    height: Option<i32>,
}

/// Build word/document.xml from the code stream.
/// Footnotes, endnotes, headers and footers collected while writing.
#[derive(Default)]
pub struct Parts {
    pub foot: Vec<String>,
    pub end: Vec<String>,
    /// (which 0..3, occurrence, paragraphs xml)
    pub hf: Vec<(u8, Occurrence, String)>,
    /// Watermarks (which 4..5, occurrence, the text box as a run); they
    /// go into the header parts when the body is done.
    pub wm: Vec<(u8, Occurrence, String)>,
    /// Writing watermark text: the runs are gray.
    pub gray: bool,
    /// Writing the text of a table cell.
    pub in_cell: bool,
    /// Comment texts (word/comments.xml), id = index.
    pub comments: Vec<String>,
    /// Bookmarks written so far (ids for cross-reference targets).
    pub bookmarks: u32,
    /// Section breaks written for text columns so far.
    pub sections: usize,
    /// Newspaper columns still on at the end of the document.
    pub final_cols: Option<Vec<(i32, i32)>>,
    /// The newspaper columns being written have a line between them.
    pub col_sep: &'static str,
    /// External hyperlink targets (relationship rIdL{index}).
    pub links: Vec<String>,
    /// > 0 while writing notes/headers (parts without their own hyperlink
    /// relationships: links there are kept as plain text).
    pub nested: u32,
    /// Writing the text of a note: `footnoteRef` or `endnoteRef`, the
    /// number mark a `[Note Num]` in it becomes.
    pub note_ref: &'static str,
    /// Paragraph number definitions used (numbering.xml; numId = index + 1).
    pub nums: Vec<ParNumDef>,
    /// The definition in force in the main text (index into `nums`), and
    /// whether the text written next is part of the main text (the text
    /// itself, a table cell, a parallel column): its numbers belong to
    /// that definition, and a definition in it holds behind it.
    pub list_cur: Option<usize>,
    pub list_share: bool,
    /// Pictures for word/media (gfxdocx.rs).
    pub media: crate::gfxdocx::Media,
    /// The sections the pages ask for (docxpage.rs), the one being
    /// written, and whether a `w:sectPr` was written for it already.
    pub sect_plan: Vec<crate::docxpage::PageSect>,
    pub sect_no: usize,
    pub sect_used: bool,
    /// Where the elements of the main text start (their address): the
    /// text being written is the main text itself, not a cell of it.
    pub sect_main: usize,
}

/// A Word bookmark name for a WP target name: letters, digits and `_`,
/// starting with a letter, at most 40 characters.
fn bookmark_name(name: &str) -> String {
    let mut s: String = name.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
    if !s.chars().next().is_some_and(|c| c.is_alphabetic()) {
        s.insert_str(0, "T_");
    }
    format!("WPT_{}", s.chars().take(36).collect::<String>())
}

/// Placeholder for the header/footer references of section `no`.
fn sect_mark(no: usize) -> String {
    format!("\u{1}SECTREFS{no}\u{1}")
}

/// Word makes the columns in front of a continuous section break equally
/// long.  A document with newspaper columns that are not balanced says
/// so in its settings (one setting for the whole document: with both
/// kinds in it, the balanced ones win).
fn compat_xml(doc: &Document, forms: bool) -> String {
    let has = |k: ColKind| doc.els.iter().any(|e| matches!(e, El::Code(Code::ColDef { kind, .. }) if *kind == k));
    let mut x = String::new();
    if has(ColKind::Newspaper) && !has(ColKind::Balanced) {
        x.push_str("<w:noColumnBalance/>");
    }
    // (Word passes over number forms in a file that does not say it is
    // of Word 2010 at least)
    if forms {
        x.push_str("<w:compatSetting w:name=\"compatibilityMode\" w:uri=\"http://schemas.microsoft.com/office/word\" w:val=\"14\"/>");
    }
    if x.is_empty() { x } else { format!("<w:compat>{x}</w:compat>") }
}

/// `<w:sectPr>` with page size and margins (and newspaper columns).
fn sect_pr(doc: &Document, parts: &mut Parts, cols: Option<&[(i32, i32)]>) -> String {
    let init = &doc.init;
    let sep = parts.col_sep;
    let (pw, ph, orient) = crate::fmtdocx::page_size(doc);
    // what the pages of this section ask for (docxpage.rs): the first
    // `w:sectPr` of a section that a [HPg] starts begins a page, and it
    // alone holds what is for its first page
    let own = parts.sect_plan.get(parts.sect_no).cloned().unwrap_or_default();
    let px = if parts.sect_used { None } else { Some(&own) };
    let continuous = parts.sections > 0 && (parts.sect_used || parts.sect_no == 0);
    // (the number the document starts with: in its first section only,
    // or every section would start with it again)
    let number = if parts.sections == 0 { crate::fmtdocx::start_numbering(doc).0 } else { px.and_then(|s| s.number) };
    let num = crate::fmtdocx::pg_num_xml((number, own.method, false));
    let valign = if own.center || own.pages { "<w:vAlign w:val=\"center\"/>" } else { "" };
    parts.sect_used = true;
    let heads = !crate::docxpage::same_heads(&parts.sect_plan);
    let (first_refs, title) = match px.filter(|s| s.suppress != 0 || heads && s.top != s.heads).map(|s| s.suppress) {
        Some(b) => (crate::docxpage::first_mark(b), "<w:titlePg/>"),
        None => (String::new(), ""),
    };
    let lnnum = crate::fmtdocx::ln_num_xml(doc) + &num;
    let pgb = crate::borders::pg_borders_xml(doc);
    let ty = match px.and_then(|s| s.force) {
        _ if continuous => "<w:type w:val=\"continuous\"/>",
        Some(true) => "<w:type w:val=\"oddPage\"/>",
        Some(false) => "<w:type w:val=\"evenPage\"/>",
        None => "",
    };
    // (whose headers and footers: `document_xml`)
    let refs = sect_mark(parts.sect_no);
    let gutter = twips(crate::pagex::binding(doc));
    let mut c = String::new();
    if let Some(cols) = cols.filter(|c| c.len() > 1) {
        let w: Vec<i32> = cols.iter().map(|(a, b)| b - a).collect();
        let gaps: Vec<i32> = cols.windows(2).map(|p| p[1].0 - p[0].1).collect();
        if w.iter().all(|x| *x == w[0]) && gaps.iter().all(|g| *g == gaps[0]) {
            c = format!("<w:cols w:num=\"{}\"{sep} w:space=\"{}\"/>", cols.len(), twips(gaps[0]));
        } else {
            c = format!("<w:cols w:num=\"{}\"{sep} w:space=\"{}\" w:equalWidth=\"0\">", cols.len(), twips(gaps[0]));
            for (k, wd) in w.iter().enumerate() {
                c.push_str(&format!("<w:col w:w=\"{}\" w:space=\"{}\"/>", twips(*wd), twips(gaps.get(k).copied().unwrap_or(0))));
            }
            c.push_str("</w:cols>");
        }
    }
    format!(
        "<w:sectPr>{refs}{first_refs}{ty}<w:pgSz w:w=\"{}\" w:h=\"{}\"{orient}/><w:pgMar w:top=\"{}\" w:right=\"{}\" w:bottom=\"{}\" w:left=\"{}\" w:header=\"{}\" w:footer=\"{}\" w:gutter=\"{gutter}\"/>{pgb}{lnnum}{c}{valign}{title}</w:sectPr>",
        pw,
        ph,
        twips(init.top),
        twips(init.right),
        twips(init.bottom),
        twips(init.left),
        twips(init.top),
        twips(init.bottom)
    )
}

/// A continuous section break ending the section before it (text columns
/// on/off).  Word keeps it in the last paragraph of the section.
fn section_break(body: &mut String, doc: &Document, parts: &mut Parts, cols: Option<&[(i32, i32)]>) {
    let sect = sect_pr(doc, parts, cols);
    parts.sections += 1;
    end_section(body, &sect);
}

/// `sect` into the last paragraph written (the section ends with it), or
/// into a paragraph of its own.
fn end_section(body: &mut String, sect: &str) {
    if body.ends_with("</w:p>") {
        if let Some(p) = body.rfind("<w:p><w:pPr>") {
            if !body[p..].contains("<w:tbl") && !body[p..].contains("<w:sectPr>") {
                if let Some(q) = body[p..].find("</w:pPr>") {
                    body.insert_str(p + q, sect);
                    return;
                }
            }
        }
    }
    body.push_str(&format!("<w:p><w:pPr>{sect}</w:pPr></w:p>"));
}

/// Parallel text columns ([Col On] … [Col Off], columns split by [HPg]):
/// one borderless table row, columns at their positions.
fn parallel_xml(doc: &Document, els: &[El], cols: &[(i32, i32)], protect: bool, parts: &mut Parts) -> String {
    let n = cols.len();
    let mut pieces: Vec<&[El]> = els.split(|e| *e == El::Code(Code::HPg)).collect();
    pieces.resize(n.max(pieces.len()), &[]);
    let ind = cols[0].0 - doc.init.left;
    let mut x = format!(
        "<w:tbl><w:tblPr><w:tblW w:w=\"0\" w:type=\"auto\"/><w:tblInd w:w=\"{}\" w:type=\"dxa\"/><w:tblBorders><w:top w:val=\"none\" w:sz=\"0\" w:space=\"0\" w:color=\"auto\"/><w:left w:val=\"none\" w:sz=\"0\" w:space=\"0\" w:color=\"auto\"/><w:bottom w:val=\"none\" w:sz=\"0\" w:space=\"0\" w:color=\"auto\"/><w:right w:val=\"none\" w:sz=\"0\" w:space=\"0\" w:color=\"auto\"/><w:insideH w:val=\"none\" w:sz=\"0\" w:space=\"0\" w:color=\"auto\"/><w:insideV w:val=\"none\" w:sz=\"0\" w:space=\"0\" w:color=\"auto\"/></w:tblBorders><w:tblLayout w:type=\"fixed\"/><w:tblCellMar><w:left w:w=\"0\" w:type=\"dxa\"/><w:right w:w=\"0\" w:type=\"dxa\"/></w:tblCellMar></w:tblPr><w:tblGrid>",
        twips(ind)
    );
    let width = |k: usize| if k + 1 < n { cols[k + 1].0 - cols[k].0 } else { cols[k].1 - cols[k].0 };
    for k in 0..n {
        x.push_str(&format!("<w:gridCol w:w=\"{}\"/>", twips(width(k))));
    }
    x.push_str("</w:tblGrid><w:tr>");
    if protect {
        x.push_str("<w:trPr><w:cantSplit/></w:trPr>");
    }
    for k in 0..n {
        let gap = if k + 1 < n { cols[k + 1].0 - cols[k].1 } else { 0 };
        x.push_str(&format!("<w:tc><w:tcPr><w:tcW w:w=\"{}\" w:type=\"dxa\"/><w:tcMar><w:right w:w=\"{}\" w:type=\"dxa\"/></w:tcMar></w:tcPr>", twips(width(k)), twips(gap)));
        // extra [HPg] pieces stay in the last column
        let content: Vec<El> = if k + 1 == n {
            pieces[k..].join(&El::Code(Code::HRt))
        } else {
            pieces[k].to_vec()
        };
        parts.list_share = parts.nested == 0;
        let inner = body_xml(doc, &content, parts);
        x.push_str(if inner.is_empty() { "<w:p/>" } else { &inner });
        x.push_str("</w:tc>");
    }
    x.push_str("</w:tr></w:tbl>");
    x
}


/// `<w:hyperlink …>` start tag for a link target (external URL or `#bookmark`).
fn hyperlink_open(url: &str, parts: &mut Parts) -> String {
    if let Some(anchor) = url.strip_prefix('#') {
        format!("<w:hyperlink w:anchor=\"{}\" w:history=\"1\">", xml_esc(anchor))
    } else {
        let k = match parts.links.iter().position(|u| u == url) {
            Some(k) => k,
            None => {
                parts.links.push(url.to_string());
                parts.links.len() - 1
            }
        };
        format!("<w:hyperlink r:id=\"rIdL{k}\" w:history=\"1\">")
    }
}

const NOTE_REF_RPR: &str = "<w:rPr><w:vertAlign w:val=\"superscript\"/></w:rPr>";

/// Put each watermark into the headers of the pages it is on: what a
/// header holds behind the text is what Word prints as a watermark.
fn place_watermarks(parts: &mut Parts) {
    let wm = std::mem::take(&mut parts.wm);
    if wm.is_empty() {
        return;
    }
    let even = |o: Occurrence| o == Occurrence::Even;
    // odd and even pages differ: Word then shows a header or footer for
    // all pages on odd pages only, so it gets a twin for the even pages
    let split = wm.iter().any(|x| x.1 != Occurrence::Every) || parts.hf.iter().any(|x| even(x.1));
    if split {
        for base in [0u8, 2] {
            let kind = |w: u8| (w < 2) == (base < 2);
            if !parts.hf.iter().any(|x| kind(x.0) && even(x.1)) {
                let twin = parts.hf.iter().find(|x| kind(x.0) && x.1 == Occurrence::Every).map(|x| x.2.clone());
                if twin.is_some() || base == 0 {
                    parts.hf.push((base + 1, Occurrence::Even, twin.unwrap_or_default()));
                }
            }
        }
    }
    if !parts.hf.iter().any(|x| x.0 < 2 && !even(x.1)) {
        parts.hf.push((0, if split { Occurrence::Odd } else { Occurrence::Every }, String::new()));
    }
    for (_, occ, run) in wm {
        for (_, o, body) in parts.hf.iter_mut().filter(|x| x.0 < 2) {
            if occ == Occurrence::Every || even(occ) == even(*o) {
                // in the last paragraph of the header, so that it grows no taller
                match body.strip_suffix("</w:p>") {
                    Some(b) => *body = format!("{b}{run}</w:p>"),
                    None => body.push_str(&format!("<w:p>{run}</w:p>")),
                }
            }
        }
    }
}

/// A header or footer (`which` 0-3) of the document: Word has one of a
/// kind for every page, or for the odd or even ones.
fn push_head(doc: &Document, parts: &mut Parts, which: u8, occ: Occurrence, els: &[El]) {
    if occ != Occurrence::Discontinue && !parts.hf.iter().any(|(w, o, _)| *w == which || (*w < 2) == (which < 2) && *o == occ) {
        parts.nested += 1;
        let x = body_xml(doc, els, parts);
        parts.nested -= 1;
        parts.hf.push((which, occ, x));
    }
}

/// The headers and footers in `parts.hf` as Word needs them (their
/// relationships count from `from`): the references to them, and what
/// they are without the page number.
fn finish_heads(doc: &Document, parts: &mut Parts, from: usize) -> (String, Vec<(u8, Occurrence, String)>) {
    // (5.1 leaves 0.167" between a header and the text: an empty line)
    for x in parts.hf.iter_mut().filter(|x| x.0 < 2 && !x.2.is_empty()) {
        let line = crate::docxpage::empty_line(&x.2);
        x.2.push_str(&line);
    }
    place_watermarks(parts);
    // [Pg Numbering]: a PAGE field in the headers or footers
    let plain_hf = parts.hf.clone();
    crate::docxpage::place_numbers(doc, &mut parts.hf);
    // (odd and even pages differ: Word then shows a header or footer for
    // all pages on odd pages only, so it gets a twin for the even pages)
    if parts.hf.iter().any(|x| x.1 == Occurrence::Even) {
        for base in [0u8, 2] {
            let kind = |w: u8| (w < 2) == (base < 2);
            if !parts.hf.iter().any(|x| kind(x.0) && x.1 == Occurrence::Even) {
                if let Some(twin) = parts.hf.iter().find(|x| kind(x.0) && x.1 == Occurrence::Every).map(|x| x.2.clone()) {
                    parts.hf.push((base + 1, Occurrence::Even, twin));
                }
            }
        }
    }
    let mut refs = String::new();
    for (k, (which, occ, _)) in parts.hf.iter().enumerate() {
        let tag = if *which < 2 { "headerReference" } else { "footerReference" };
        let ty = if *occ == Occurrence::Even { "even" } else { "default" };
        refs.push_str(&format!("<w:{tag} w:type=\"{ty}\" r:id=\"rIdHF{}\"/>", from + k));
    }
    (refs, plain_hf)
}

pub fn document_xml(doc: &Document, parts: &mut Parts) -> String {
    // (margins set at the top of the document: the margins of the page)
    let set_up = crate::docxpage::page_setup(doc);
    let doc = set_up.as_ref().unwrap_or(doc);
    // (notes behind a [Ftn Opt] in the text: its formatting in the note)
    let noted = crate::notes::for_export(doc);
    let doc = noted.as_ref().unwrap_or(doc);
    // (a list of Word says where it starts: a definition whose numbers go
    // on where they are gets the number that comes next)
    let started = crate::styles::explicit_starts_with(doc);
    // (a style that brings a number behind text: its text is in the
    // document made, with the number as the text it shows)
    let (doc, done) = match &started {
        Some((d, done)) => (d, done.as_slice()),
        None => (doc, &[][..]),
    };
    let els = crate::styles::docx_stream_but(doc, done);
    // (attributes of table cells and columns: as run properties)
    let els = crate::tables::tblx::baked(&els).unwrap_or(els);
    parts.list_share = true;
    parts.sect_plan = {
        let (_, method, centred) = crate::fmtdocx::start_numbering(doc);
        crate::docxpage::plan(&els, method, centred)
    };
    (parts.sect_no, parts.sect_used, parts.sect_main) = (0, false, els.as_ptr() as usize);
    let body = body_xml(doc, &els, parts);
    let final_cols = parts.final_cols.clone();
    let body = body + &sect_pr(doc, parts, final_cols.as_deref());
    let plan = std::mem::take(&mut parts.sect_plan);
    let marks = |body: String, refs: &dyn Fn(usize) -> String| (0..plan.len()).fold(body, |b, no| b.replace(&sect_mark(no), &refs(no)));
    let body = if crate::docxpage::same_heads(&plan) {
        let (refs, plain) = finish_heads(doc, parts, 0);
        // (the header and footer of first pages with a [Suppress])
        crate::docxpage::resolve_first(doc, &marks(body, &|_| refs.clone()), &plain, &mut parts.hf)
    } else {
        // sections with headers and footers of their own: each set of
        // them gets its parts, and a first page those of its top
        parts.hf.clear();
        let wm = std::mem::take(&mut parts.wm);
        let mut sets: Vec<(&[usize], String, Vec<(u8, Occurrence, String)>)> = vec![];
        let mut all = vec![];
        let named = |f: &dyn Fn(u8, Occurrence) -> bool| plan.iter().flat_map(|s| s.top.iter().chain(&s.heads)).any(|k| matches!(&els[*k], El::Code(Code::HeadFoot { which, occ, .. }) if f(*which, *occ)));
        let split = named(&|_, o| o == Occurrence::Even);
        for set in plan.iter().flat_map(|s| [&s.heads[..], &s.top[..]]) {
            if sets.iter().any(|x| x.0 == set) {
                continue;
            }
            for k in set {
                if let El::Code(Code::HeadFoot { which, occ, els: hels }) = &els[*k] {
                    push_head(doc, parts, *which, *occ, hels);
                }
            }
            // (what another set has and this one has not is an empty one
            // here: Word goes on with the one of the section before)
            for base in [0u8, 2].into_iter().filter(|b| named(&|w, _| (w < 2) == (*b < 2))) {
                let kind = |x: &&(u8, Occurrence, String)| (x.0 < 2) == (base < 2);
                if !parts.hf.iter().filter(kind).any(|x| x.1 != Occurrence::Even) {
                    parts.hf.push((base, if split { Occurrence::Odd } else { Occurrence::Every }, String::new()));
                }
                if split && !parts.hf.iter().filter(kind).any(|x| x.1 == Occurrence::Even) {
                    let twin = parts.hf.iter().filter(kind).find(|x| x.1 == Occurrence::Every).map(|x| x.2.clone()).unwrap_or_default();
                    parts.hf.push((base + 1, Occurrence::Even, twin));
                }
            }
            parts.wm = wm.clone();
            let (refs, plain) = finish_heads(doc, parts, all.len());
            all.append(&mut parts.hf);
            sets.push((set, refs, plain));
        }
        let of = |set: &[usize]| sets.iter().find(|x| x.0 == set).unwrap();
        let mut body = body;
        for (no, s) in plan.iter().enumerate().filter(|(_, s)| s.suppress != 0 || s.top != s.heads) {
            // (the marks of a first page stand behind those of its section)
            let mark = sect_mark(no) + &crate::docxpage::first_mark(s.suppress);
            if body.contains(&mark) {
                let (head, foot) = crate::docxpage::first_page(doc, &of(&s.top).2, s.suppress);
                let first = crate::docxpage::first_refs(all.len());
                all.push((0, Occurrence::Every, head));
                all.push((2, Occurrence::Every, foot));
                body = body.replace(&mark, &(sect_mark(no) + &first));
            }
        }
        parts.hf = all;
        marks(body, &|no| of(&plan[no].heads).1.clone())
    };
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:document xmlns:w=\"{W_NS}\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" {}{}><w:body>{body}</w:body></w:document>",
        crate::gfxdocx::NS,
        w14_names(&body)
    )
}

/// Paragraphs for a list of elements (the main text or nested text).
fn body_xml(doc: &Document, els_in: &[El], parts: &mut Parts) -> String {
    let init = &doc.init;
    let mut body = String::new();
    let mut st_font = init.font.clone();
    let mut rev: Option<(bool, String, String)> = None;
    let mut link: Option<String> = None;
    let mut attrs = AttrSet::default();
    // print colour ([Color]); nested text starts black
    let mut color = 0u32;
    // spelling and grammar not checked ([Speller/Grammatik:Off]); nested text is checked
    let mut noproof = false;
    if parts.nested == 0 {
        for e in &doc.initial_codes {
            if let El::Code(Code::Fmt(crate::fmt::Fmt::Color(r, g, b))) = e {
                color = crate::pcolor::rgb(*r, *g, *b);
            }
        }
    }
    let mut pf = ParaFmt { just: init.justify, left: init.left, right: init.right, spacing: init.line_spacing, tabs: init.tabs.clone(), par: (0, 0, 0, 100), height: None };
    for e in &doc.initial_codes {
        if let El::Code(c) = e {
            if let Code::Fmt(f) = c {
                attrs.follow(f);
            }
            apply_para(&mut pf, &mut st_font, c);
        }
    }
    let base_font = st_font.clone();
    let els = els_in;
    // what the counters show here (counters.rs)
    let counted = if crate::counters::any(els) { crate::counters::shown(doc, els) } else { Default::default() };
    // styles / paragraph numbering state
    let mut para_style: Option<String> = None;
    let mut cstyle: Option<String> = None;
    let share = std::mem::take(&mut parts.list_share);
    let mut cur_num: Option<usize> = if share { parts.list_cur } else { None };
    let style_kind = |n: &str| crate::styles::find_style(doc, n).map(|s| s.kind);
    let mut fps = crate::fmtdocx::ParaState::new(doc);
    let any_hyph = crate::fmtdocx::any_hyph(doc);
    let mut i = 0;
    let n = els.len();
    // text columns (only in the main text)
    let top = parts.nested == 0;
    let mut coldef: Option<(ColKind, Vec<(i32, i32)>)> = None;
    let mut news_cols: Option<Vec<(i32, i32)>> = None;
    let mut news_balanced = false;
    // how far the margins are moved in the paragraph before
    let mut par_was = (0, 0);
    // where the page break that is a section break ended
    let mut sect_at = None;
    // Paragraph-at-a-time
    loop {
        // [Col Def] / [Col On] / [Col Off]: newspaper columns become a
        // section with <w:cols>, parallel columns a borderless table
        if i < n {
            let mut handled = true;
            match &els[i] {
                El::Code(Code::ColDef { kind, cols }) => coldef = Some((*kind, cols.clone())),
                El::Code(Code::ColOn) if top => match coldef.clone() {
                    Some((kind, cols)) if kind.newspaper() && cols.len() > 1 => {
                        if !body.is_empty() && sect_at != Some(body.len()) {
                            section_break(&mut body, doc, parts, news_cols.as_deref());
                        }
                        news_cols = Some(cols);
                        news_balanced = kind == ColKind::Balanced;
                        // (a line between the columns: w:sep)
                        parts.col_sep = crate::borders::word_sep(crate::borders::col_border_at(doc, els, i + 1));
                    }
                    Some((kind, cols)) if !kind.newspaper() && !cols.is_empty() => {
                        if let Some(c) = news_cols.take() {
                            section_break(&mut body, doc, parts, Some(&c));
                        }
                        let end = els[i + 1..].iter().position(|e| matches!(e, El::Code(Code::ColOff))).map(|k| i + 1 + k).unwrap_or(n);
                        body.push_str(&parallel_xml(doc, &els[i + 1..end], &cols, kind == ColKind::ParallelProtect, parts));
                        if share {
                            cur_num = parts.list_cur;
                        }
                        i = end;
                    }
                    _ => {}
                },
                El::Code(Code::ColOff) if top => {
                    if let Some(c) = news_cols.take() {
                        section_break(&mut body, doc, parts, Some(&c));
                    }
                }
                El::Code(Code::ColOn | Code::ColOff) => {}
                // (a column border in front of its columns: w:sep, no paragraph)
                El::Code(Code::Fmt(crate::fmt::Fmt::ColBorder(_))) if top && matches!(els.get(i + 1), Some(El::Code(Code::ColDef { .. } | Code::ColOn))) => {}
                _ => handled = false,
            }
            if handled {
                i += 1;
                if i >= n {
                    // Word wants a paragraph after a table / section break
                    if top {
                        body.push_str("<w:p/>");
                    }
                    break;
                }
                continue;
            }
        }
        // a table: [Tbl Def] … [Tbl Off] becomes a <w:tbl>
        if i < n {
            if let El::Code(Code::TblDef { .. }) = els[i] {
                if let Some(t) = crate::tables::parse(els, i) {
                    // (what is in force where it starts holds in its cells)
                    let mut now = InForce { just: pf.just, spacing: pf.spacing, height: pf.height, after: pf.par.3, font: st_font.clone(), attrs };
                    body.push_str(&table_xml(doc, els, &t, parts, (pf.left, pf.right), &mut now));
                    // (… and what they change, behind it)
                    (pf.just, pf.spacing, pf.height, pf.par.3) = (now.just, now.spacing, now.height, now.after);
                    (st_font, attrs) = (now.font, now.attrs);
                    if share {
                        // (a definition in a cell holds behind the table)
                        cur_num = parts.list_cur;
                    }
                    i = t.off + 1;
                    if i < n && matches!(els[i], El::Code(Code::HRt)) {
                        i += 1;
                    }
                    if i >= n {
                        break;
                    }
                    continue;
                }
            }
        }
        // collect paragraph elements [i, j) ending at HRt/HPg (exclusive)
        let mut j = i;
        while j < n && !matches!(els[j], El::Code(Code::HRt | Code::HPg | Code::TblDef { .. } | Code::ColDef { .. } | Code::ColOn | Code::ColOff)) {
            j += 1;
        }
        let ends_at_table = j < n && matches!(els[j], El::Code(Code::TblDef { .. } | Code::ColDef { .. } | Code::ColOn | Code::ColOff));
        // leading codes: paragraph style, numbering
        let mut lead = i;
        let mut lead_tabs = 0u8;
        let mut num_at: Option<u8> = None;
        while lead < j {
            let El::Code(c) = &els[lead] else { break };
            match c {
                Code::StyleOn(s) if style_kind(s).is_some_and(|k| k != StyleKind::Open && k != StyleKind::Character) => para_style = Some(s.clone()),
                Code::StyleOff(s) if para_style.as_ref() == Some(s) => para_style = None,
                // (a character style at the start of a paragraph belongs to its runs)
                // (… unless it brings the paragraph number: its codes follow it)
                Code::StyleOn(s) if style_kind(s) == Some(StyleKind::Character) && !els[lead + 1..j].iter().take_while(|e| !matches!(e, El::Ch(_))).any(|e| matches!(e, El::Code(Code::ParNum(_)))) => break,
                Code::ParNumDef(d) => {
                    parts.nums.push(d.clone());
                    cur_num = Some(parts.nums.len() - 1);
                    if share {
                        parts.list_cur = cur_num;
                    }
                }
                Code::Tab | Code::Indent | Code::DblIndent if num_at.is_none() => lead_tabs += 1,
                Code::ParNum(l) if num_at.is_none() => num_at = Some(l.unwrap_or(lead_tabs + 1).clamp(1, 8)),
                Code::HardSpace | Code::HardHyphen => break,
                _ => {}
            }
            lead += 1;
        }
        let numbered = num_at.is_some();
        // first pass: format codes inside the paragraph that affect it
        let mut para_just: Option<Justify> = None;
        let mut align_at: Option<usize> = None;
        {
            // Center/FlushRight at paragraph start → alignment
            let mut k = i;
            while k < j && els[k].code().is_some() && !matches!(els[k], El::Code(Code::Center | Code::CenterDot | Code::FlushRight)) {
                if let El::Code(c) = &els[k] {
                    apply_para(&mut pf, &mut st_font, c);
                    if let Some((a, on)) = c.attr() {
                        attrs.set(a, on);
                    }
                }
                k += 1;
            }
            if k < j {
                match els[k] {
                    El::Code(Code::Center | Code::CenterDot) => para_just = Some(Justify::Center),
                    El::Code(Code::FlushRight) => para_just = Some(Justify::Right),
                    _ => {}
                }
                align_at = Some(k);
            }
        }
        let jc = match para_just.unwrap_or(pf.just) {
            Justify::Left => "left",
            Justify::Center => "center",
            Justify::Right => "right",
            Justify::Full => "both",
            Justify::FullAll => "distribute",
        };
        let mut ppr = String::new();
        if let Some(s) = &para_style {
            ppr.push_str(&format!("<w:pStyle w:val=\"{}\"/>", crate::docx_styles::style_id(s)));
        }
        let mut num_pr = String::new();
        if let Some(l) = num_at {
            let id = match cur_num {
                Some(k) => k,
                None => {
                    // (the definition the document starts with: its Initial Codes)
                    let init = doc.initial_codes.iter().rev().find_map(|e| if let El::Code(Code::ParNumDef(d)) = e { Some(d.clone()) } else { None });
                    parts.nums.push(init.unwrap_or_else(crate::styles::default_def));
                    parts.nums.len() - 1
                }
            };
            cur_num = Some(id);
            if share {
                parts.list_cur = cur_num;
            }
            num_pr = format!("<w:numPr><w:ilvl w:val=\"{}\"/><w:numId w:val=\"{}\"/></w:numPr>", l - 1, id + 1);
        }
        fps.scan(&els[i..j]);
        let (mut ppr_pre, ppr_mid) = fps.ppr(any_hyph);
        // (the order of the schema: behind w:widowControl, before w:pBdr)
        let at = ppr_pre.find("<w:widowControl").and_then(|k| Some(k + ppr_pre[k..].find("/>")? + 2)).unwrap_or(0);
        ppr_pre.insert_str(at, &num_pr);
        ppr.push_str(&ppr_pre);
        // [Dec Tab] at the start of a cell: Word sets the text of a cell at
        // its decimal tab stop by itself, without a tab in front of it
        let dec_tab = parts.in_cell && els[i..j].iter().take_while(|e| is_formatting(e)).any(|e| matches!(e, El::Code(Code::Fmt(crate::fmt::Fmt::DecTab))));
        if !pf.tabs.stops.is_empty() {
            let base = if pf.tabs.relative { 0 } else { -pf.left };
            let mut tabs = String::new();
            let mut plain_half_inch = true;
            let mut n = 0;
            for t in &pf.tabs.stops {
                let pos = t.pos + base;
                if pos <= 0 {
                    continue;
                }
                n += 1;
                let dec = dec_tab && n == 1;
                if dec || t.kind != TabKind::Left || t.dot_leader || twips(pos) != 720 * n {
                    plain_half_inch = false;
                }
                let val = match t.kind {
                    _ if dec => "decimal",
                    TabKind::Left => "left",
                    TabKind::Center => "center",
                    TabKind::Right => "right",
                    TabKind::Decimal => "decimal",
                };
                let leader = if t.dot_leader { " w:leader=\"dot\"" } else { "" };
                tabs.push_str(&format!("<w:tab w:val=\"{val}\" w:pos=\"{}\"{leader}/>", twips(pos)));
            }
            // tabs every 0.5" are Word's default (settings: defaultTabStop
            // 720), so they need not be repeated in every paragraph
            if !plain_half_inch {
                ppr.push_str("<w:tabs>");
                ppr.push_str(&tabs);
                ppr.push_str("</w:tabs>");
            }
        }
        // ([Ln Height]: lines exactly so high)
        let (line, rule) = match pf.height {
            // (Word takes no more than 22 inches)
            Some(h) => ((twips(h) as i64 * pf.spacing as i64 / 100).clamp(1, 31680) as u32, "exact"),
            None => (240 * pf.spacing / 100, "auto"),
        };
        ppr.push_str(&ppr_mid);
        // [Para Spacing]: the room after the paragraph, of its line height
        let own = match pf.height {
            Some(_) => crate::layout::para_line(&st_font, 100, Some(wpu_of_twips(line as i32))),
            None => crate::layout::para_line(&st_font, pf.spacing, None),
        };
        let after = crate::layout::room_of_spacing(own, pf.par.3).min(31680);
        ppr.push_str(&format!("<w:spacing w:before=\"0\" w:after=\"{after}\" w:line=\"{line}\" w:lineRule=\"{rule}\"/>"));
        // Indent: margins differing from the section margins, plus a
        // leading [->Indent] / [->Indent<-]
        let mut ind_left = pf.left - init.left;
        let mut ind_right = pf.right - init.right;
        let mut hanging = 0;
        let mut steps = 0;
        let mut both = false;
        {
            let mut k = i;
            while k < j && is_formatting(&els[k]) {
                k += 1;
            }
            let mut indents = 0;
            let mut dbl = false;
            while k < j {
                match els[k] {
                    El::Code(Code::Indent) => indents += 1,
                    El::Code(Code::DblIndent) => {
                        indents += 1;
                        dbl = true
                    }
                    El::Code(Code::MarRel) if indents > 0 => {
                        hanging += 600;
                    }
                    // (alone: the first line half an inch further left)
                    El::Code(Code::MarRel) if !matches!(els.get(k + 1), Some(El::Code(Code::Indent | Code::DblIndent))) => {
                        hanging = 600;
                        break;
                    }
                    _ => break,
                }
                k += 1;
            }
            if indents > 0 {
                let to = indent_stop(&pf.tabs, pf.left, indents);
                ind_left += to;
                if dbl {
                    ind_right += to;
                }
                (steps, both) = (indents as i32, dbl);
            }
        }
        if numbered {
            // the list level supplies the indent
            ind_left = pf.left - init.left;
            ind_right = pf.right - init.right;
            hanging = 0;
            (steps, both) = (0, false);
        }
        // paragraph margins and first line indent
        ind_left += pf.par.0;
        ind_right += pf.par.1;
        // (an [->Indent] takes the first line to where the others begin)
        let first = if hanging == 0 && !numbered && steps == 0 { pf.par.2 } else { 0 };
        let mut ind_name = None;
        if ind_left != 0 || ind_right != 0 || hanging != 0 || first != 0 || steps > 0 {
            let ind = (twips(ind_left), twips(ind_right), twips(if hanging > 0 { -hanging } else { first }));
            // (moved margins and an [->Indent] look the same there: where
            // the reader would take one for the other, `ind_mark` says
            // which it is when the file comes back from Word without our
            // own part)
            let moved = (pf.left - init.left + pf.par.0, pf.right - init.right + pf.par.1);
            if !numbered {
                let plain = matches!(jc, "left" | "both" | "distribute");
                let stop = |n: usize| if plain { indent_stop(&pf.tabs, pf.left, n) } else { 1_000_000 };
                let is = ParIndent { moved, first: if steps > 0 || hanging > 0 { 0 } else { first }, codes: indent_codes(steps as usize, both, (hanging / 600) as usize) };
                let read = crate::docx_styles::Ind { left: Some(ind.0), right: Some(ind.1), first: Some(ind.2) };
                if [(0, 0), moved, par_was].iter().any(|now| par_indent(read, &stop, *now) != is) {
                    ind_name = Some(ind_mark(parts.bookmarks, ind, twips(moved.0), both, steps as usize, (hanging / 600) as usize));
                }
            }
            let first = ind.2;
            let h = match first {
                0 => String::new(),
                1.. => format!(" w:firstLine=\"{first}\""),
                _ => format!(" w:hanging=\"{}\"", -first),
            };
            ppr.push_str(&format!("<w:ind w:left=\"{}\" w:right=\"{}\"{h}/>", ind.0, ind.1));
        }
        if !numbered {
            par_was = (pf.left - init.left + pf.par.0, pf.right - init.right + pf.par.1);
        }
        // right-to-left paragraph (first strong letter Arabic/Hebrew): Word
        // needs <w:bidi/> (before spacing/ind/jc); its default alignment is
        // then the right margin, so plain "left" is left out
        let rtl_par = crate::bidi::para_is_rtl(els, i);
        if rtl_par {
            let at = ["<w:spacing", "<w:ind", "<w:jc"].iter().filter_map(|t| ppr.find(t)).min().unwrap_or(ppr.len());
            ppr.insert_str(at, "<w:bidi/>");
        }
        if !(rtl_par && jc == "left") {
            ppr.push_str(&format!("<w:jc w:val=\"{jc}\"/>"));
        }
        // [Drop Cap] before the paragraph's first letter: Word keeps that
        // letter in a framed paragraph of its own in front of the text
        let drop_at = drop_cap_at(&els[i..j]).map(|(c, k)| (i + c, i + k));
        // (the dropped characters: one, or what a [Drop Cap Def] says)
        let mut drop_n = 1;
        if let Some((dc, dk)) = drop_at {
            if let El::Code(Code::Fmt(crate::fmt::Fmt::DropCap { lines, margin })) = &els[dc] {
                let opt = crate::fmt::DropOpt::before(els, dc);
                drop_n = opt.span(&els[..j], dk);
                let text: String = els[dk..dk + drop_n].iter().filter_map(|e| if let El::Ch(c) = e { Some(*c) } else { None }).collect();
                let rp = RunProps { attrs, font: st_font.clone(), rev: None, link: false, rstyle: None, color, noproof };
                body.push_str(&drop_cap_xml(&text, *lines, *margin, &opt, &rp, pf.spacing, &base_font));
            }
        }
        let para_at = body.len();
        body.push_str("<w:p><w:pPr>");
        body.push_str(&ppr);
        body.push_str("</w:pPr>");
        if let Some(name) = ind_name {
            let id = parts.bookmarks;
            parts.bookmarks += 1;
            body.push_str(&format!("<w:bookmarkStart w:id=\"{id}\" w:name=\"{name}\"/><w:bookmarkEnd w:id=\"{id}\"/>"));
        }
        let mut link_open = false;
        if let Some(u) = &link {
            if parts.nested == 0 {
                body.push_str(&hyperlink_open(u, parts));
                link_open = true;
            }
        }
        let runs_at = body.len();

        // runs
        let mut text = String::new();
        let mut cur = RunProps { attrs, font: st_font.clone(), rev: rev.clone(), link: link.is_some(), rstyle: cstyle.clone(), color, noproof };
        let mut indent_skipping = true;
        // runs of Arabic/Hebrew carry <w:rtl/>; neutral characters (spaces,
        // punctuation) stay with the run they are in
        let mut cur_rtl = false;
        let gray = parts.gray;
        let flush = |body: &mut String, text: &mut String, cur: &RunProps, rtl: bool| {
            if !text.is_empty() {
                let mut rpr = rpr_xml(cur, &base_font, gray);
                if rtl {
                    rpr = if rpr.is_empty() { "<w:rPr><w:rtl/></w:rPr>".to_string() } else { rpr.replace("</w:rPr>", "<w:rtl/></w:rPr>") };
                }
                let run = format!("<w:r>{}{}</w:r>", rpr, text);
                match &cur.rev {
                    Some((del, author, date)) => {
                        let id = REV_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let tag = if *del { "del" } else { "ins" };
                        let run = if *del { run.replace("<w:t ", "<w:delText ").replace("</w:t>", "</w:delText>") } else { run };
                        body.push_str(&format!("<w:{tag} w:id=\"{id}\" w:author=\"{}\" w:date=\"{}\">{run}</w:{tag}>", xml_esc(author), xml_esc(date)));
                    }
                    None => body.push_str(&run),
                }
                text.clear();
            }
        };
        let mut k = i;
        while k < j {
            match &els[k] {
                // (the drop cap went into its frame)
                El::Ch(_) if drop_at.is_some_and(|d| (d.1..d.1 + drop_n).contains(&k)) => indent_skipping = false,
                // ^B, the page number (in a header or footer, or in the
                // text): Word's PAGE field
                El::Ch('\u{2}') => {
                    indent_skipping = false;
                    flush(&mut body, &mut text, &cur, cur_rtl);
                    let rp = RunProps { attrs, font: st_font.clone(), rev: rev.clone(), link: link.is_some(), rstyle: cstyle.clone(), color, noproof };
                    body.push_str(&crate::docxpage::page_field(&rpr_xml(&rp, &base_font, gray)));
                }
                El::Ch(c) => {
                    indent_skipping = false;
                    let rp = RunProps { attrs, font: st_font.clone(), rev: rev.clone(), link: link.is_some(), rstyle: cstyle.clone(), color, noproof };
                    let rtl = if crate::bidi::is_rtl_char(*c) && c.is_alphabetic() {
                        true
                    } else if c.is_alphanumeric() {
                        false
                    } else {
                        // neutral: the direction on both sides if they agree,
                        // else the paragraph direction (UAX #9 N1/N2)
                        let next = els[k + 1..j].iter().find_map(|e| match e {
                            El::Ch(n) if n.is_alphabetic() => Some(crate::bidi::is_rtl_char(*n)),
                            El::Ch(n) if n.is_numeric() => Some(false),
                            _ => None,
                        });
                        match next {
                            Some(nr) if nr == cur_rtl => cur_rtl,
                            Some(_) => rtl_par,
                            None => cur_rtl,
                        }
                    };
                    if rp != cur || rtl != cur_rtl {
                        flush(&mut body, &mut text, &cur, cur_rtl);
                        cur = rp;
                        cur_rtl = rtl;
                    }
                    let s = xml_esc(&c.to_string());
                    // consecutive letters share one <w:t> element
                    if text.ends_with("</w:t>") {
                        text.truncate(text.len() - "</w:t>".len());
                        text.push_str(&s);
                        text.push_str("</w:t>");
                    } else {
                        text.push_str(&format!("<w:t xml:space=\"preserve\">{s}</w:t>"));
                    }
                }
                El::Code(c) => {
                    let rp_now = RunProps { attrs, font: st_font.clone(), rev: rev.clone(), link: link.is_some(), rstyle: cstyle.clone(), color, noproof };
                    match c {
                        Code::Tab | Code::Indent | Code::DblIndent | Code::MarRel if numbered && k < lead => {}
                        Code::StyleOn(s) if k < lead && style_kind(s) == Some(StyleKind::Character) => cstyle = Some(s.clone()),
                        Code::StyleOn(_) | Code::StyleOff(_) | Code::ParNumDef(_) | Code::ParNum(_) if k < lead => {}
                        Code::StyleOn(s) => {
                            if style_kind(s).is_some_and(|k| k != StyleKind::Open && k != StyleKind::Paragraph) {
                                cstyle = Some(s.clone());
                            }
                        }
                        Code::StyleOff(s) => {
                            if cstyle.as_ref() == Some(s) {
                                cstyle = None;
                            } else if para_style.as_ref() == Some(s) {
                                para_style = None;
                            }
                        }
                        Code::ParNumDef(d) => {
                            parts.nums.push(d.clone());
                            cur_num = Some(parts.nums.len() - 1);
                            if share {
                                parts.list_cur = cur_num;
                            }
                        }
                        Code::Fmt(crate::fmt::Fmt::DecTab) if dec_tab && !els[i..k].iter().any(|e| !is_formatting(e) || matches!(e, El::Code(Code::Fmt(crate::fmt::Fmt::DecTab)))) => {}
                        Code::Tab | Code::Fmt(crate::fmt::Fmt::HardTab(_) | crate::fmt::Fmt::DecTab) => {
                            if rp_now != cur {
                                flush(&mut body, &mut text, &cur, cur_rtl);
                                cur = rp_now;
                            }
                            text.push_str("<w:tab/>");
                            indent_skipping = false;
                        }
                        Code::Indent | Code::DblIndent | Code::MarRel if indent_skipping => {}
                        Code::Indent | Code::DblIndent => text.push_str("<w:tab/>"),
                        Code::HardSpace => text.push_str("<w:t xml:space=\"preserve\">\u{a0}</w:t>"),
                        Code::HardHyphen => text.push_str("<w:noBreakHyphen/>"),
                        Code::SoftHyphen => text.push_str("<w:softHyphen/>"),
                        Code::FlushRight | Code::FlushRightDot if align_at != Some(k) => {
                            // flush right inside a line (e.g. generated ToC page numbers)
                            if rp_now != cur {
                                flush(&mut body, &mut text, &cur, cur_rtl);
                                cur = rp_now;
                            }
                            let leader = if matches!(c, Code::FlushRightDot) { "dot" } else { "none" };
                            text.push_str(&format!("<w:ptab w:relativeTo=\"margin\" w:alignment=\"right\" w:leader=\"{leader}\"/>"));
                            indent_skipping = false;
                        }
                        Code::Center | Code::CenterDot | Code::FlushRight | Code::FlushRightDot => {}
                        Code::Comment(t) => {
                            flush(&mut body, &mut text, &cur, cur_rtl);
                            let id = parts.comments.len();
                            // (what is on at the end of a paragraph goes on in the next)
                            let mut open = String::new();
                            let paras: String = t
                                .split('\n')
                                .map(|p| {
                                    let mut x = String::new();
                                    for (a, l) in crate::comments::runs(&format!("{open}{p}")) {
                                        let rp = RunProps { attrs: a, font: base_font.clone(), rev: None, link: false, rstyle: None, color: 0, noproof: false };
                                        let rpr = if a == AttrSet::default() { String::new() } else { rpr_xml(&rp, &base_font, false) };
                                        x.push_str(&format!("<w:r>{rpr}<w:t xml:space=\"preserve\">{}</w:t></w:r>", xml_esc(&l)));
                                    }
                                    open.extend(p.chars().filter(|c| crate::comments::attr_mark(*c).is_some()));
                                    format!("<w:p>{x}</w:p>")
                                })
                                .collect();
                            parts.comments.push(paras);
                            body.push_str(&format!(
                                "<w:commentRangeStart w:id=\"{id}\"/><w:commentRangeEnd w:id=\"{id}\"/><w:r><w:commentReference w:id=\"{id}\"/></w:r>"
                            ));
                        }
                        Code::Mark(Mark::Target { name }) => {
                            flush(&mut body, &mut text, &cur, cur_rtl);
                            let id = parts.bookmarks;
                            parts.bookmarks += 1;
                            body.push_str(&format!("<w:bookmarkStart w:id=\"{id}\" w:name=\"{}\"/><w:bookmarkEnd w:id=\"{id}\"/>", xml_esc(&bookmark_name(name))));
                        }
                        Code::Mark(Mark::Ref { text: v, .. }) => {
                            // cross-references go out as plain text (the generated value)
                            indent_skipping = false;
                            if rp_now != cur {
                                flush(&mut body, &mut text, &cur, cur_rtl);
                                cur = rp_now;
                            }
                            text.push_str(&format!("<w:t xml:space=\"preserve\">{}</w:t>", xml_esc(v)));
                        }
                        // Merge codes have no Word equivalent: they are written as
                        // plain-text placeholders "{FIELD}name~" (their parameters
                        // are ordinary text already).  Ctrl-F9, 3 turns such text
                        // back into codes.  Math operators / formulas / link codes
                        // are not printed; computed values are ordinary text.
                        Code::Merge(name) => {
                            if rp_now != cur {
                                flush(&mut body, &mut text, &cur, cur_rtl);
                                cur = rp_now;
                            }
                            indent_skipping = false;
                            text.push_str(&format!("<w:t xml:space=\"preserve\">{}</w:t>", xml_esc(&format!("{{{name}}}"))));
                        }
                        // [Filename]: Word's FILENAME field, the name as its result
                        Code::Fmt(crate::fmt::Fmt::FileName { path }) => {
                            flush(&mut body, &mut text, &cur, cur_rtl);
                            indent_skipping = false;
                            let s = xml_esc(&crate::counters::file_text(doc, *path));
                            let r = |x: &str| format!("<w:r>{x}</w:r>");
                            body.push_str(&r("<w:fldChar w:fldCharType=\"begin\"/>"));
                            body.push_str(&r(&format!("<w:instrText xml:space=\"preserve\"> FILENAME {}</w:instrText>", if *path { "\\p " } else { "" })));
                            body.push_str(&r("<w:fldChar w:fldCharType=\"separate\"/>"));
                            body.push_str(&r(&format!("<w:t xml:space=\"preserve\">{s}</w:t>")));
                            body.push_str(&r("<w:fldChar w:fldCharType=\"end\"/>"));
                        }
                        // a counter shows its number as text (Word's SEQ starts at 0
                        // and cannot count down); the other counter codes are only
                        // in the private stream
                        Code::Fmt(crate::fmt::Fmt::Counter { .. }) => {
                            if let Some(v) = crate::counters::code_text(doc, &counted, k, c) {
                                indent_skipping = false;
                                if rp_now != cur {
                                    flush(&mut body, &mut text, &cur, cur_rtl);
                                    cur = rp_now;
                                }
                                text.push_str(&format!("<w:t xml:space=\"preserve\">{}</w:t>", xml_esc(&v)));
                            }
                        }
                        // [Ovrstk]: a letter with marks as the character Unicode has
                        // for it, any other as Word's EQ \o field (its pieces of
                        // field code in the attributes of the characters)
                        Code::Fmt(crate::fmt::Fmt::Ovrstk(s)) => {
                            indent_skipping = false;
                            match crate::ovrstk::composed(s) {
                                Some(t) => {
                                    if rp_now != cur {
                                        flush(&mut body, &mut text, &cur, cur_rtl);
                                        cur = rp_now;
                                    }
                                    text.push_str(&format!("<w:t xml:space=\"preserve\">{}</w:t>", xml_esc(&t)));
                                }
                                None => {
                                    flush(&mut body, &mut text, &cur, cur_rtl);
                                    let r = |a: AttrSet, x: &str| format!("<w:r>{}{x}</w:r>", rpr_xml(&RunProps { attrs: a, ..rp_now.clone() }, &base_font, gray));
                                    body.push_str(&r(attrs, "<w:fldChar w:fldCharType=\"begin\"/>"));
                                    for (t, a) in crate::ovrstk::eq_field(s, attrs) {
                                        body.push_str(&r(a, &format!("<w:instrText xml:space=\"preserve\">{}</w:instrText>", xml_esc(&t))));
                                    }
                                    body.push_str(&r(attrs, "<w:fldChar w:fldCharType=\"end\"/>"));
                                }
                            }
                        }
                        // [Insert Pg Num], [Pg Num Disp]: the format with a PAGE field
                        Code::Fmt(crate::fmt::Fmt::InsertPgNum(style)) => {
                            indent_skipping = false;
                            flush(&mut body, &mut text, &cur, cur_rtl);
                            body.push_str(&crate::docxpage::styled_number(if style.is_empty() { "\u{2}" } else { style }, &rpr_xml(&rp_now, &base_font, gray)));
                        }
                        Code::Fmt(crate::fmt::Fmt::PgNum { which: 0, op: crate::fmt::NumOp::Disp }) => {
                            indent_skipping = false;
                            flush(&mut body, &mut text, &cur, cur_rtl);
                            body.push_str(&crate::docxpage::page_field(&rpr_xml(&rp_now, &base_font, gray)));
                        }
                        // [Date:…]: Word's DATE field, the date of today as its result
                        Code::DateCode(f) => {
                            indent_skipping = false;
                            flush(&mut body, &mut text, &cur, cur_rtl);
                            let rpr = rpr_xml(&rp_now, &base_font, gray);
                            let r = |x: &str| format!("<w:r>{rpr}{x}</w:r>");
                            body.push_str(&r("<w:fldChar w:fldCharType=\"begin\"/>"));
                            body.push_str(&r(&format!("<w:instrText xml:space=\"preserve\"> {} </w:instrText>", xml_esc(&crate::datefmt51::word_instr(f)))));
                            body.push_str(&r("<w:fldChar w:fldCharType=\"separate\"/>"));
                            body.push_str(&r(&format!("<w:t xml:space=\"preserve\">{}</w:t>", xml_esc(&crate::menus::format_date(f, crate::datefmt51::german(doc))))));
                            body.push_str(&r("<w:fldChar w:fldCharType=\"end\"/>"));
                        }
                        // [Bar Code]: Word's POSTNET field, the digits as its result
                        Code::Fmt(crate::fmt::Fmt::BarCode(d)) => {
                            flush(&mut body, &mut text, &cur, cur_rtl);
                            indent_skipping = false;
                            let s = crate::barcode::shown(d);
                            let r = |x: &str| format!("<w:r>{x}</w:r>");
                            body.push_str(&r("<w:fldChar w:fldCharType=\"begin\"/>"));
                            body.push_str(&r(&format!("<w:instrText xml:space=\"preserve\"> BARCODE \"{s}\" \\u </w:instrText>")));
                            body.push_str(&r("<w:fldChar w:fldCharType=\"separate\"/>"));
                            body.push_str(&r(&format!("<w:t>{s}</w:t>")));
                            body.push_str(&r("<w:fldChar w:fldCharType=\"end\"/>"));
                        }
                        Code::Link(u) => {
                            flush(&mut body, &mut text, &cur, cur_rtl);
                            if link_open {
                                body.push_str("</w:hyperlink>");
                                link_open = false;
                            }
                            if parts.nested == 0 {
                                body.push_str(&hyperlink_open(u, parts));
                                link_open = true;
                            }
                            link = Some(u.clone());
                        }
                        Code::LinkEnd => {
                            flush(&mut body, &mut text, &cur, cur_rtl);
                            if link_open {
                                body.push_str("</w:hyperlink>");
                                link_open = false;
                            }
                            link = None;
                        }
                        Code::Unknown { name, .. } if name == crate::notes::NUM_NAME && !parts.note_ref.is_empty() => {
                            flush(&mut body, &mut text, &cur, cur_rtl);
                            body.push_str(&format!("<w:r>{NOTE_REF_RPR}<w:{}/></w:r>", parts.note_ref));
                        }
                        Code::Bookmark(name) => {
                            flush(&mut body, &mut text, &cur, cur_rtl);
                            let id = parts.bookmarks;
                            parts.bookmarks += 1;
                            body.push_str(&format!("<w:bookmarkStart w:id=\"{id}\" w:name=\"{}\"/><w:bookmarkEnd w:id=\"{id}\"/>", xml_esc(name)));
                        }
                        Code::Note { kind, els: nels } => {
                            flush(&mut body, &mut text, &cur, cur_rtl);
                            let (tag, reft) = if *kind == NoteKind::Foot { ("footnoteReference", "footnoteRef") } else { ("endnoteReference", "endnoteRef") };
                            parts.nested += 1;
                            let outer_ref = std::mem::replace(&mut parts.note_ref, reft);
                            let mut inner = body_xml(doc, nels, parts);
                            parts.note_ref = outer_ref;
                            parts.nested -= 1;
                            if inner.is_empty() {
                                inner = "<w:p></w:p>".into();
                            }
                            let marker = format!("<w:r>{NOTE_REF_RPR}<w:{reft}/></w:r><w:r><w:t xml:space=\"preserve\"> </w:t></w:r>");
                            // (a note that holds its own number has its mark where the number stands)
                            let inner = match inner.find("</w:pPr>") {
                                Some(p) if !crate::notes::own_number(nels) => format!("{}{marker}{}", &inner[..p + 8], &inner[p + 8..]),
                                _ => inner,
                            };
                            let list = if *kind == NoteKind::Foot { &mut parts.foot } else { &mut parts.end };
                            list.push(inner);
                            let id = list.len();
                            body.push_str(&format!("<w:r>{NOTE_REF_RPR}<w:{tag} w:id=\"{id}\"/></w:r>"));
                        }
                        Code::HeadFoot { which, occ, els: hels } if *which >= HF_WATERMARK => {
                            if *occ != Occurrence::Discontinue && !parts.wm.iter().any(|(w, ..)| w == which) {
                                parts.nested += 1;
                                let was = std::mem::replace(&mut parts.gray, true);
                                let x = body_xml(doc, hels, parts);
                                parts.gray = was;
                                parts.nested -= 1;
                                parts.wm.push((*which, *occ, crate::gfxdocx::watermark_xml(doc, *which, &x)));
                            }
                        }
                        Code::HeadFoot { which, occ, els: hels } => push_head(doc, parts, *which, *occ, hels),
                        Code::GBox(b) => {
                            flush(&mut body, &mut text, &cur, cur_rtl);
                            let o = crate::gfx::opts_before(els, k, b.kind);
                            let inner = if b.contents == crate::gfx::Contents::Text { body_xml(doc, &b.text, parts) } else { String::new() };
                            let num = crate::gfx::number_before(els, k);
                            let cap = if b.caption.is_empty() { String::new() } else { body_xml(doc, &crate::gfx::expand_caption(&b.caption, &o, &num), parts) };
                            body.push_str(&crate::gfxdocx::box_xml(doc, b, &o, &inner, &cap, &mut parts.media));
                        }
                        Code::GLine(l) => {
                            flush(&mut body, &mut text, &cur, cur_rtl);
                            body.push_str(&crate::gfxdocx::line_xml(doc, l));
                        }
                        Code::RevOn { del, author, date } => rev = Some((*del, author.clone(), date.clone())),
                        Code::RevOff { .. } => rev = None,
                        Code::AttrOn(a) => attrs.set(*a, true),
                        Code::AttrOff(a) => attrs.set(*a, false),
                        Code::Fmt(crate::fmt::Fmt::Color(r, g, b)) => color = crate::pcolor::rgb(*r, *g, *b),
                        Code::Fmt(f @ crate::fmt::Fmt::NumForm { .. }) => attrs.follow(f),
                        Code::Unknown { name, .. } if crate::wtools::proof_code(name).is_some() => noproof = crate::wtools::proof_code(name) == Some(true),
                        other => apply_para(&mut pf, &mut st_font, other),
                    }
                }
            }
            k += 1;
        }
        flush(&mut body, &mut text, &cur, cur_rtl);
        // codes alone in front of a table (`[HRt][SMALL][Tbl Def]`) are no
        // line of their own in 5.1: no empty paragraph for them (but
        // between two tables one stays: Word would join them)
        if ends_at_table && body.len() == runs_at && !link_open && matches!(els[j], El::Code(Code::TblDef { .. })) && !body[..para_at].ends_with("</w:tbl>") && !body[..para_at].is_empty() {
            body.truncate(para_at);
            i = j;
            continue;
        }
        // (nor are those behind a page break in front of columns: they are
        // of the section the columns stand in)
        if ends_at_table && body.len() == runs_at && !link_open && sect_at == Some(para_at) && matches!(els[j], El::Code(Code::ColDef { .. } | Code::ColOn)) {
            body.truncate(para_at);
            i = j;
            continue;
        }
        if link_open {
            body.push_str("</w:hyperlink>");
        }
        // Hard page: page break at end of paragraph
        if j < n && matches!(els[j], El::Code(Code::HPg)) {
            // in newspaper columns [HPg] is a column break
            let ty = if news_cols.is_some() { "column" } else { "page" };
            // (a page whose [Suppress] or [Center Pg] makes it a section
            // of its own follows: the section break is the page break)
            match parts.sect_plan.iter().position(|s| s.start == j + 1).filter(|_| top && news_cols.is_none() && els.as_ptr() as usize == parts.sect_main) {
                Some(next) => {
                    body.push_str("</w:p>");
                    let sect = sect_pr(doc, parts, None);
                    parts.sections += 1;
                    (parts.sect_no, parts.sect_used) = (next, false);
                    end_section(&mut body, &sect);
                    sect_at = Some(body.len());
                    body.truncate(body.len() - "</w:p>".len());
                }
                None => body.push_str(&format!("<w:r><w:br w:type=\"{ty}\"/></w:r>")),
            }
        }
        body.push_str("</w:p>");
        if j >= n {
            break;
        }
        i = if ends_at_table { j } else { j + 1 };
        if i >= n {
            // trailing HRt: Word shows the empty last paragraph
            body.push_str("<w:p/>");
            break;
        }
    }
    if top {
        // Word makes columns equally long in front of a continuous
        // section break only: balanced columns that run to the end of the
        // text get one
        if news_balanced && news_cols.is_some() {
            section_break(&mut body, doc, parts, news_cols.as_deref());
            news_cols = None;
            body.push_str("<w:p/>");
        }
        parts.final_cols = news_cols;
    }
    body
}

/// After reading a table: turn the "continues the cell above" marks
/// (0×0 [Join]) into the row count of the joined cell they belong to.
fn fix_vmerge(els: &mut Vec<El>, def: usize) {
    let Some(t) = crate::tables::parse(els, def) else { return };
    let mark = |els: &[El], r: usize, c: usize| -> Option<(usize, u8, u8)> {
        let i = *t.rows.get(r)?.get(c)? + 1;
        match els.get(i) {
            Some(El::Code(Code::Join { cols, rows })) => Some((i, *cols, *rows)),
            _ => None,
        }
    };
    let mut remove: Vec<usize> = vec![];
    for c in 0..t.cols.len().max(t.rows.iter().map(|r| r.len()).max().unwrap_or(0)) {
        let mut anchor: Option<usize> = None; // element index of the open join
        for r in 0..t.rows.len() {
            match mark(els, r, c) {
                Some((i, 0, 0)) => {
                    remove.push(i);
                    if let Some(a) = anchor {
                        if let El::Code(Code::Join { rows, .. }) = &mut els[a] {
                            *rows = rows.saturating_add(1);
                        }
                    }
                }
                Some((i, _, _)) => anchor = Some(i),
                None => anchor = None,
            }
        }
    }
    // marks, and joins of a single cell, go
    for r in 0..t.rows.len() {
        for c in 0..t.rows[r].len() {
            if let Some((i, cols, rows)) = mark(els, r, c) {
                if (cols, rows) != (0, 0) && cols as usize * rows as usize <= 1 {
                    remove.push(i);
                }
            }
        }
    }
    remove.sort_unstable();
    remove.dedup();
    for i in remove.into_iter().rev() {
        els.remove(i);
    }
}

/// One side of `w:tblBorders` / `w:tcBorders`.
fn border_xml(side: &str, l: LineStyle) -> String {
    let (val, sz) = match l {
        LineStyle::None => return format!("<w:{side} w:val=\"nil\"/>"),
        LineStyle::Single => ("single", 4),
        LineStyle::Double => ("double", 4),
        LineStyle::Dashed => ("dashed", 4),
        LineStyle::Dotted => ("dotted", 4),
        LineStyle::Thick => ("single", 12),
        LineStyle::ExtraThick => ("single", 24),
    };
    format!("<w:{side} w:val=\"{val}\" w:sz=\"{sz}\" w:space=\"0\" w:color=\"000000\"/>")
}

/// A `w:val` / `w:sz` (eighths of a point) border as one of our lines.
pub(crate) fn border_style(val: &str, sz: i32) -> LineStyle {
    let v = val.to_ascii_lowercase();
    if v == "nil" || v == "none" {
        LineStyle::None
    } else if v.contains("dot") && !v.contains("dash") {
        LineStyle::Dotted
    } else if v.contains("dash") {
        LineStyle::Dashed
    } else if v.contains("double") || v.contains("triple") || v.contains("thinthick") || v.contains("thickthin") {
        LineStyle::Double
    } else if v == "thick" {
        if sz >= 18 { LineStyle::ExtraThick } else { LineStyle::Thick }
    } else {
        crate::fmt_build::solid_by_width(sz as f64 / 8.0)
    }
}

/// The table as WordprocessingML.  Lines: the table's default lines go
/// into `w:tblBorders` (double outside, single inside); a cell whose lines
/// differ gets all four in `w:tcBorders`.  Shading: `w:shd` with a gray
/// fill.  Header rows: `w:tblHeader`.  Position: `w:jc`, `w:tblInd`, or a
/// width of 100 % for Full.  Spacing: `w:tblCellMar`.
///
/// `now`: what is in force where the table starts.  A cell starts with
/// what the text before it ended with (a `[Just]` holds until the next
/// one, through the cells: so a 5.1 file gives every cell its own; so do
/// a font and an attribute), and each cell is written by itself: it gets
/// that in front.  `margins`: a table stands between the left and right
/// margin in force, which are not those of the page when a `[L/R Mar]`
/// further down changed them.
fn table_xml(doc: &Document, els: &[El], t: &crate::tables::Table, parts: &mut Parts, (ml, mr): (i32, i32), now: &mut InForce) -> String {
    let opt = crate::tables::opt_at(els, t.def);
    let look = crate::fmt_build::table_look(els, t);
    let fill = crate::fmt_build::gray_hex(opt.gray);
    let fx = crate::tables::tblx::Info::of(els, t);
    // lines with colours and styles of 6.x, fills with colours and patterns
    let pens = if fx.plain { vec![] } else { crate::tables::tblx::resolved(els, t, &fx) };
    let mut cols = t.cols.clone();
    let mut pr = String::from("<w:tblW w:w=\"0\" w:type=\"auto\"/>");
    let moved = (ml, mr) != (doc.init.left, doc.init.right);
    let off = crate::fmt_build::moved_table(&doc.init, (ml, mr), opt.pos, cols.iter().sum());
    // (Word before 2013, and a file that does not name its version, puts
    // the text of the first cell at the indent, not the edge of the
    // table: that is the room at the left of the cell further on)
    let room = if opt.pad == TblOpt::default().pad { 115 } else { twips(opt.pad[0]) };
    let at = |x: i32| match twips(x) + room {
        0 => String::new(),
        v => format!("<w:tblInd w:w=\"{v}\" w:type=\"dxa\"/>"),
    };
    let ind = at(off.unwrap_or(0));
    match opt.pos {
        TblPos::Left => pr.push_str(&ind),
        TblPos::Right | TblPos::Center if moved => pr.push_str(&ind),
        TblPos::Right => pr.push_str("<w:jc w:val=\"right\"/>"),
        TblPos::Center => pr.push_str("<w:jc w:val=\"center\"/>"),
        TblPos::Full => {
            cols = crate::fmt_build::full_widths(&cols, doc.init.page_width - ml - mr);
            if moved {
                // (between margins that are not the page's: its width, and where it starts)
                pr = format!("<w:tblW w:w=\"{}\" w:type=\"dxa\"/>{ind}", twips(cols.iter().sum::<i32>()));
            } else {
                pr = String::from("<w:tblW w:w=\"5000\" w:type=\"pct\"/>");
            }
        }
        TblPos::Set(x) => pr.push_str(&at(x - doc.init.left)),
    }
    let mar = if opt.pad == TblOpt::default().pad {
        String::from("<w:left w:w=\"115\" w:type=\"dxa\"/><w:right w:w=\"115\" w:type=\"dxa\"/>")
    } else {
        let m = |side: &str, k: usize| format!("<w:{side} w:w=\"{}\" w:type=\"dxa\"/>", twips(opt.pad[k]));
        format!("{}{}{}{}", m("top", 2), m("left", 0), m("bottom", 3), m("right", 1))
    };
    let mut x = format!(
        "<w:tbl><w:tblPr>{pr}<w:tblBorders><w:top w:val=\"double\" w:sz=\"4\" w:space=\"0\" w:color=\"000000\"/><w:left w:val=\"double\" w:sz=\"4\" w:space=\"0\" w:color=\"000000\"/><w:bottom w:val=\"double\" w:sz=\"4\" w:space=\"0\" w:color=\"000000\"/><w:right w:val=\"double\" w:sz=\"4\" w:space=\"0\" w:color=\"000000\"/><w:insideH w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"000000\"/><w:insideV w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"000000\"/></w:tblBorders><w:tblLayout w:type=\"fixed\"/><w:tblCellMar>{mar}</w:tblCellMar></w:tblPr><w:tblGrid>"
    );
    for w in &cols {
        x.push_str(&format!("<w:gridCol w:w=\"{}\"/>", twips(*w)));
    }
    x.push_str("</w:tblGrid>");
    // joined cells: w:gridSpan across, w:vMerge down; the cells they
    // cover are left out (across) or written as empty continuations (down)
    use crate::tables::Slot;
    let slots = t.slots(els);
    for (r, row) in t.rows.iter().enumerate() {
        // a row of fixed height: `w:trHeight` with `w:hRule="exact"`
        let rx = fx.row(r);
        let mut trpr = rx.height.map_or(String::new(), |h| format!("<w:trHeight w:val=\"{}\" w:hRule=\"exact\"/>", twips(h)));
        if r < opt.header_rows as usize {
            trpr.push_str("<w:tblHeader/>");
        }
        x.push_str(&if trpr.is_empty() { "<w:tr>".to_string() } else { format!("<w:tr><w:trPr>{trpr}</w:trPr>") });
        for (c, _) in row.iter().enumerate() {
            let (a, b) = t.cell_range(els, r, c);
            // (what this cell starts with, and what it leaves)
            let lead = now.codes(doc);
            now.run(&els[a..b]);
            let (span, merge) = match slots[r][c] {
                Slot::Normal => (1, ""),
                Slot::Anchor { cols, rows } => (cols, if rows > 1 { "<w:vMerge w:val=\"restart\"/>" } else { "" }),
                Slot::Covered { r: ar, c: ac } => {
                    if ar == r || ac != c {
                        continue;
                    }
                    match slots[ar][ac] {
                        Slot::Anchor { cols, .. } => (cols, "<w:vMerge/>"),
                        _ => (1, "<w:vMerge/>"),
                    }
                }
            };
            let w: i32 = (c..(c + span).min(cols.len().max(c + 1))).map(|k| cols.get(k).copied().unwrap_or(1200)).sum();
            let grid = if span > 1 { format!("<w:gridSpan w:val=\"{span}\"/>") } else { String::new() };
            // every piece of a cell joined downwards carries its own lines
            let (cell, plain) = (look.area(r, c, span, 1), look.plain_area(r, c, span, 1));
            let mut fmt = String::new();
            let px = pens.get(r).and_then(|row| row.get(c)).copied().unwrap_or_default();
            let px_right = pens.get(r).and_then(|row| row.get((c + span).saturating_sub(1))).map_or(None, |x| x.pens[1]);
            let side_pens = [px.pens[0], px_right, px.pens[2], px.pens[3]];
            if cell.lines != plain.lines || side_pens.iter().any(|p| p.is_some()) {
                // (a side with a pen of its own: its style and `w:color`)
                let side = |name: &str, k: usize| match side_pens[k] {
                    Some(p) => crate::linefill_io::docx_side(name, &doc.line_defs, p, 0, false),
                    None => border_xml(name, cell.lines[k]),
                };
                fmt = format!("<w:tcBorders>{}{}{}{}</w:tcBorders>", side("top", 2), side("left", 0), side("bottom", 3), side("right", 1));
            }
            match px.fill.filter(|f| !f.is_none()) {
                Some(f) => fmt.push_str(&crate::linefill_io::docx_shd(f)),
                None if cell.shade => fmt.push_str(&format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{fill}\"/>")),
                None => {}
            }
            // a row of one line of text: its cells do not wrap; margins
            // of the row: the margins of its cells
            if rx.single {
                fmt.push_str("<w:noWrap/>");
            }
            if let Some(m) = rx.mar {
                fmt.push_str(&format!("<w:tcMar><w:top w:w=\"{}\" w:type=\"dxa\"/><w:bottom w:w=\"{}\" w:type=\"dxa\"/></w:tcMar>", twips(m[0]), twips(m[1])));
            }
            // vertical alignment of the cell (Table Edit, 2 Format, 1 Cell)
            match crate::math::cell_opt(els, t, r, c).valign {
                VAlign::Top => {}
                VAlign::Center => fmt.push_str("<w:vAlign w:val=\"center\"/>"),
                VAlign::Bottom => fmt.push_str("<w:vAlign w:val=\"bottom\"/>"),
            }
            x.push_str(&format!("<w:tc><w:tcPr><w:tcW w:w=\"{}\" w:type=\"dxa\"/>{grid}{merge}{fmt}</w:tcPr>", twips(w)));
            if merge == "<w:vMerge/>" {
                x.push_str("<w:p/></w:tc>");
                continue;
            }
            parts.list_share = parts.nested == 0;
            let cell_els: Vec<El> = lead.into_iter().chain(els[a..b].iter().cloned()).collect();
            let outer = std::mem::replace(&mut parts.in_cell, true);
            let inner = body_xml(doc, &cell_els, parts);
            parts.in_cell = outer;
            x.push_str(if inner.is_empty() { "<w:p/>" } else { &inner });
            x.push_str("</w:tc>");
        }
        x.push_str("</w:tr>");
    }
    x.push_str("</w:tbl>");
    x
}

thread_local! {
    /// The file being read says it is of Word 2013 or later: `w:tblInd`
    /// is where the edge of a table stands.
    static AT_EDGE: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// Where the reader is inside the properties of a table.
#[derive(Clone, Copy, PartialEq, Eq)]
enum TblCtx {
    None,
    TblPr,
    TblBorders,
    TblCellMar,
    TcPr,
    TcBorders,
}

/// What a table cell hands on to the next one and to the text behind.
struct InForce {
    just: Justify,
    spacing: u32,
    height: Option<i32>,
    /// `[Para Spacing]`
    after: u32,
    font: FontSpec,
    attrs: AttrSet,
}

impl InForce {
    fn run(&mut self, els: &[El]) {
        for c in els.iter().filter_map(|e| e.code()) {
            match c {
                Code::Just(j) => self.just = *j,
                Code::LineSpacing(s) => self.spacing = *s,
                Code::Font(f) => self.font = f.clone(),
                Code::AttrOn(a) => self.attrs.set(*a, true),
                Code::AttrOff(a) => self.attrs.set(*a, false),
                Code::Fmt(crate::fmt::Fmt::LnHeight(h)) => self.height = *h,
                Code::Fmt(crate::fmt::Fmt::ParaSpacing(v)) => self.after = *v,
                Code::Fmt(f) => self.attrs.follow(f),
                _ => {}
            }
        }
    }
    /// It as codes, in front of a text that starts as `doc` does.
    fn codes(&self, doc: &Document) -> Vec<El> {
        let f = self.attrs.forms();
        let pick = |a: u32, b: u32| if f & a != 0 { 1 } else if f & b != 0 { 2 } else { 0 };
        let form = crate::fmt::Fmt::NumForm { figures: pick(AttrSet::LINING, AttrSet::OLD_STYLE), width: pick(AttrSet::PROPORTIONAL, AttrSet::TABULAR) };
        let named = f != 0 || doc.initial_codes.iter().any(|e| matches!(e, El::Code(Code::Fmt(crate::fmt::Fmt::NumForm { .. }))));
        let mut v = vec![El::Code(Code::LineSpacing(self.spacing)), El::Code(Code::Font(self.font.clone()))];
        v.extend(self.attrs.iter().map(|a| El::Code(Code::AttrOn(a))));
        v.extend(named.then_some(El::Code(Code::Fmt(form))));
        v.push(El::Code(Code::Fmt(crate::fmt::Fmt::LnHeight(self.height))));
        v.push(El::Code(Code::Fmt(crate::fmt::Fmt::ParaSpacing(self.after))));
        v.push(El::Code(Code::Just(self.just)));
        v
    }
}

fn is_formatting(e: &El) -> bool {
    match e {
        El::Ch(_) => false,
        El::Code(c) => !matches!(
            c,
            Code::Tab | Code::Indent | Code::DblIndent | Code::MarRel | Code::HardSpace | Code::HardHyphen | Code::HRt | Code::HPg
        ),
    }
}

fn apply_para(pf: &mut ParaFmt, font: &mut FontSpec, c: &Code) {
    match c {
        Code::Just(j) => pf.just = *j,
        Code::LRMargin { left, right } => {
            pf.left = *left;
            pf.right = *right
        }
        Code::LineSpacing(s) => pf.spacing = *s,
        Code::TabSet(t) => pf.tabs = t.clone(),
        Code::Font(f) => *font = f.clone(),
        Code::Fmt(crate::fmt::Fmt::ParaLeft(v)) => pf.par.0 = *v,
        Code::Fmt(crate::fmt::Fmt::ParaRight(v)) => pf.par.1 = *v,
        Code::Fmt(crate::fmt::Fmt::FirstIndent(v)) => pf.par.2 = *v,
        Code::Fmt(crate::fmt::Fmt::ParaSpacing(v)) => pf.par.3 = *v,
        Code::Fmt(crate::fmt::Fmt::LnHeight(h)) => pf.height = h.filter(|h| *h > 0),
        _ => {}
    }
}

fn styles_xml(doc: &Document) -> String {
    let f = xml_esc(&doc.init.font.name);
    let sz = doc.init.font.size_cpt / 50;
    let line = 240 * doc.init.line_spacing / 100;
    let lang = crate::fmtdocx::doc_lang(doc);
    let own = crate::docx_styles::styles_xml(doc);
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:styles xmlns:w=\"{W_NS}\"{}><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii=\"{f}\" w:hAnsi=\"{f}\" w:cs=\"{f}\" w:eastAsia=\"{f}\"/><w:sz w:val=\"{sz}\"/><w:szCs w:val=\"{sz}\"/><w:lang w:val=\"{lang}\"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after=\"0\" w:line=\"{line}\" w:lineRule=\"auto\"/></w:pPr></w:pPrDefault></w:docDefaults><w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/><w:qFormat/></w:style><w:style w:type=\"character\" w:styleId=\"Hyperlink\"><w:name w:val=\"Hyperlink\"/><w:uiPriority w:val=\"99\"/><w:unhideWhenUsed/><w:rPr><w:color w:val=\"0563C1\" w:themeColor=\"hyperlink\"/><w:u w:val=\"single\"/></w:rPr></w:style>{own}</w:styles>",
        w14_names(&own)
    )
}

fn core_xml(doc: &Document) -> String {
    let s = &doc.summary;
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:dcterms=\"http://purl.org/dc/terms/\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\"><dc:title>{}</dc:title><dc:subject>{}</dc:subject><dc:creator>{}</dc:creator><dc:description>{}</dc:description></cp:coreProperties>",
        xml_esc(&s.descriptive_name),
        xml_esc(&s.subject),
        xml_esc(&s.author),
        xml_esc(&s.comments)
    )
}

fn custom_xml(doc: &Document) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Properties xmlns=\"http://schemas.openxmlformats.org/officeDocument/2006/custom-properties\" xmlns:vt=\"http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes\"><property fmtid=\"{{D5CDD505-2E9C-101B-9397-08002B2CF9AE}}\" pid=\"2\" name=\"WP51NativeId\"><vt:lpwstr>{}</vt:lpwstr></property></Properties>",
        xml_esc(&doc.id)
    )
}

pub fn write_docx(doc: &Document) -> std::io::Result<Vec<u8>> {
    let mut parts = Parts::default();
    let docxml = document_xml(doc, &mut parts);
    let hash = fnv(docxml.as_bytes());
    let stream_txt = format!("#HASH {hash:016x}\n{}", stream::write(doc));
    let mut buf = std::io::Cursor::new(Vec::new());
    {
        let mut z = zip::ZipWriter::new(&mut buf);
        let opt = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        const WML: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml";
        const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
        let ns = format!("xmlns:w=\"{W_NS}\" xmlns:r=\"{REL}\" {}", crate::gfxdocx::NS);
        let mut overrides = format!(
            "<Override PartName=\"/word/document.xml\" ContentType=\"{WML}.document.main+xml\"/><Override PartName=\"/word/styles.xml\" ContentType=\"{WML}.styles+xml\"/><Override PartName=\"/word/settings.xml\" ContentType=\"{WML}.settings+xml\"/><Override PartName=\"/docProps/core.xml\" ContentType=\"application/vnd.openxmlformats-package.core-properties+xml\"/><Override PartName=\"/docProps/custom.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.custom-properties+xml\"/>"
        );
        let mut rels = format!(
            "<Relationship Id=\"rId1\" Type=\"{REL}/styles\" Target=\"styles.xml\"/><Relationship Id=\"rId2\" Type=\"{REL}/settings\" Target=\"settings.xml\"/>"
        );
        let mut files: Vec<(String, String)> = vec![];
        let sep = |kind: &str| {
            format!(
                "<w:{kind} w:type=\"separator\" w:id=\"-1\"><w:p><w:r><w:separator/></w:r></w:p></w:{kind}><w:{kind} w:type=\"continuationSeparator\" w:id=\"0\"><w:p><w:r><w:continuationSeparator/></w:r></w:p></w:{kind}>"
            )
        };
        for (kind, list, root) in [("footnote", &parts.foot, "footnotes"), ("endnote", &parts.end, "endnotes")] {
            if list.is_empty() {
                continue;
            }
            let mut x = format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:{root} {ns}{}>{}", w14_names(&list.concat()), sep(kind));
            for (k, body) in list.iter().enumerate() {
                x.push_str(&format!("<w:{kind} w:id=\"{}\">{body}</w:{kind}>", k + 1));
            }
            x.push_str(&format!("</w:{root}>"));
            overrides.push_str(&format!("<Override PartName=\"/word/{root}.xml\" ContentType=\"{WML}.{root}+xml\"/>"));
            rels.push_str(&format!("<Relationship Id=\"rId{root}\" Type=\"{REL}/{root}\" Target=\"{root}.xml\"/>"));
            files.push((format!("word/{root}.xml"), x));
        }
        if !parts.comments.is_empty() {
            let author = xml_esc(&crate::track::author());
            let date = crate::track::now_iso();
            let mut x = format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:comments {ns}>");
            for (k, body) in parts.comments.iter().enumerate() {
                x.push_str(&format!("<w:comment w:id=\"{k}\" w:author=\"{author}\" w:date=\"{date}\">{body}</w:comment>"));
            }
            x.push_str("</w:comments>");
            overrides.push_str(&format!("<Override PartName=\"/word/comments.xml\" ContentType=\"{WML}.comments+xml\"/>"));
            rels.push_str(&format!("<Relationship Id=\"rIdComments\" Type=\"{REL}/comments\" Target=\"comments.xml\"/>"));
            files.push(("word/comments.xml".into(), x));
        }
        if !parts.nums.is_empty() {
            overrides.push_str(&format!("<Override PartName=\"/word/numbering.xml\" ContentType=\"{WML}.numbering+xml\"/>"));
            rels.push_str(&format!("<Relationship Id=\"rIdNumbering\" Type=\"{REL}/numbering\" Target=\"numbering.xml\"/>"));
            files.push(("word/numbering.xml".into(), crate::docx_styles::numbering_xml(&parts.nums)));
        }
        let mut even_odd = false;
        for (k, (which, occ, body)) in parts.hf.iter().enumerate() {
            let tag = if *which < 2 { "hdr" } else { "ftr" };
            let part = if *which < 2 { "header" } else { "footer" };
            if *occ == Occurrence::Even {
                even_odd = true;
            }
            let body = if body.is_empty() { "<w:p/>".to_string() } else { body.clone() };
            let x = format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:{tag} {ns}{}>{body}</w:{tag}>", w14_names(&body));
            overrides.push_str(&format!("<Override PartName=\"/word/{part}{k}.xml\" ContentType=\"{WML}.{part}+xml\"/>"));
            rels.push_str(&format!("<Relationship Id=\"rIdHF{k}\" Type=\"{REL}/{part}\" Target=\"{part}{k}.xml\"/>"));
            files.push((format!("word/{part}{k}.xml"), x));
        }
        for (k, url) in parts.links.iter().enumerate() {
            rels.push_str(&format!("<Relationship Id=\"rIdL{k}\" Type=\"{REL}/hyperlink\" Target=\"{}\" TargetMode=\"External\"/>", xml_esc(url)));
        }
        for (k, (name, _, ext)) in parts.media.iter().enumerate() {
            rels.push_str(&format!("<Relationship Id=\"rIdImg{}\" Type=\"{REL}/image\" Target=\"media/{name}\"/>", k + 1));
            let def = format!("<Default Extension=\"{ext}\" ContentType=\"{}\"/>", if *ext == "jpeg" { "image/jpeg" } else { crate::raster::sniff(&parts.media[k].1).map(|f| f.mime()).unwrap_or("application/octet-stream") });
            if !overrides.contains(&def) {
                overrides.push_str(&def);
            }
        }
        let styles = styles_xml(doc);
        let settings = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:settings {ns}>{}<w:defaultTabStop w:val=\"720\"/>{}{}</w:settings>",
            format!("{}{}", crate::pagex::settings_xml(doc).0, if doc.track { "<w:trackRevisions/>" } else { "" }),
            format!("{}{}{}", crate::fmtdocx::settings_xml(doc), if even_odd { "<w:evenAndOddHeaders/>" } else { "" }, crate::pagex::settings_xml(doc).1),
            crate::notes::settings_xml(doc) + &compat_xml(doc, docxml.contains("<w14:") || files.iter().any(|f| f.1.contains("<w14:")) || styles.contains("<w14:"))
        );
        let mut all: Vec<(String, String)> = vec![
            (
                "[Content_Types].xml".into(),
                format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Default Extension=\"txt\" ContentType=\"text/plain\"/>{overrides}</Types>"),
            ),
            (
                "_rels/.rels".into(),
                format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"{REL}/officeDocument\" Target=\"word/document.xml\"/><Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties\" Target=\"docProps/core.xml\"/><Relationship Id=\"rId3\" Type=\"{STREAM_REL}\" Target=\"{STREAM_PART}\"/><Relationship Id=\"rId4\" Type=\"{REL}/custom-properties\" Target=\"docProps/custom.xml\"/></Relationships>"),
            ),
            (
                "word/_rels/document.xml.rels".into(),
                format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">{rels}</Relationships>"),
            ),
            ("word/document.xml".into(), docxml),
            ("word/styles.xml".into(), styles),
            ("word/settings.xml".into(), settings),
            ("docProps/core.xml".into(), core_xml(doc)),
            ("docProps/custom.xml".into(), custom_xml(doc)),
            (STREAM_PART.into(), stream_txt),
        ];
        all.extend(files);
        let files = all;
        for (name, data) in files {
            z.start_file(name.as_str(), opt).map_err(std::io::Error::other)?;
            z.write_all(data.as_bytes())?;
        }
        for (name, data, _) in &parts.media {
            z.start_file(format!("word/media/{name}"), zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored)).map_err(std::io::Error::other)?;
            z.write_all(data)?;
        }
        z.finish().map_err(std::io::Error::other)?;
    }
    Ok(buf.into_inner())
}

// ------------------------------------------------------------------ read

pub fn read_docx(bytes: &[u8]) -> std::io::Result<Document> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(std::io::Error::other)?;
    let media = crate::gfxdocx::read_media(&mut z);
    let mut read_part = |name: &str| -> Option<String> {
        let mut f = z.by_name(name).ok()?;
        let mut s = String::new();
        f.read_to_string(&mut s).ok()?;
        Some(s)
    };
    read_parts_with_media(&mut read_part, &media)
}

/// Read a WordprocessingML package given a part lookup (`"word/document.xml"`
/// → its text).  Used for .docx/.docm/.dotx/.dotm (ZIP) and for Word's
/// flat OPC XML (`pkg:package`).
pub fn read_parts(read_part: &mut dyn FnMut(&str) -> Option<String>) -> std::io::Result<Document> {
    read_parts_with_media(read_part, &Default::default())
}

/// Read the document from its package parts; `media` holds word/media/* pictures.
pub fn read_parts_with_media(read_part: &mut dyn FnMut(&str) -> Option<String>, media: &std::collections::HashMap<String, Vec<u8>>) -> std::io::Result<Document> {
    let docxml = read_part("word/document.xml").ok_or_else(|| std::io::Error::other("not a Word document"))?;
    let doc_id = read_part("docProps/custom.xml")
        .and_then(|x| {
            let k = x.find("name=\"WP51NativeId\"")?;
            let rest = &x[k..];
            let a = rest.find("<vt:lpwstr>")? + "<vt:lpwstr>".len();
            let b = rest[a..].find("</vt:lpwstr>")? + a;
            Some(rest[a..b].to_string())
        })
        .unwrap_or_default();
    if let Some(st) = read_part(STREAM_PART) {
        if let Some(rest) = st.strip_prefix("#HASH ") {
            if let Some((h, body)) = rest.split_once('\n') {
                if u64::from_str_radix(h.trim(), 16).ok() == Some(fnv(docxml.as_bytes())) {
                    if let Some(mut d) = stream::read(body) {
                        if d.id.is_empty() {
                            d.id = doc_id.clone();
                        }
                        return Ok(d);
                    }
                }
            }
        }
    }
    let theme = read_part("word/theme/theme1.xml").map(|t| theme_fonts(&t)).unwrap_or_default();
    let docxml = open_sections(with_theme(without_old_formats(docxml), &theme));
    let read_part = &mut |p: &str| read_part(p).map(|x| with_theme(without_old_formats(x), &theme));
    let styles = read_part("word/styles.xml");
    let numbering = read_part("word/numbering.xml");
    // (what the file says of its fonts chooses the substitute for one that
    // is not installed)
    if let Some(t) = read_part("word/fontTable.xml") {
        crate::fonts::note_font_table(&t);
    }
    // (the lists in notes, headers and footers: each kind counts for itself)
    let wnum = numbering.as_deref().map(crate::docx_styles::read_numbering).unwrap_or_default();
    // (the margins of the page stand in the main text)
    let page = docxml.find("<w:pgMar").and_then(|a| docxml[a..].find('>').map(|b| docxml[a..=a + b].to_string())).unwrap_or_default();
    let wrap_part = |x: &str| wrap_body(&format!("{x}<w:sectPr>{page}</w:sectPr>"));
    let mut notes: std::collections::HashMap<(bool, String), Vec<El>> = Default::default();
    for (part, tag, foot) in [("word/footnotes.xml", "footnote", true), ("word/endnotes.xml", "endnote", false)] {
        if let Some(x) = read_part(part) {
            let mut lists = crate::docx_styles::ListState::default();
            for (id, inner) in elements_with_id(&x, tag) {
                let mut d = parse_nested_xml(&wrap_part(&inner), styles.as_deref(), &wnum, &mut lists);
                if d.els.iter().any(crate::notes::is_num) {
                    // the number mark at the start goes, with the space after
                    // it (the options print it); one elsewhere stays
                    d.normalize_attrs();
                    crate::notes::from_file(&mut d.els, true);
                } else if matches!(d.els.first(), Some(El::Ch(' '))) {
                    // drop the space after the reference mark
                    d.els.remove(0);
                }
                notes.insert((foot, id), d.els);
            }
        }
    }
    let mut comments: std::collections::HashMap<String, String> = Default::default();
    if let Some(x) = read_part("word/comments.xml") {
        for (id, inner) in elements_with_id(&x, "comment") {
            let cd = parse_document_xml(&wrap_body(&inner), styles.as_deref());
            // (the paragraph end behind the last one is not the comment's)
            let end = cd.els.iter().rposition(|e| !matches!(e, El::Code(Code::HRt | Code::AttrOff(_)))).map_or(0, |k| k + 1);
            comments.insert(id, crate::comments::joined(&crate::comments::rich_text(&cd.els[..end])));
        }
    }
    AT_EDGE.set(read_part("word/settings.xml").is_some_and(|x| tags(&x, "compatSetting").iter().any(|t| attr_in(t, "w:name").as_deref() == Some("compatibilityMode") && attr_in(t, "w:val").and_then(|v| v.parse::<u32>().ok()).is_some_and(|v| v >= 15))));
    let rels0 = read_part("word/_rels/document.xml.rels").unwrap_or_default();
    let body_xml_conv = crate::gfxdocx::convert_drawings(&docxml, &rels0, media, styles.as_deref());
    // (Word and LibreOffice name even pages also where they have none of
    // their own: the settings say whether they do)
    let has_even = docxml.contains("w:type=\"even\"") && read_part("word/settings.xml").is_none_or(|x| tags(&x.replace("<w:evenAndOddHeaders/>", "<w:evenAndOddHeaders />"), "evenAndOddHeaders").iter().any(|t| !matches!(attr_in(t, "w:val").as_deref(), Some("0" | "false" | "off"))));
    let mut starts = sect_starts(&docxml, has_even, &mut |id| {
        let t = tags(&rels0, "Relationship").into_iter().find(|r| attr_in(r, "Id").as_deref() == Some(id)).and_then(|r| attr_in(&r, "Target"))?;
        read_part(&format!("word/{}", t.trim_start_matches('/').trim_start_matches("word/")))
    });
    // the header or footer of a part
    let hf_text = |x: &str| {
        let mut els = parse_nested_xml(&wrap_part(x), styles.as_deref(), &wnum, &mut Default::default()).els;
        resolve_links(&mut els, "");
        // (empty lines at the end go, also those in front of the
        // codes that end attributes there: the empty line written
        // below a header has the attributes of its last line)
        while let Some(k) = els.iter().rposition(|e| !matches!(e, El::Code(Code::AttrOff(_)))) {
            if !matches!(els[k], El::Code(Code::HRt)) {
                break;
            }
            els.remove(k);
        }
        els
    };
    // a header of its own on the first page of a section: it stands at the
    // top of the page, and the one of the other pages behind its first
    // paragraph (a header behind the first line begins on the next page)
    for s in &mut starts {
        for (which, occ, x) in std::mem::take(&mut s.heads) {
            let (x, marks) = crate::gfxdocx::take_watermarks(&x.unwrap_or_default());
            for (which, inner) in marks {
                s.codes.push(El::Code(Code::HeadFoot { which, occ, els: hf_text(&inner) }));
            }
            let els = hf_text(&x);
            s.codes.push(El::Code(Code::HeadFoot { which, occ: if els.is_empty() { Occurrence::Discontinue } else { occ }, els }));
        }
        for (which, first, other) in std::mem::take(&mut s.first) {
            let text = |x: &str| hf_text(&crate::gfxdocx::take_watermarks(x).0);
            let occ = if has_even { Occurrence::Odd } else { Occurrence::Every };
            s.codes.push(El::Code(Code::HeadFoot { which, occ, els: text(&first) }));
            let els = other.map(|x| text(&x)).unwrap_or_default();
            s.after.push(El::Code(Code::HeadFoot { which, occ: if els.is_empty() { Occurrence::Discontinue } else { occ }, els }));
        }
    }
    let first = starts.first_mut().map(|s| std::mem::take(&mut s.codes)).unwrap_or_default();
    let mut d = parse_document_xml_lists(&body_xml_conv, styles.as_deref(), &wnum, &mut Default::default(), &notes, &comments, true, starts);
    d.els.splice(0..0, first);
    crate::fmtdocx::after_read(&mut d, &docxml, read_part("word/settings.xml").as_deref(), styles.as_deref());
    // (the document says that Word does not balance its columns)
    if read_part("word/settings.xml").is_some_and(|x| x.contains("<w:noColumnBalance")) {
        for e in d.els.iter_mut() {
            if let El::Code(Code::ColDef { kind, .. }) = e {
                if *kind == ColKind::Balanced {
                    *kind = ColKind::Newspaper;
                }
            }
        }
    }
    crate::notes::after_read(&mut d, read_part("word/settings.xml").as_deref());
    d.hide_foreign_hidden();
    // headers / footers of the first section
    let top = &docxml[..docxml.find("</w:sectPr>").unwrap_or(docxml.len())];
    let rels = read_part("word/_rels/document.xml.rels").unwrap_or_default();
    let mut hf: Vec<El> = vec![];
    let mut wms: Vec<(u8, Occurrence, Vec<El>)> = vec![];
    for (tag, base) in [("headerReference", 0u8), ("footerReference", 2u8)] {
        for t in tags(top, tag) {
            let ty = attr_in(&t, "w:type").unwrap_or_else(|| "default".into());
            let Some(rid) = attr_in(&t, "r:id") else { continue };
            let occ = match ty.as_str() {
                "even" if has_even => Occurrence::Even,
                "even" | "first" => continue,
                _ if has_even => Occurrence::Odd,
                _ => Occurrence::Every,
            };
            let Some(target) = tags(&rels, "Relationship").into_iter().find(|r| attr_in(r, "Id").as_deref() == Some(rid.as_str())).and_then(|r| attr_in(&r, "Target")) else {
                continue;
            };
            let path = format!("word/{}", target.trim_start_matches('/').trim_start_matches("word/"));
            if let Some(x) = read_part(&path) {
                let (x, marks) = crate::gfxdocx::take_watermarks(&x);
                for (which, inner) in marks {
                    let mut els = parse_document_xml(&wrap_body(&inner), styles.as_deref()).els;
                    while matches!(els.last(), Some(El::Code(Code::HRt))) {
                        els.pop();
                    }
                    wms.push((which, occ, els));
                }
                let els = hf_text(&x);
                if els.is_empty() {
                    continue;
                }
                let which = base + if occ == Occurrence::Even { 1 } else { 0 };
                if !hf.iter().any(|e| matches!(e, El::Code(Code::HeadFoot { which: w, .. }) if *w == which)) {
                    hf.push(El::Code(Code::HeadFoot { which, occ, els }));
                }
            }
        }
    }
    // a watermark in the odd and in the even header is one for every page
    for which in HF_WATERMARK..HF_KINDS as u8 {
        let mut mine = wms.iter().filter(|x| x.0 == which);
        if let Some((_, occ, els)) = mine.next() {
            let occ = if mine.any(|x| x.1 != *occ) { Occurrence::Every } else { *occ };
            hf.push(El::Code(Code::HeadFoot { which, occ, els: els.clone() }));
        }
    }
    resolve_links(&mut d.els, &rels);
    if !hf.is_empty() {
        let tail = std::mem::take(&mut d.els);
        d.els = hf;
        d.els.extend(tail);
    }
    // (a header that another one of its kind follows at the same place says
    // nothing: that of the other pages in front of that of the first)
    let mut k = 0;
    while k < d.els.len() {
        let again = match &d.els[k] {
            El::Code(Code::HeadFoot { which, occ, .. }) => d.els[k + 1..].iter().take_while(|e| matches!(e, El::Code(c) if !matches!(c, Code::HRt | Code::HPg | Code::TblDef { .. } | Code::ColOn))).any(|e| matches!(e, El::Code(Code::HeadFoot { which: w, occ: o, .. }) if w == which && o == occ)),
            _ => false,
        };
        if again {
            d.els.remove(k);
        } else {
            k += 1;
        }
    }
    d.id = doc_id;
    if read_part("word/settings.xml").is_some_and(|x| x.contains("trackRevisions")) {
        d.track = true;
    }
    Ok(d)
}

/// The attributes a run's properties say (not the sizes).
fn rstate_attrs(rs: &RState) -> AttrSet {
    let mut a = AttrSet::default();
    a.set(Attr::Bold, rs.b);
    a.set(Attr::Italic, rs.i);
    a.set(Attr::Underline, rs.u == Some(false));
    a.set(Attr::DblUnderline, rs.u == Some(true));
    a.set(Attr::Strikeout, rs.strike);
    a.set(Attr::SmallCaps, rs.smallcaps);
    a.set(Attr::Superscript, rs.sup);
    a.set(Attr::Subscript, rs.sub);
    a
}

/// A field there is a code for, its instruction as pieces of text with
/// their attributes (`base`: those of the run that ends the field): an
/// overstrike (`EQ \o(a,b)`), else what `field_fmt` knows.
fn field_code(instr: &str, pieces: &[(String, AttrSet)], base: AttrSet) -> Option<crate::fmt::Fmt> {
    crate::ovrstk::from_eq_field(pieces, base).map(crate::fmt::Fmt::Ovrstk).or_else(|| field_fmt(instr))
}

/// A field there is a code for: `BARCODE`, `FILENAME` (`\p`: with the
/// folder), `EQ \o(a,b)` (an overstrike); its result is not read as text.
fn field_fmt(instr: &str) -> Option<crate::fmt::Fmt> {
    if let Some(o) = crate::ovrstk::from_eq_field(&[(instr.to_string(), AttrSet::default())], AttrSet::default()) {
        return Some(crate::fmt::Fmt::Ovrstk(o));
    }
    let t = instr.trim();
    // (PAGE: the page number, as [Insert Pg Num] has it)
    if t.split_whitespace().next().is_some_and(|h| h.eq_ignore_ascii_case("PAGE")) {
        return Some(crate::fmt::Fmt::InsertPgNum("\u{2}".into()));
    }
    if t.get(..8).is_some_and(|h| h.eq_ignore_ascii_case("FILENAME")) {
        return Some(crate::fmt::Fmt::FileName { path: t[8..].to_ascii_lowercase().contains("\\p") });
    }
    barcode_instr(instr).map(crate::fmt::Fmt::BarCode)
}

/// The digits of a POSTNET `BARCODE "12345-6789" \u` field instruction
/// (with `\u` the text may be a whole address: its ZIP code counts).
fn barcode_instr(instr: &str) -> Option<String> {
    let t = instr.trim();
    if !t.get(..7).is_some_and(|h| h.eq_ignore_ascii_case("BARCODE")) {
        return None;
    }
    let rest = t[7..].trim();
    // another kind of bar code (\t), or one that names a bookmark (\b)
    if rest.contains("\\t") || rest.contains("\\T") || rest.contains("\\b") || rest.contains("\\B") {
        return None;
    }
    let data = match rest.strip_prefix('"') {
        Some(r) => r.split('"').next().unwrap_or(""),
        None => rest.split_whitespace().next().unwrap_or(""),
    };
    crate::barcode::digits(data).or_else(|| crate::barcode::digits(&crate::barcode::find_zip(&format!(" {}", data.replace("\\n", "\n")))))
}

/// The target of a `HYPERLINK "url" \\l "anchor"` field instruction.
fn hyperlink_instr(instr: &str) -> Option<String> {
    let t = instr.trim();
    let rest = t.strip_prefix("HYPERLINK")?.trim();
    let mut url = String::new();
    let mut anchor = None;
    let mut args = vec![];
    let mut it = rest.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '"' => {
                let mut a = String::new();
                for c in it.by_ref() {
                    if c == '"' {
                        break;
                    }
                    a.push(c);
                }
                args.push(a);
            }
            c if c.is_whitespace() => {}
            c => {
                let mut a = String::from(c);
                while let Some(&n) = it.peek() {
                    if n.is_whitespace() {
                        break;
                    }
                    a.push(n);
                    it.next();
                }
                args.push(a);
            }
        }
    }
    let mut k = 0;
    while k < args.len() {
        match args[k].as_str() {
            "\\l" => {
                anchor = args.get(k + 1).cloned();
                k += 2;
            }
            s if s.starts_with('\\') => k += if matches!(s, "\\o" | "\\t") { 2 } else { 1 },
            s => {
                if url.is_empty() {
                    url = s.to_string();
                }
                k += 1;
            }
        }
    }
    match anchor {
        Some(a) if url.is_empty() => Some(format!("#{a}")),
        Some(a) => Some(format!("{url}#{a}")),
        None if url.is_empty() => None,
        None => Some(url),
    }
}

/// Replace `[Link:\0rid:rIdN]` placeholders with the relationship target;
/// links whose target is unknown are dropped (their text stays).
fn resolve_links(els: &mut Vec<El>, rels: &str) {
    let mut out = Vec::with_capacity(els.len());
    let mut drop_ends = 0usize;
    for mut e in els.drain(..) {
        match &mut e {
            El::Code(Code::Link(u)) if u.starts_with('\u{0}') => {
                let rid = u.trim_start_matches("\u{0}rid:").to_string();
                let target = tags(rels, "Relationship").into_iter().find(|r| attr_in(r, "Id").as_deref() == Some(rid.as_str())).and_then(|r| attr_in(&r, "Target"));
                match target {
                    Some(t) => *u = t,
                    None => {
                        drop_ends += 1;
                        continue;
                    }
                }
            }
            El::Code(Code::LinkEnd) if drop_ends > 0 => {
                drop_ends -= 1;
                continue;
            }
            El::Code(Code::Note { els: inner, .. }) | El::Code(Code::HeadFoot { els: inner, .. }) => resolve_links(inner, ""),
            _ => {}
        }
        out.push(e);
    }
    *els = out;
}

#[allow(dead_code)]
pub fn resolve_links_pub(els: &mut Vec<El>, rels: &str) {
    resolve_links(els, rels)
}

fn wrap_body(inner: &str) -> String {
    format!("<w:document><w:body>{inner}</w:body></w:document>")
}

/// The fonts of a theme (`theme1.xml`): of headings and of the text.
fn theme_fonts(theme: &str) -> [Option<String>; 2] {
    ["<a:majorFont>", "<a:minorFont>"].map(|t| {
        let x = &theme[theme.find(t)?..];
        let x = &x[x.find("<a:latin")?..];
        attr_in(&x[..x.find('>')?], "typeface").filter(|f| !f.is_empty())
    })
}

/// `xml` without what tracked changes of format keep of the format as it
/// was (`w:pPrChange` and its like): only the present one is read.
fn without_old_formats(xml: String) -> String {
    const OLD: [&str; 9] = ["pPrChange", "rPrChange", "sectPrChange", "tblPrChange", "tblPrExChange", "tcPrChange", "trPrChange", "tblGridChange", "numberingChange"];
    let mut out = String::new();
    // (`done`: what is copied or left out; `at`: where to look on)
    let (mut done, mut at) = (0, 0);
    while let Some(k) = xml[at..].find("Change") {
        let end = at + k + "Change".len();
        let Some(a) = xml[at..end].rfind('<').map(|a| at + a) else {
            at = end;
            continue;
        };
        at = end;
        let name = &xml[a + 1..end];
        // (text that names such an element is none)
        if name.contains(|c: char| c.is_whitespace() || c == '>') || !OLD.contains(&name.rsplit(':').next().unwrap_or(name)) || !xml[end..].starts_with([' ', '>', '/', '\t', '\r', '\n']) {
            continue;
        }
        // (the end of the tag: a name in it can hold a >)
        let mut quote = None;
        let gt = xml[end..].bytes().position(|c| match quote {
            Some(q) => {
                if c == q {
                    quote = None;
                }
                false
            }
            None if c == b'"' || c == b'\'' => {
                quote = Some(c);
                false
            }
            None => c == b'>',
        });
        let Some(gt) = gt.map(|g| end + g) else { break };
        let close = format!("</{name}>");
        let to = if xml[..gt].ends_with('/') { gt + 1 } else { xml[gt..].find(&close).map_or(xml.len(), |c| gt + c + close.len()) };
        if to == xml.len() {
            break;
        }
        out.push_str(&xml[done..a]);
        (done, at) = (to, to);
    }
    if done == 0 {
        return xml;
    }
    out.push_str(&xml[done..]);
    out
}

/// The fonts Word names by their place in the theme (`w:asciiTheme`,
/// `w:hAnsiTheme`: they count before `w:ascii` and `w:hAnsi`) as names.
fn with_theme(xml: String, theme: &[Option<String>; 2]) -> String {
    if !xml.contains("Theme=\"") {
        return xml;
    }
    let mut out = String::with_capacity(xml.len());
    let mut rest = xml.as_str();
    while let Some(a) = rest.find("<w:rFonts ") {
        let b = rest[a..].find('>').map_or(rest.len(), |k| a + k);
        out.push_str(&rest[..a]);
        let mut tag = rest[a..b].to_string();
        for slot in ["ascii", "hAnsi"] {
            let font = attr_in(&tag, &format!(" w:{slot}Theme")).and_then(|v| theme[usize::from(v.starts_with("minor"))].clone());
            if let Some(f) = font {
                if let Some(k) = tag.find(&format!(" w:{slot}=\"")) {
                    let from = k + slot.len() + 5;
                    let to = tag[from..].find('"').map_or(tag.len(), |q| from + q + 1);
                    tag.replace_range(k..to, "");
                }
                tag.insert_str("<w:rFonts".len(), &format!(" w:{slot}=\"{}\"", xml_esc(&f)));
            }
        }
        out.push_str(&tag);
        rest = &rest[b..];
    }
    out.push_str(rest);
    out
}

/// `<w:sectPr/>` (a section that says nothing) as a start and an end tag,
/// like the others.
fn open_sections(mut xml: String) -> String {
    let mut at = 0;
    while let Some(a) = xml[at..].find("<w:sectPr").map(|k| at + k) {
        at = xml[a..].find('>').map_or(xml.len(), |k| a + k);
        if xml[..at].ends_with('/') && matches!(xml.as_bytes()[a + 9], b'/' | b' ') {
            xml.replace_range(at - 1..=at, "></w:sectPr>");
        }
    }
    xml
}

/// What a section of the main text begins with.
#[derive(Default)]
struct SectStart {
    /// `[HPg]`, and `[Force]` for a section on an odd or even page
    page: Vec<El>,
    /// paper and margins that are others than before, `[Center Pg]`,
    /// `[Suppress]`, the header of its first page
    codes: Vec<El>,
    /// left and right margin
    margins: Option<(i32, i32)>,
    /// a header or footer that is another than before: which (0-3), when,
    /// and its part (none: there is none any more)
    heads: Vec<(u8, Occurrence, Option<String>)>,
    /// the first page has a header or footer of its own: which (0, 2),
    /// its part, and the part for the other pages
    first: Vec<(u8, String, Option<String>)>,
    /// what stands behind the first paragraph of the section
    after: Vec<El>,
}

/// The sections of `document.xml`: whether each begins a page, stands in
/// the middle of its page (`w:vAlign`), and has a first page without the
/// header or footer of the others (`w:titlePg`); `part`: the text of the
/// header or footer with a relationship id; `has_even`: even pages have
/// headers and footers of their own.
fn sect_starts(xml: &str, has_even: bool, part: &mut dyn FnMut(&str) -> Option<String>) -> Vec<SectStart> {
    let mut out = vec![];
    let on = |s: &str, tag: &str| s.find(&format!("<w:{tag}")).is_some_and(|k| !matches!(attr_in(&s[k..k + s[k..].find('>').unwrap_or(0)], "w:val").as_deref(), Some("0" | "false" | "off")));
    let val = |s: &str, tag: &str| tags(s, tag).first().and_then(|t| attr_in(t, "w:val")).unwrap_or_default();
    // (a kind a section does not name is that of the section before it)
    let mut refs: std::collections::HashMap<(&str, String), String> = Default::default();
    let mut at = 0;
    let mut was_center = false;
    let mut paper: Option<(i32, i32)> = None;
    let mut top_bottom: Option<(i32, i32)> = None;
    let mut method = crate::fmt::NumMethod::Numbers;
    let mut shown: std::collections::HashMap<u8, Option<String>> = Default::default();
    while let Some(a) = xml[at..].find("<w:sectPr").map(|k| at + k) {
        let Some(b) = xml[a..].find("</w:sectPr>").map(|k| a + k) else { break };
        let (text, s) = (&xml[at..a], &xml[a..b]);
        // (with a tracked change the section as it was stands in it)
        let changed = s.find("<w:sectPrChange");
        let s = &s[..changed.unwrap_or(s.len())];
        at = if changed.is_some() { xml[b + 1..].find("</w:sectPr>").map_or(xml.len(), |k| b + 1 + k) } else { b };
        let last = !xml[at..].contains("<w:sectPr");
        let mut x = SectStart::default();
        let ty = val(s, "type");
        let page = ty != "continuous" && ty != "nextColumn";
        if page {
            x.page.push(El::Code(Code::HPg));
            if let Some(odd) = ["evenPage", "oddPage"].iter().position(|t| *t == ty) {
                x.page.push(El::Code(Code::Fmt(crate::fmt::Fmt::Force { odd: odd == 1 })));
            }
        }
        // the paper and the margins: a code where they change
        let pair = |tag: &str, a: &str, b: &str| {
            let t = tags(s, tag).into_iter().next()?;
            let n = |k: &str| attr_in(&t, k).and_then(file_wpu);
            Some((n(a)?, n(b)?))
        };
        if let Some((w, h)) = pair("pgSz", "w:w", "w:h").filter(|p| p.0 > 0 && p.1 > 0) {
            if paper.replace((w, h)).is_some_and(|p| p != (w, h)) {
                x.codes.push(El::Code(Code::Fmt(crate::fmt::Fmt::Paper(crate::fmt::Paper { w, h, ty: "Standard".into(), labels: None }))));
            }
        }
        // (a negative one: the text does not move for a header)
        if let Some((top, bottom)) = pair("pgMar", "w:top", "w:bottom").map(|p| (p.0.abs(), p.1.abs())) {
            if top_bottom.replace((top, bottom)).is_some_and(|p| p != (top, bottom)) {
                x.codes.push(El::Code(Code::TBMargin { top, bottom }));
            }
        }
        x.margins = pair("pgMar", "w:left", "w:right");
        x.codes.extend(crate::fmtdocx::section_numbers(s, &mut method, out.is_empty()));
        // (more than one page in the middle: from here on, till a section
        // that is not)
        let center = val(s, "vAlign") == "center";
        if center && !was_center && page && !last && !text.contains("w:type=\"page\"") && !text.contains("<w:lastRenderedPageBreak") {
            x.codes.push(El::Code(Code::CenterPage));
        } else if center != was_center {
            x.codes.push(El::Code(Code::Fmt(crate::fmt::Fmt::CenterPages(center))));
            was_center = center;
        }
        for kind in ["headerReference", "footerReference"] {
            for t in tags(s, kind) {
                if let Some(id) = attr_in(&t, "r:id") {
                    refs.insert((kind, attr_in(&t, "w:type").unwrap_or_else(|| "default".into())), id);
                }
            }
        }
        // (those of the first section stand at the top of the document)
        for (kind, base) in [("headerReference", 0u8), ("footerReference", 2)] {
            for (ty, which) in [("default", base), ("even", base + 1)].into_iter().take(if has_even { 2 } else { 1 }) {
                let text = refs.get(&(kind, ty.to_string())).and_then(|id| part(id));
                let was = shown.insert(which, text.clone());
                if !out.is_empty() && was.flatten() != text {
                    let occ = match (has_even, ty) {
                        (false, _) => Occurrence::Every,
                        (_, "even") => Occurrence::Even,
                        _ => Occurrence::Odd,
                    };
                    x.heads.push((which, occ, text));
                }
            }
        }
        if page && on(s, "titlePg") {
            let mut bits = 0;
            for (kind, b, which) in [("headerReference", 4u8, 0u8), ("footerReference", 0x10, 2)] {
                let mut empty = |ty: &str| refs.get(&(kind, ty.to_string())).and_then(|id| part(id)).is_none_or(|x| !["<w:t>", "<w:t ", "<w:fldSimple", "<w:instrText", "<w:drawing", "<w:pict", "<w:sym", "<w:object"].iter().any(|t| x.contains(t)));
                if empty("first") && !(empty("default") && empty("even")) {
                    bits |= if has_even { b * 3 } else { b };
                } else if !empty("first") {
                    let mut text = |ty: &str| refs.get(&(kind, ty.to_string())).and_then(|id| part(id));
                    let (first, other) = (text("first").unwrap_or_default(), text("default"));
                    if other.as_ref() != Some(&first) {
                        x.first.push((which, first, other));
                        // (the page can be an even one: not the header of those)
                        bits |= if has_even { b * 2 } else { 0 };
                    }
                }
            }
            if bits != 0 {
                x.codes.push(El::Code(Code::Suppress(bits)));
            }
        }
        out.push(x);
    }
    out
}

/// Every `<w:TAG …>` start tag (as text) in `xml`.
fn tags(xml: &str, tag: &str) -> Vec<String> {
    let mut out = vec![];
    let pat = format!("<w:{tag} ");
    let pat2 = format!("<{tag} ");
    for p in [pat, pat2] {
        let mut i = 0;
        while let Some(k) = xml[i..].find(&p) {
            let s = i + k;
            let e = xml[s..].find('>').map(|x| s + x + 1).unwrap_or(xml.len());
            out.push(xml[s..e].to_string());
            i = e;
        }
    }
    out
}

fn attr_in(tag: &str, name: &str) -> Option<String> {
    let p = format!("{name}=\"");
    let k = tag.find(&p)? + p.len();
    let e = tag[k..].find('"')? + k;
    Some(tag[k..e].replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\""))
}

/// (id, inner xml) of each `<w:TAG w:id="…">…</w:TAG>` except separators.
fn elements_with_id(xml: &str, tag: &str) -> Vec<(String, String)> {
    let mut out = vec![];
    let open = format!("<w:{tag} ");
    let close = format!("</w:{tag}>");
    let mut i = 0;
    while let Some(k) = xml[i..].find(&open) {
        let s = i + k;
        let Some(gt) = xml[s..].find('>').map(|x| s + x) else { break };
        let head = &xml[s..=gt];
        let Some(end) = xml[gt..].find(&close).map(|x| gt + x) else { break };
        let inner = &xml[gt + 1..end];
        i = end + close.len();
        if head.contains("separator") || head.contains("continuationSeparator") || head.contains("continuationNotice") {
            continue;
        }
        if let Some(id) = attr_in(head, "w:id") {
            out.push((id, inner.to_string()));
        }
    }
    out
}

#[derive(Default, Clone)]
struct RState {
    b: bool,
    i: bool,
    u: Option<bool>, // Some(true)=double
    strike: bool,
    smallcaps: bool,
    sup: bool,
    sub: bool,
    font: Option<String>,
    sz: Option<u32>, // half points
    rstyle: Option<String>,
    vanish: bool,
    /// `w:color` (None: automatic)
    color: Option<u32>,
    /// `w:noProof`: spelling and grammar not checked
    noproof: bool,
    /// the attributes the run says something of (also "off")
    said: AttrSet,
    /// `w14:numForm`, `w14:numSpacing`: `[Num Form]`
    forms: (u8, u8),
}

fn attr_of(name: &[u8]) -> Option<&'static str> {
    Some(match name {
        b"b" => "b",
        b"i" => "i",
        b"u" => "u",
        b"strike" | b"dstrike" => "strike",
        b"smallCaps" => "smallCaps",
        b"vertAlign" => "vertAlign",
        b"rFonts" => "rFonts",
        b"sz" => "sz",
        b"vanish" => "vanish",
        b"color" => "color",
        b"noProof" => "noProof",
        b"numForm" => "numForm",
        b"numSpacing" => "numSpacing",
        _ => return None,
    })
}

pub(crate) fn local(n: &[u8]) -> &[u8] {
    match n.iter().position(|&c| c == b':') {
        Some(p) => &n[p + 1..],
        None => n,
    }
}

pub(crate) fn get_attr(e: &quick_xml::events::BytesStart, key: &[u8]) -> Option<String> {
    for a in e.attributes().flatten() {
        if local(a.key.as_ref()) == key {
            return a.unescape_value().ok().map(|v| v.to_string());
        }
    }
    None
}

pub(crate) fn toggle_on(e: &quick_xml::events::BytesStart) -> bool {
    match get_attr(e, b"val").as_deref() {
        Some("0") | Some("false") | Some("off") | Some("none") => false,
        _ => true,
    }
}

/// Convert Word's paragraphs/runs back into a WP code stream.
/// Reading `<w:sectPr>`: a section with two or more columns becomes
/// `[Col Def:Newspaper…][Col On]` … `[Col Off]`.
#[derive(Default)]
struct SectCols {
    inside: bool,
    /// element index where the current section's text starts
    start: usize,
    num: usize,
    space: i32,
    widths: Vec<(i32, i32)>,
    margins: Option<(Option<i32>, Option<i32>)>,
    /// the section ended with the paragraph being read
    ended: Option<bool>,
    /// `w:sep`: a line between the columns (and what the text has now)
    sep: bool,
    sep_on: bool,
    /// this section begins without a page break (`w:type` continuous)
    continuous: bool,
    /// where the `[Col Def]` of the section before this one is
    prev_def: Option<usize>,
    /// what the sections still to come begin with
    starts: std::collections::VecDeque<SectStart>,
    /// what stands behind the first paragraph of the section
    after: Vec<El>,
    /// left and right margin of the section, and those in force in the text
    page: (i32, i32),
    now: (i32, i32),
}

impl SectCols {
    fn open(&mut self) {
        self.inside = true;
        self.num = 1;
        self.space = 600;
        self.widths.clear();
        self.margins = None;
        self.sep = false;
        self.continuous = false;
    }
    fn cols(&mut self, num: Option<String>, space: Option<String>) {
        // (more than there can be: as many as there can be)
        self.num = num.and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(1).min(crate::columns::MAX_COLS as u64) as usize;
        if let Some(sp) = space.and_then(file_wpu) {
            self.space = sp;
        }
    }
    fn col(&mut self, w: Option<String>, space: Option<String>) {
        if self.widths.len() < crate::columns::MAX_COLS {
            self.widths.push((w.and_then(file_wpu).unwrap_or(0), space.and_then(file_wpu).unwrap_or(0)));
        }
    }
    fn margins(&mut self, l: Option<String>, r: Option<String>) {
        let f = |v: Option<String>| v.and_then(file_wpu);
        self.margins = Some((f(l), f(r)));
    }
    /// `</w:sectPr>`: the section ends here (in a paragraph: with it).
    fn close(&mut self, d: &mut Document, in_para: bool) {
        if !self.inside {
            return;
        }
        self.inside = false;
        let (ml, mr) = self.margins.unwrap_or((None, None));
        let left = ml.unwrap_or(d.init.left);
        let right = d.init.page_width - mr.unwrap_or(d.init.right);
        let mut cols = vec![];
        if self.widths.len() >= 2 {
            let mut x = left;
            for (w, sp) in &self.widths {
                cols.push((x, x + w));
                x += w + sp;
            }
        } else if self.num >= 2 {
            cols = crate::columns::even_columns(self.num, self.space, left, right);
        }
        let on = cols.len() >= 2;
        // the columns before a section that begins on the same page are
        // made equally long by Word
        if let Some(El::Code(Code::ColDef { kind, .. })) = self.prev_def.take().filter(|_| self.continuous).and_then(|i| d.els.get_mut(i)) {
            *kind = ColKind::Balanced;
        }
        if on {
            let mut at = self.start.min(d.els.len());
            // the document's first justification code stays first
            if at == 0 && matches!(d.els.first(), Some(El::Code(Code::Just(_)))) {
                at = 1;
            }
            if self.sep != self.sep_on {
                self.sep_on = self.sep;
                d.els.insert(at, El::Code(Code::Fmt(crate::fmt::Fmt::ColBorder(self.sep.then(Default::default)))));
                at += 1;
            }
            d.els.splice(at..at, [El::Code(Code::ColDef { kind: ColKind::Newspaper, cols }), El::Code(Code::ColOn)]);
            self.prev_def = Some(at);
        }
        if in_para {
            self.ended = Some(on);
        } else {
            if on {
                d.els.push(El::Code(Code::ColOff));
            }
            self.start = d.els.len();
        }
    }
    fn set_margins(&mut self, d: &mut Document, m: (i32, i32)) {
        if m != self.now {
            self.now = m;
            d.els.push(El::Code(Code::LRMargin { left: m.0, right: m.1 }));
        }
    }
    /// A paragraph ended: what stands behind the first one of the section
    /// (a header in the first line of a page is that page's), or behind
    /// a page break in it.  `last`: none comes in this section; a short
    /// one has no second page.
    fn behind_first(&mut self, d: &mut Document, last: bool) {
        if self.after.is_empty() {
            return;
        }
        let from = self.start.min(d.els.len());
        let brk = d.els[from..].iter().position(|e| *e == El::Code(Code::HPg)).map(|k| from + k + 1);
        let long = || d.els[from..].iter().filter(|e| matches!(e, El::Ch(_))).count() > 300;
        if from < d.els.len() && (brk.is_some() || !last || long()) {
            let at = brk.unwrap_or(d.els.len());
            d.els.splice(at..at, std::mem::take(&mut self.after));
        }
    }
    /// A new paragraph/table begins: a section that ended with the
    /// previous paragraph is closed.
    fn next_section(&mut self, d: &mut Document) {
        if let Some(on) = self.ended.take() {
            // (the page break ends the line)
            let page = self.starts.front().is_some_and(|s| !s.page.is_empty());
            if page && d.els.last() == Some(&El::Code(Code::HRt)) {
                d.els.pop();
            }
            if on {
                d.els.push(El::Code(Code::ColOff));
            }
            if let Some(s) = self.starts.pop_front() {
                self.behind_first(d, true);
                let new_page = !s.page.is_empty();
                d.els.extend(s.page);
                if new_page {
                    d.els.append(&mut self.after);
                }
                d.els.extend(s.codes);
                self.after.extend(s.after);
                if let Some(m) = s.margins.filter(|m| *m != self.page) {
                    self.page = m;
                    self.set_margins(d, m);
                }
            }
            self.start = d.els.len();
        }
    }
}

pub fn parse_document_xml(xml: &str, styles: Option<&str>) -> Document {
    parse_document_xml_ext(xml, styles, &Default::default(), &Default::default())
}

pub fn parse_document_xml_ext(
    xml: &str,
    styles: Option<&str>,
    notes: &std::collections::HashMap<(bool, String), Vec<El>>,
    comments: &std::collections::HashMap<String, String>,
) -> Document {
    parse_document_xml_full(xml, styles, None, notes, comments, false)
}

/// `with_styles`: turn Word paragraph/character styles into our styles
/// (main text only) and lists from numbering.xml into paragraph numbers.
pub fn parse_document_xml_full(
    xml: &str,
    styles: Option<&str>,
    numbering: Option<&str>,
    notes: &std::collections::HashMap<(bool, String), Vec<El>>,
    comments: &std::collections::HashMap<String, String>,
    with_styles: bool,
) -> Document {
    let wnum = numbering.map(crate::docx_styles::read_numbering).unwrap_or_default();
    parse_document_xml_lists(xml, styles, &wnum, &mut crate::docx_styles::ListState::default(), notes, comments, with_styles, vec![])
}

/// The text of a note, header or footer (`parse_document_xml`) with the
/// lists of numbering.xml; `lists` counts them from one such text to the
/// next, as Word does.
fn parse_nested_xml(xml: &str, styles: Option<&str>, wnum: &crate::docx_styles::WNumbering, lists: &mut crate::docx_styles::ListState) -> Document {
    lists.new_text();
    parse_document_xml_lists(xml, styles, wnum, lists, &Default::default(), &Default::default(), false, vec![])
}

/// `parse_document_xml_full` with the lists read and their state, and
/// what the sections begin with.
fn parse_document_xml_lists(
    xml: &str,
    styles: Option<&str>,
    wnum: &crate::docx_styles::WNumbering,
    lists: &mut crate::docx_styles::ListState,
    notes: &std::collections::HashMap<(bool, String), Vec<El>>,
    comments: &std::collections::HashMap<String, String>,
    with_styles: bool,
    starts: Vec<SectStart>,
) -> Document {
    let mut wstyles = styles.map(crate::docx_styles::read_word_styles).unwrap_or_default();
    // what the default paragraph style ("Normal") gives all text
    let (normal, normal_ind) = wstyles.values().find(|s| s.default && !s.character).map(|s| (s.look(), s.ind)).unwrap_or_default();
    if !with_styles {
        wstyles.clear();
    }
    // (what a DATE field without a picture shows)
    let german = styles.and_then(|s| tags(s, "lang").first().and_then(|t| attr_in(t, "w:val"))).is_some_and(|l| l.to_ascii_lowercase().starts_with("de"));
    let spacings = styles.map(crate::docx_styles::Spacings::read).unwrap_or_default();
    let mut p_style: Option<String> = None;
    let mut num_id: Option<String> = None;
    let mut num_ilvl: u8 = 0;
    let mut para_open: Option<String> = None;
    // justification set by the paragraph style (its off code resets Left)
    let mut style_jc: Option<Justify> = None;
    let mut cstyle_open: Option<String> = None;
    let mut d = Document::new();
    // default font/size from styles.xml
    let mut base_font = d.init.font.clone();
    if let Some(st) = styles {
        let mut r = Reader::from_str(st);
        let mut in_default = false;
        loop {
            match r.read_event() {
                Ok(Event::Start(e)) if local(e.name().as_ref()) == b"rPrDefault" => in_default = true,
                Ok(Event::End(e)) if local(e.name().as_ref()) == b"rPrDefault" => in_default = false,
                Ok(Event::Empty(e)) | Ok(Event::Start(e)) if in_default => match local(e.name().as_ref()) {
                    b"rFonts" => {
                        if let Some(f) = get_attr(&e, b"ascii").or_else(|| get_attr(&e, b"hAnsi")) {
                            base_font.name = f;
                        }
                    }
                    b"sz" => {
                        if let Some(v) = crate::docx_styles::half_points(&e) {
                            base_font.size_cpt = v * 50;
                        }
                    }
                    _ => {}
                },
                Ok(Event::Eof) | Err(_) => break,
                _ => {}
            }
        }
    }
    base_font = normal.font(&base_font);
    d.init.font = base_font.clone();
    // (the spacing most paragraphs have is that of the document)
    d.init.line_spacing = spacings.of(Default::default(), None, None).of(&base_font).0;

    let mut r = Reader::from_str(xml);
    let mut in_rpr = false;
    let mut in_ppr = false;
    let mut in_t = false;
    let mut run = RState::default();
    let mut cur_attrs = AttrSet::default();
    let mut cur_font = base_font.clone();
    let mut para_jc: Option<Justify> = None;
    // where the paragraph begins; its `w:ind w:firstLine`, `w:spacing` and
    // style, the font of its first letter, the style of the table it is in;
    // `[First Ln Ind]`, and `[Ln Spacing]`, `[Ln Height]` and
    // `[Para Spacing]` in effect
    let mut par_at = 0usize;
    let mut par_want = (0i32, crate::docx_styles::Spacing::default());
    let mut par_style: Option<String> = None;
    let mut par_font: Option<FontSpec> = None;
    let mut tbl_style: Option<String> = None;
    let mut par_cur = (0i32, (d.init.line_spacing, None, 100u32));
    // tab stops of the current paragraph (<w:tabs> in its pPr), and the
    // set in effect in the text so far (empty = the document's default)
    let mut para_tabs: Vec<TabStop> = Vec::new();
    let mut cur_tabs: Vec<TabStop> = Vec::new();
    let mut cur_just = d.init.justify;
    let mut first_para = true;
    let mut tbl_def_at: Option<usize> = None;
    let mut pending_ppr_done = false;
    let mut in_body_para = false;
    // w:keepLines → [Block Pro:On] … [Block Pro:Off] around the paragraph
    let mut para_keep = false;
    // w:pBdr / w:shd of the paragraphs: [Para Border] codes
    let mut wpb = crate::borders::WordPara::default();
    // inside the frame paragraph of a drop cap; the paragraph after it
    // continues the same line
    let mut drop_para = false;
    // the [Drop Cap] of the drop cap paragraph being read (where it is,
    // attributes and font before it, text through it), and the
    // [Drop Cap Def] in effect
    let mut drop_state: Option<(usize, AttrSet, FontSpec, bool)> = None;
    let mut drop_opt_cur = crate::fmt::DropOpt::default();
    let mut drop_join = false;
    let mut depth_tbl = 0;
    let mut cell_count = 0;
    // A cell merged across columns (w:gridSpan) is followed by empty cells,
    // so the cells after it stay in their own columns.
    let mut span_pad: usize = 0;
    // lines, shading and options of the table being read (see
    // `fmt_build::apply_table_in`): where we are in its properties, the
    // rows seen so far, the grid column of the current / the next cell
    let mut tin = crate::fmt_build::TableIn::default();
    let mut tctx = TblCtx::None;
    let mut tbl_ind = 0i32;
    let (mut trows, mut tcol, mut tcol_next) = (0usize, 0usize, 0usize);
    // w:tblInd counts from the left margin, which stands at the end of the file
    let margin = |side: &str| {
        let i = xml.find("<w:pgMar")?;
        attr_in(&xml[i..xml[i..].find('>').map(|k| i + k).unwrap_or(xml.len())], side).and_then(file_wpu)
    };
    let left_margin = margin("w:left");
    let mut sect_seen = false;
    // sections with <w:cols> → [Col Def][Col On] … [Col Off]
    let page = (left_margin.unwrap_or(d.init.left), margin("w:right").unwrap_or(d.init.right));
    let mut sect = SectCols { starts: starts.into(), page, now: page, ..Default::default() };
    sect.after = sect.starts.pop_front().map(|s| s.after).unwrap_or_default();
    // `w:ind` of the paragraph, the codes for it in front of its text, and
    // the paragraph margins ([Lft Mar Adj], [Rgt Mar Adj]) in effect
    let mut par_ind = crate::docx_styles::Ind::default();
    let mut par_codes: Vec<El> = vec![];
    let mut ind_done = false;
    let mut adj = (0i32, 0i32);
    let mut text_seen = false;
    let page_w = xml.find("<w:pgSz").and_then(|i| attr_in(&xml[i..xml[i..].find('>').map_or(xml.len(), |k| i + k)], "w:w")).and_then(file_wpu).unwrap_or(d.init.page_width);
    // the indents of a paragraph as codes: `num` its list and level, `j`
    // its justification; the codes in front of its text come back
    let marks = xml.contains("\"_bsw");
    let mut indents = |d: &mut Document, sect: &mut SectCols, ind: crate::docx_styles::Ind, num: Option<(&str, u8)>, j: Option<Justify>, tabs: &[TabStop], in_table: bool, text_seen: bool, rest: &str| -> (i32, Vec<El>) {
        let page = sect.page;
        let now = (sect.now.0 - page.0, sect.now.1 - page.1);
        let own = if marks && num.is_none() { marked_indent(rest.split("</w:p>").next().filter(|p| mark_leads(p)).unwrap_or(""), ind) } else { None };
        let mut p = match num {
            _ if own.is_some() => own.unwrap_or_default(),
            // (the list indents its items; what we write there without a
            // first line is margins that are moved)
            Some((id, l)) => {
                let own = ind.left.is_some() && ind.first.is_none() && ind.left != wnum.level_left(id, l as usize);
                if own { par_indent(ind, &|_| 1_000_000, now) } else { ParIndent::default() }
            }
            None if matches!(j, Some(Justify::Center | Justify::Right)) => par_indent(ind, &|_| 1_000_000, now),
            None => {
                let ts = word_tabs(tabs, &d.init.tabs);
                par_indent(ind, &|n| indent_stop(&ts, page.0, n), now)
            }
        };
        if in_table {
            return (0, if p.moved == (0, 0) && p.first == 0 { p.codes } else { vec![] });
        }
        let mut to = (page.0 + p.moved.0, page.1 + p.moved.1);
        if to.0 < 0 || to.1 < 0 || page_w - to.0 - to.1 < 600 {
            to = page;
            p.moved = (0, 0);
        }
        // (margins in front of all text are those of the page, of its
        // headers too: there the paragraph's own)
        let own = if with_styles && !text_seen || p.moved == adj && sect.now == page { p.moved } else { (0, 0) };
        if own.0 != adj.0 {
            d.els.push(El::Code(Code::Fmt(crate::fmt::Fmt::ParaLeft(own.0))));
        }
        if own.1 != adj.1 {
            d.els.push(El::Code(Code::Fmt(crate::fmt::Fmt::ParaRight(own.1))));
        }
        adj = own;
        sect.set_margins(d, if own == (0, 0) { to } else { page });
        (p.first, p.codes)
    };
    // field codes (HYPERLINK fields): instruction text being collected and,
    // per open field, whether it produced a [Link]
    let mut in_instr = false;
    let mut instr = String::new();
    // (… as pieces with the attributes of their runs: an overstrike)
    let mut instr_runs: Vec<(String, AttrSet)> = vec![];
    let mut fld_links: Vec<bool> = vec![];
    // per open field, whether it is a POSTNET bar code (its result text is skipped)
    let mut fld_bars: Vec<bool> = vec![];

    // our style name for a Word style id (registering the definition)
    let use_style = |d: &mut Document, id: &str, character: bool, base: &FontSpec| -> Option<String> {
        let ws = wstyles.get(id)?;
        if ws.character != character || !crate::docx_styles::importable(id, ws) {
            return None;
        }
        let mut def = crate::docx_styles::style_def(ws, base);
        // a linked character style ("Heading 1 Char") is the same style
        if character {
            if let Some(b) = def.name.strip_suffix(" Char") {
                def.name = b.to_string();
            }
        }
        let name = def.name.clone();
        if !d.styles.iter().any(|s| s.name == name) {
            // Based On: the chain of Word styles it stands on comes along
            let mut chain = vec![(ws, def)];
            while let Some(b) = chain.last().and_then(|(w, _)| w.base.as_ref()).and_then(|b| wstyles.get(b)) {
                let bd = crate::docx_styles::style_def(b, base);
                let bn = bd.name.strip_suffix(" Char").filter(|_| character).unwrap_or(&bd.name).to_string();
                if chain.len() > 32 || chain.iter().any(|(_, x)| x.name == bn) {
                    break;
                }
                chain.last_mut().unwrap().1.based = bn.clone();
                chain.push((b, StyleDef { name: bn, ..bd }));
            }
            // w:next of a paragraph style: what Enter goes on with
            if let Some(nx) = ws.next_id().and_then(|n| wstyles.get(n)).filter(|n| !n.character) {
                let nn = crate::docx_styles::style_name(nx);
                let first = &mut chain[0].1;
                if first.kind == StyleKind::Paragraph {
                    if nn == first.name {
                        first.enter = EnterAction::OffOn;
                    } else if d.styles.iter().any(|s| s.name == nn) {
                        first.link = nn;
                    }
                }
            }
            for (_, x) in chain {
                if !d.styles.iter().any(|s| s.name == x.name) {
                    d.styles.push(x);
                }
            }
        }
        Some(name)
    };
    // what the open paragraph and character style give the text; the codes
    // of a style change what is in force at its place
    let looks = std::cell::RefCell::new([crate::docx_styles::Look::default(), crate::docx_styles::Look::default()]);
    let enter = |d: &mut Document, k: usize, name: &str, id: &str, cur: &mut AttrSet, font: &mut FontSpec, base: &FontSpec| {
        let l = wstyles.get(id).map(|w| w.look()).unwrap_or_default();
        // (what the text has already ends, for the end of the style ends it)
        for a in AttrSet(cur.0 & l.attrs.0 & !looks.borrow()[0].attrs.0).iter() {
            d.els.push(El::Code(Code::AttrOff(a)));
        }
        d.els.push(El::Code(Code::StyleOn(name.to_string())));
        cur.0 |= l.attrs.0;
        let f = l.font(base);
        if f != *base {
            *font = f;
        }
        looks.borrow_mut()[k] = l;
    };
    let leave = |k: usize, cur: &mut AttrSet, font: &mut FontSpec, base: &FontSpec| {
        let l = std::mem::take(&mut looks.borrow_mut()[k]);
        cur.0 &= !l.attrs.0;
        if l.font(base) != *base {
            *font = base.clone();
        }
    };
    // (`want`: our name of the style and its id in Word)
    let sync_cstyle = |d: &mut Document, open: &mut Option<String>, want: Option<(String, String)>, cur: &mut AttrSet, font: &mut FontSpec, base: &FontSpec| {
        if *open != want.as_ref().map(|w| w.0.clone()) {
            if let Some(o) = open.take() {
                d.els.push(El::Code(Code::StyleOff(o)));
                leave(1, cur, font, base);
            }
            if let Some((w, id)) = want {
                enter(d, 1, &w, &id, cur, font, base);
                *open = Some(w);
            }
        }
    };
    // print colour: a [Color] code wherever the runs' w:color changes
    let cur_color = std::cell::Cell::new(0u32);
    // not checked (w:noProof): a [Speller/Grammatik:Off] code where it begins, :On where it ends
    let cur_noproof = std::cell::Cell::new(false);
    // number forms: a [Num Form] code wherever they change
    let cur_forms = std::cell::Cell::new((0u8, 0u8));
    let set_run_attrs = |d: &mut Document, cur: &mut AttrSet, cur_font: &mut FontSpec, rs: &RState, base: &FontSpec| {
        let color = rs.color.unwrap_or(0);
        if color != cur_color.get() {
            let (r, g, b) = crate::pcolor::from_rgb(color);
            d.els.push(El::Code(Code::Fmt(crate::fmt::Fmt::Color(r, g, b))));
            cur_color.set(color);
        }
        if rs.forms != cur_forms.get() {
            d.els.push(El::Code(Code::Fmt(crate::fmt::Fmt::NumForm { figures: rs.forms.0, width: rs.forms.1 })));
            cur_forms.set(rs.forms);
        }
        if rs.noproof != cur_noproof.get() {
            d.els.push(El::Code(crate::wtools::proof(rs.noproof)));
            cur_noproof.set(rs.noproof);
        }
        let mut want = AttrSet::default();
        want.set(Attr::Bold, rs.b);
        want.set(Attr::Italic, rs.i);
        want.set(Attr::Underline, rs.u == Some(false));
        want.set(Attr::DblUnderline, rs.u == Some(true));
        want.set(Attr::Strikeout, rs.strike);
        want.set(Attr::SmallCaps, rs.smallcaps);
        want.set(Attr::Superscript, rs.sup);
        want.set(Attr::Subscript, rs.sub);
        // what the run does not speak of is as its styles have it; a
        // switch (bold, small capitals …) that both the paragraph and the
        // character style set is off
        let looks = looks.borrow();
        let [p, c] = &*looks;
        let p_has = p.attrs.0 | normal.attrs.0 & !p.said.0;
        let switches = Attr::Bold.bit() | Attr::Italic.bit() | Attr::SmallCaps.bit() | Attr::Strikeout.bit();
        let styled = (p_has ^ c.attrs.0) & switches | (p_has & !c.said.0 | c.attrs.0) & !switches;
        want.0 |= styled & !rs.said.0;
        want.set(Attr::Hidden, rs.vanish);
        let font = c.font(&p.font(base));
        let font = FontSpec { name: rs.font.clone().unwrap_or(font.name), size_cpt: rs.sz.map_or(font.size_cpt, |s| s * 50) };
        // close attrs no longer wanted (in reverse order), then open new
        for a in Attr::ALL.iter().rev() {
            if cur.has(*a) && !want.has(*a) {
                d.els.push(El::Code(Code::AttrOff(*a)));
                cur.set(*a, false);
            }
        }
        if font != *cur_font {
            d.els.push(El::Code(Code::Font(font.clone())));
            *cur_font = font;
        }
        for a in Attr::ALL {
            if !cur.has(a) && want.has(a) {
                d.els.push(El::Code(Code::AttrOn(a)));
                cur.set(a, true);
            }
        }
    };

    loop {
        let ev = r.read_event();
        match ev {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                let is_empty = matches!(ev, Ok(Event::Empty(_)));
                let name = local(e.name().as_ref()).to_vec();
                match name.as_slice() {
                    b"p" => {
                        // (a drop cap's frame paragraph belongs to the next one)
                        if !first_para && !std::mem::take(&mut drop_join) {
                            // close attributes at paragraph end like WP would carry? keep running
                            d.els.push(El::Code(Code::HRt));
                        }
                        if depth_tbl == 0 && sect.ended.is_none() {
                            sect.behind_first(&mut d, false);
                        }
                        sect.next_section(&mut d);
                        first_para = false;
                        para_jc = None;
                        par_at = d.els.len();
                        par_want = Default::default();
                        (par_style, par_font) = (None, None);
                        para_tabs.clear();
                        par_ind = Default::default();
                        par_codes.clear();
                        ind_done = false;
                        p_style = None;
                        style_jc = None;
                        num_id = None;
                        num_ilvl = 0;
                        pending_ppr_done = false;
                        in_body_para = !is_empty;
                        wpb.start();
                        if is_empty && depth_tbl == 0 {
                            wpb.close(&mut d);
                        }
                        if is_empty {
                            // empty paragraph
                        }
                    }
                    b"pPr" if !is_empty => in_ppr = true,
                    b"pBdr" if in_ppr && depth_tbl == 0 && !is_empty => wpb.in_bdr = true,
                    b"top" | b"left" | b"bottom" | b"right" if wpb.in_bdr => {
                        let sz = get_attr(e, b"sz").and_then(|v| v.parse().ok()).unwrap_or(4);
                        let shadow = get_attr(e, b"shadow").is_some_and(|v| v != "0" && v != "false");
                        wpb.side_pen(&name, crate::linefill::docx_pen(&get_attr(e, b"val").unwrap_or_default(), sz, &get_attr(e, b"color").unwrap_or_default()), shadow);
                    }
                    b"rPr" if in_ppr && !is_empty => wpb.in_mark = true,
                    b"shd" if in_ppr && depth_tbl == 0 && !wpb.in_mark => {
                        let val = get_attr(e, b"val").unwrap_or_default();
                        let fill = get_attr(e, b"fill").and_then(|f| if f == "auto" { None } else { crate::fmt_build::gray_of_hex(&f) });
                        let _ = fill;
                        // (linefill.rs: shades, colours and Word's patterns)
                        wpb.shade_fill(crate::linefill::docx_shd_fill(&val, &get_attr(e, b"color").unwrap_or_default(), &get_attr(e, b"fill").unwrap_or_default()));
                    }
                    b"framePr" if in_ppr && depth_tbl == 0 => {
                        // Word's drop cap: a framed paragraph holding the letter
                        if let Some(kind) = get_attr(e, b"dropCap").filter(|k| k == "drop" || k == "margin") {
                            let lines = get_attr(e, b"lines").and_then(|v| v.parse::<u8>().ok()).unwrap_or(3).clamp(2, 9);
                            drop_state = Some((d.els.len(), cur_attrs, cur_font.clone(), get_attr(e, b"wrap").is_some_and(|w| w == "through" || w == "none")));
                            d.els.push(El::Code(Code::Fmt(crate::fmt::Fmt::DropCap { lines, margin: kind == "margin" })));
                            drop_para = true;
                            pending_ppr_done = true;
                        }
                    }
                    b"pStyle" if in_ppr => {
                        p_style = get_attr(e, b"val");
                        par_style = p_style.clone();
                    }
                    b"numId" if in_ppr => num_id = get_attr(e, b"val"),
                    b"ilvl" if in_ppr => num_ilvl = get_attr(e, b"val").and_then(|v| v.parse().ok()).unwrap_or(0),
                    b"rStyle" if in_rpr => run.rstyle = get_attr(e, b"val"),
                    b"keepLines" if in_ppr && depth_tbl == 0 && toggle_on(e) => {
                        if !para_keep {
                            para_keep = true;
                            d.els.push(El::Code(Code::Fmt(crate::fmt::Fmt::BlockPro(true))));
                        }
                    }
                    b"tblPr" if depth_tbl == 1 && !is_empty => tctx = TblCtx::TblPr,
                    b"tcPr" if depth_tbl == 1 && !is_empty => tctx = TblCtx::TcPr,
                    b"tblBorders" if tctx == TblCtx::TblPr && !is_empty => tctx = TblCtx::TblBorders,
                    b"tblCellMar" if tctx == TblCtx::TblPr && !is_empty => tctx = TblCtx::TblCellMar,
                    b"tcBorders" if tctx == TblCtx::TcPr && !is_empty => tctx = TblCtx::TcBorders,
                    b"top" | b"left" | b"start" | b"bottom" | b"right" | b"end" | b"insideH" | b"insideV"
                        if matches!(tctx, TblCtx::TblBorders | TblCtx::TcBorders | TblCtx::TblCellMar) =>
                    {
                        // our order of sides: left, right, top, bottom (+ inside horizontal, vertical)
                        let side = match name.as_slice() {
                            b"left" | b"start" => 0,
                            b"right" | b"end" => 1,
                            b"top" => 2,
                            b"bottom" => 3,
                            b"insideH" => 4,
                            _ => 5,
                        };
                        let num = |k: &[u8]| get_attr(e, k).and_then(|v| v.parse::<i32>().ok());
                        if tctx == TblCtx::TblCellMar {
                            if side < 4 && get_attr(e, b"type").as_deref().unwrap_or("dxa") == "dxa" {
                                tin.pad[side] = get_attr(e, b"w").and_then(file_wpu);
                            }
                        } else if let Some(val) = get_attr(e, b"val") {
                            let l = border_style(&val, num(b"sz").unwrap_or(4));
                            if tctx == TblCtx::TblBorders {
                                tin.frame[side] = Some(l);
                            } else if side < 4 && trows > 0 {
                                tin.cell(trows - 1, tcol).lines[side] = Some(l);
                            }
                        }
                    }
                    b"shd" if tctx == TblCtx::TcPr && trows > 0 => {
                        // a fill colour, or a pattern of black on white ("pct25")
                        let val = get_attr(e, b"val").unwrap_or_default();
                        let fill = get_attr(e, b"fill").and_then(|f| if f == "auto" { None } else { Some(crate::fmt_build::gray_of_hex(&f)) });
                        let gray = match val.strip_prefix("pct").and_then(|n| n.parse::<u8>().ok()) {
                            Some(n) if !matches!(fill, Some(Some(_))) => Some(n.min(100)).filter(|n| *n > 0),
                            _ if val == "solid" => get_attr(e, b"color").map_or(Some(100), |c| if c == "auto" { Some(100) } else { crate::fmt_build::gray_of_hex(&c) }),
                            _ => fill.flatten(),
                        };
                        tin.cell(trows - 1, tcol).fill = gray;
                    }
                    b"jc" if tctx == TblCtx::TblPr => match get_attr(e, b"val").as_deref() {
                        Some("center") => tin.pos = Some(TblPos::Center),
                        Some("right") | Some("end") => tin.pos = Some(TblPos::Right),
                        _ => {}
                    },
                    b"tblW" if tctx == TblCtx::TblPr => {
                        // as wide as the text: 5000 fiftieths of a percent, or "100%"
                        let w = get_attr(e, b"w").unwrap_or_default();
                        if get_attr(e, b"type").as_deref() == Some("pct") && (w == "5000" || w == "100%") {
                            tin.pos = Some(TblPos::Full);
                        }
                    }
                    b"tblInd" if tctx == TblCtx::TblPr => {
                        if get_attr(e, b"type").as_deref().unwrap_or("dxa") == "dxa" {
                            tbl_ind = get_attr(e, b"w").and_then(|v| v.parse::<i32>().ok()).filter(|v| v.abs() <= 31680).unwrap_or(0);
                        }
                    }
                    b"trHeight" if depth_tbl == 1 && trows > 0 => {
                        // (only an exact height is a fixed one)
                        if let (Some("exact"), Some(h)) = (get_attr(e, b"hRule").as_deref(), get_attr(e, b"val").and_then(file_wpu)) {
                            tin.rows.entry(trows - 1).or_default().height = Some(h.max(60));
                        }
                    }
                    b"noWrap" if tctx == TblCtx::TcPr && trows > 0 && toggle_on(e) => tin.rows.entry(trows - 1).or_default().single = true,
                    b"tblHeader" if depth_tbl == 1 && trows > 0 && toggle_on(e) => {
                        // only rows at the top of the table can be header rows
                        if tin.header_rows == trows - 1 {
                            tin.header_rows = trows;
                        }
                    }
                    b"jc" if in_ppr => {
                        para_jc = match get_attr(e, b"val").as_deref() {
                            Some("center") => Some(Justify::Center),
                            Some("right") | Some("end") => Some(Justify::Right),
                            Some("both") => Some(Justify::Full),
                            Some("distribute") => Some(Justify::FullAll),
                            _ => Some(Justify::Left),
                        };
                    }
                    b"ind" if in_ppr && !wpb.in_mark => par_ind = crate::docx_styles::Ind::read(e),
                    b"spacing" | b"contextualSpacing" if in_ppr && !wpb.in_mark => par_want.1.read(e),
                    b"tblStyle" if depth_tbl == 1 => tbl_style = get_attr(e, b"val"),
                    b"r" if !is_empty => {
                        run = RState::default();
                        // (a paragraph without properties)
                        if !ind_done && in_body_para && !drop_para {
                            ind_done = true;
                            (par_want.0, par_codes) = indents(&mut d, &mut sect, normal_ind, None, None, &[], depth_tbl > 0, text_seen, "");
                        }
                        if !pending_ppr_done {
                            pending_ppr_done = true;
                            if para_tabs != cur_tabs {
                                let ts = if para_tabs.is_empty() {
                                    d.init.tabs.clone()
                                } else {
                                    word_tabs(&para_tabs, &d.init.tabs)
                                };
                                d.els.push(El::Code(Code::TabSet(ts)));
                                cur_tabs = para_tabs.clone();
                            }
                            let j = para_jc.unwrap_or(Justify::Left);
                            if style_jc.is_some() && (para_jc.is_none() || para_jc == style_jc) {
                                // the style sets it; its [Style Off] restores Left
                                cur_just = Justify::Left;
                            } else if j != cur_just {
                                d.els.push(El::Code(Code::Just(j)));
                                cur_just = j;
                            }
                            d.els.append(&mut par_codes);
                        }
                    }
                    b"rPr" if !is_empty && !in_ppr => in_rpr = true,
                    n if in_rpr && attr_of(n).is_some() => match attr_of(n).unwrap() {
                        "b" => {
                            run.b = toggle_on(e);
                            run.said.set(Attr::Bold, true);
                        }
                        "i" => {
                            run.i = toggle_on(e);
                            run.said.set(Attr::Italic, true);
                        }
                        "u" => {
                            run.said.0 |= Attr::Underline.bit() | Attr::DblUnderline.bit();
                            run.u = match get_attr(e, b"val").as_deref() {
                                Some("none") | Some("0") => None,
                                Some("double") => Some(true),
                                _ => Some(false),
                            }
                        }
                        "strike" => {
                            run.strike = toggle_on(e);
                            run.said.set(Attr::Strikeout, true);
                        }
                        "smallCaps" => {
                            run.smallcaps = toggle_on(e);
                            run.said.set(Attr::SmallCaps, true);
                        }
                        "vertAlign" => {
                            run.said.0 |= Attr::Superscript.bit() | Attr::Subscript.bit();
                            match get_attr(e, b"val").as_deref() {
                                Some("superscript") => run.sup = true,
                                Some("subscript") => run.sub = true,
                                _ => {}
                            }
                        }
                        "rFonts" => run.font = get_attr(e, b"ascii").or_else(|| get_attr(e, b"hAnsi")),
                        // (the size of a drop cap comes from its [Drop Cap] code)
                        "sz" if !drop_para => run.sz = crate::docx_styles::half_points(e),
                        "vanish" => run.vanish = toggle_on(e),
                        "noProof" => run.noproof = toggle_on(e),
                        "numForm" => run.forms.0 = ["lining", "oldStyle"].iter().position(|x| get_attr(e, b"val").as_deref() == Some(*x)).map_or(0, |k| k as u8 + 1),
                        "numSpacing" => run.forms.1 = ["proportional", "tabular"].iter().position(|x| get_attr(e, b"val").as_deref() == Some(*x)).map_or(0, |k| k as u8 + 1),
                        // (not the gray our own watermark text is written in)
                        "color" => {
                            run.color = get_attr(e, b"val").and_then(|v| u32::from_str_radix(&v, 16).ok().filter(|_| v.len() == 6)).filter(|c| *c != crate::page::WATERMARK_GRAY as u32 * 0x010101)
                        }
                        _ => {}
                    },
                    b"t" if !is_empty => {
                        in_t = true;
                        let want = run.rstyle.clone().and_then(|id| use_style(&mut d, &id, true, &base_font).map(|n| (n, id)));
                        sync_cstyle(&mut d, &mut cstyle_open, want, &mut cur_attrs, &mut cur_font, &base_font);
                        set_run_attrs(&mut d, &mut cur_attrs, &mut cur_font, &run, &base_font);
                    }
                    b"tab" if in_ppr => {
                        // a tab stop (position relative to the paragraph's left edge)
                        let pos = get_attr(e, b"pos").and_then(file_wpu);
                        let kind = match get_attr(e, b"val").as_deref() {
                            Some("center") => Some(TabKind::Center),
                            Some("right") | Some("end") => Some(TabKind::Right),
                            Some("decimal") => Some(TabKind::Decimal),
                            Some("left") | Some("start") | None => Some(TabKind::Left),
                            _ => None, // clear, bar, num
                        };
                        if let (Some(pos), Some(kind)) = (pos, kind) {
                            if pos > 0 && para_tabs.len() < 64 {
                                let dot_leader = matches!(get_attr(e, b"leader").as_deref(), Some("dot") | Some("middleDot"));
                                para_tabs.push(TabStop { pos, kind, dot_leader });
                            }
                        }
                    }
                    b"tab" if !in_ppr => {
                        set_run_attrs(&mut d, &mut cur_attrs, &mut cur_font, &run, &base_font);
                        d.els.push(El::Code(Code::Tab));
                    }
                    b"sectPr" if !is_empty => sect.open(),
                    b"cols" if sect.inside => {
                        sect.sep = get_attr(e, b"sep").is_some_and(|v| v == "1" || v == "true" || v == "on");
                        sect.cols(get_attr(e, b"num"), get_attr(e, b"space"))
                    }
                    b"type" if sect.inside => sect.continuous = get_attr(e, b"val").as_deref() == Some("continuous"),
                    b"col" if sect.inside => sect.col(get_attr(e, b"w"), get_attr(e, b"space")),
                    b"pgMar" if sect.inside && sect_seen => sect.margins(get_attr(e, b"left"), get_attr(e, b"right")),
                    b"br" => {
                        match get_attr(e, b"type").as_deref() {
                            Some("page") | Some("column") => {
                                // HRt already pending at para end; turn into HPg
                                d.els.push(El::Code(Code::HPg));
                            }
                            _ => d.els.push(El::Code(Code::HRt)),
                        }
                    }
                    b"noBreakHyphen" => d.els.push(El::Code(Code::HardHyphen)),
                    b"hyperlink" if !is_empty => {
                        // (a paragraph without properties)
                        if !ind_done && in_body_para && !drop_para {
                            ind_done = true;
                            (par_want.0, par_codes) = indents(&mut d, &mut sect, normal_ind, None, None, &[], depth_tbl > 0, text_seen, "");
                        }
                        if !pending_ppr_done {
                            pending_ppr_done = true;
                            if para_tabs != cur_tabs {
                                let ts = if para_tabs.is_empty() {
                                    d.init.tabs.clone()
                                } else {
                                    word_tabs(&para_tabs, &d.init.tabs)
                                };
                                d.els.push(El::Code(Code::TabSet(ts)));
                                cur_tabs = para_tabs.clone();
                            }
                            let j = para_jc.unwrap_or(Justify::Left);
                            if j != cur_just {
                                d.els.push(El::Code(Code::Just(j)));
                                cur_just = j;
                            }
                            d.els.append(&mut par_codes);
                        }
                        let target = match get_attr(e, b"anchor") {
                            Some(a) if get_attr(e, b"id").is_none() => format!("#{a}"),
                            _ => format!("\u{0}rid:{}", get_attr(e, b"id").unwrap_or_default()),
                        };
                        d.els.push(El::Code(Code::Link(target)));
                    }
                    b"bookmarkStart" => {
                        // (a paragraph without properties)
                        if !ind_done && in_body_para && !drop_para {
                            ind_done = true;
                            (par_want.0, par_codes) = indents(&mut d, &mut sect, normal_ind, None, None, &[], depth_tbl > 0, text_seen, "");
                        }
                        if !pending_ppr_done {
                            pending_ppr_done = true;
                            if para_tabs != cur_tabs {
                                let ts = if para_tabs.is_empty() {
                                    d.init.tabs.clone()
                                } else {
                                    word_tabs(&para_tabs, &d.init.tabs)
                                };
                                d.els.push(El::Code(Code::TabSet(ts)));
                                cur_tabs = para_tabs.clone();
                            }
                            let j = para_jc.unwrap_or(Justify::Left);
                            if j != cur_just {
                                d.els.push(El::Code(Code::Just(j)));
                                cur_just = j;
                            }
                            d.els.append(&mut par_codes);
                        }
                        if let Some(n) = get_attr(e, b"name").filter(|n| n != "_GoBack") {
                            // WP cross-reference targets were written as WPT_name
                            if let Some(t) = n.strip_prefix("WPT_") {
                                d.els.push(El::Code(Code::Mark(Mark::Target { name: t.to_string() })));
                            } else if !n.starts_with('_') {
                                d.els.push(El::Code(Code::Bookmark(n)));
                            }
                        }
                    }
                    b"fldSimple" if !is_empty => {
                        // (a paragraph without properties)
                        if !ind_done && in_body_para && !drop_para {
                            ind_done = true;
                            (par_want.0, par_codes) = indents(&mut d, &mut sect, normal_ind, None, None, &[], depth_tbl > 0, text_seen, "");
                        }
                        if !pending_ppr_done {
                            pending_ppr_done = true;
                            if para_tabs != cur_tabs {
                                let ts = if para_tabs.is_empty() {
                                    d.init.tabs.clone()
                                } else {
                                    word_tabs(&para_tabs, &d.init.tabs)
                                };
                                d.els.push(El::Code(Code::TabSet(ts)));
                                cur_tabs = para_tabs.clone();
                            }
                            let j = para_jc.unwrap_or(Justify::Left);
                            if j != cur_just {
                                d.els.push(El::Code(Code::Just(j)));
                                cur_just = j;
                            }
                            d.els.append(&mut par_codes);
                        }
                        let url = get_attr(e, b"instr").as_deref().and_then(hyperlink_instr);
                        fld_links.push(url.is_some());
                        if let Some(u) = url {
                            d.els.push(El::Code(Code::Link(u)));
                        }
                        let bar = get_attr(e, b"instr").as_deref().and_then(field_fmt);
                        let date = get_attr(e, b"instr").as_deref().and_then(|i| crate::datefmt51::from_word_in(i, german));
                        fld_bars.push(bar.is_some() || date.is_some());
                        if let Some(f) = date {
                            d.els.push(El::Code(Code::DateCode(f)));
                        }
                        if let Some(b) = bar {
                            d.els.push(El::Code(Code::Fmt(b)));
                        }
                    }
                    b"instrText" if !is_empty => in_instr = true,
                    b"fldChar" => match get_attr(e, b"fldCharType").as_deref() {
                        Some("begin") => {
                            instr.clear();
                            instr_runs.clear();
                            fld_links.push(false);
                            fld_bars.push(false);
                        }
                        Some("separate") => {
                            if let Some(u) = hyperlink_instr(&instr) {
                                if let Some(top) = fld_links.last_mut() {
                                    *top = true;
                                    d.els.push(El::Code(Code::Link(u)));
                                }
                            }
                            if let (Some(f), Some(top)) = (crate::datefmt51::from_word_in(&instr, german), fld_bars.last_mut()) {
                                *top = true;
                                set_run_attrs(&mut d, &mut cur_attrs, &mut cur_font, &run, &base_font);
                                d.els.push(El::Code(Code::DateCode(f)));
                            }
                            if let (Some(b), Some(top)) = (field_code(&instr, &instr_runs, rstate_attrs(&run)), fld_bars.last_mut()) {
                                *top = true;
                                if matches!(b, crate::fmt::Fmt::Ovrstk(_)) {
                                    set_run_attrs(&mut d, &mut cur_attrs, &mut cur_font, &run, &base_font);
                                }
                                d.els.push(El::Code(Code::Fmt(b)));
                            }
                            instr.clear();
                            instr_runs.clear();
                        }
                        Some("end") => {
                            if fld_links.pop() == Some(true) {
                                d.els.push(El::Code(Code::LinkEnd));
                            }
                            // (a bar code field without a result)
                            if fld_bars.pop() == Some(false) {
                                // (nor a date: programs that leave it to Word to work it out)
                                if let Some(f) = crate::datefmt51::from_word_in(&instr, german) {
                                    set_run_attrs(&mut d, &mut cur_attrs, &mut cur_font, &run, &base_font);
                                    d.els.push(El::Code(Code::DateCode(f)));
                                }
                                if let Some(b) = field_code(&instr, &instr_runs, rstate_attrs(&run)) {
                                    if matches!(b, crate::fmt::Fmt::Ovrstk(_)) {
                                        set_run_attrs(&mut d, &mut cur_attrs, &mut cur_font, &run, &base_font);
                                    }
                                    d.els.push(El::Code(Code::Fmt(b)));
                                }
                                // (a field inside another one's instruction is not looked at twice)
                                instr.clear();
                                instr_runs.clear();
                            }
                        }
                        _ => {}
                    },
                    b"ins" | b"del" if !in_rpr && !in_ppr && !is_empty => {
                        let del = name.as_slice() == b"del";
                        let author = get_attr(e, b"author").unwrap_or_default();
                        let date = get_attr(e, b"date").unwrap_or_default();
                        d.els.push(El::Code(Code::RevOn { del, author, date }));
                    }
                    b"delText" if !is_empty => {
                        in_t = true;
                        set_run_attrs(&mut d, &mut cur_attrs, &mut cur_font, &run, &base_font);
                    }
                    b"footnoteReference" | b"endnoteReference" => {
                        let foot = name.as_slice() == b"footnoteReference";
                        if let Some(id) = get_attr(e, b"id") {
                            let els = notes.get(&(foot, id)).cloned().unwrap_or_default();
                            d.els.push(El::Code(Code::Note { kind: if foot { NoteKind::Foot } else { NoteKind::End }, els }));
                        }
                    }
                    b"softHyphen" => d.els.push(El::Code(Code::SoftHyphen)),
                    // the number in the text of a note
                    b"footnoteRef" | b"endnoteRef" => {
                        set_run_attrs(&mut d, &mut cur_attrs, &mut cur_font, &run, &base_font);
                        d.els.push(crate::notes::num_code());
                    }
                    b"commentReference" => {
                        if let Some(t) = get_attr(e, b"id").and_then(|id| comments.get(&id)) {
                            d.els.push(El::Code(Code::Comment(t.clone())));
                        }
                    }
                    b"ptab" => {
                        set_run_attrs(&mut d, &mut cur_attrs, &mut cur_font, &run, &base_font);
                        match get_attr(e, b"alignment").as_deref() {
                            Some("center") => d.els.push(El::Code(Code::Center)),
                            Some("left") => d.els.push(El::Code(Code::Tab)),
                            _ if get_attr(e, b"leader").as_deref() == Some("dot") => d.els.push(El::Code(Code::FlushRightDot)),
                            _ => d.els.push(El::Code(Code::FlushRight)),
                        }
                    }
                    b"wp51box" => {
                        if let Some(c) = get_attr(e, b"s").and_then(|s| stream::str_to_code(&s)) {
                            d.els.push(El::Code(c));
                        }
                    }
                    b"sym" => {
                        if let Some(c) = get_attr(e, b"char").and_then(|h| u32::from_str_radix(&h, 16).ok()) {
                            let c = if (0xF000..=0xF0FF).contains(&c) { c - 0xF000 } else { c };
                            if let Some(ch) = char::from_u32(c) {
                                d.els.push(El::Ch(ch));
                            }
                        }
                    }
                    b"tbl" => {
                        depth_tbl += 1;
                        if depth_tbl == 1 {
                            // (attributes end with the paragraph in front,
                            // not in the first cell with text)
                            let end = d.els.len() - usize::from(matches!(d.els.last(), Some(El::Code(Code::HRt))));
                            let open: Vec<El> = Attr::ALL.iter().rev().filter(|a| cur_attrs.has(**a)).map(|a| El::Code(Code::AttrOff(*a))).collect();
                            cur_attrs.0 &= AttrSet::FORMS;
                            d.els.splice(end..end, open);
                            // a table starts on its own line in WP
                            if !first_para && !matches!(d.els.last(), Some(El::Code(Code::HRt)) | None) {
                                d.els.push(El::Code(Code::HRt));
                            }
                            sect.next_section(&mut d);
                            tbl_def_at = Some(d.els.len());
                            d.els.push(El::Code(Code::TblDef { cols: vec![] }));
                            tin = Default::default();
                            trows = 0;
                        }
                    }
                    b"gridCol" if depth_tbl == 1 => {
                        if let (Some(at), Some(w)) = (tbl_def_at, get_attr(e, b"w").and_then(file_wpu)) {
                            if let El::Code(Code::TblDef { cols }) = &mut d.els[at] {
                                cols.push(w);
                            }
                        }
                    }
                    b"gridSpan" if depth_tbl == 1 => {
                        let n = get_attr(e, b"val").and_then(|v| v.parse::<usize>().ok()).unwrap_or(1).clamp(1, 64);
                        span_pad = n - 1;
                        tcol_next = tcol + n;
                        if n > 1 && matches!(d.els.last(), Some(El::Code(Code::Cell))) {
                            d.els.push(El::Code(Code::Join { cols: n as u8, rows: 1 }));
                        }
                    }
                    // joined down: "restart" starts it; the cells below
                    // continue it (marked with a 0×0 [Join] until the table
                    // is complete, see `fix_vmerge`)
                    b"vMerge" if depth_tbl == 1 => {
                        let restart = get_attr(e, b"val").as_deref() == Some("restart");
                        let has = matches!(d.els.last(), Some(El::Code(Code::Join { .. })));
                        if restart {
                            if !has {
                                d.els.push(El::Code(Code::Join { cols: 1, rows: 1 }));
                            }
                        } else {
                            if has {
                                d.els.pop();
                            }
                            d.els.push(El::Code(Code::Join { cols: 0, rows: 0 }));
                        }
                    }
                    b"tc" => {
                        if depth_tbl == 1 {
                            tcol = tcol_next;
                            tcol_next += 1;
                            for _ in 0..std::mem::take(&mut span_pad) {
                                d.els.push(El::Code(Code::Cell));
                            }
                            d.els.push(El::Code(Code::Cell));
                            first_para = true;
                        } else {
                            if cell_count > 0 {
                                d.els.push(El::Code(Code::Tab));
                            }
                            cell_count += 1;
                        }
                    }
                    b"tr" => {
                        cell_count = 0;
                        if depth_tbl == 1 {
                            trows += 1;
                            tcol_next = 0;
                            for _ in 0..std::mem::take(&mut span_pad) {
                                d.els.push(El::Code(Code::Cell));
                            }
                            d.els.push(El::Code(Code::Row));
                        }
                    }
                    b"pgSz" if !sect_seen => {
                        if let Some(w) = get_attr(e, b"w").and_then(file_wpu).filter(|w| *w > 600) {
                            d.init.page_width = w;
                        }
                        if let Some(h) = get_attr(e, b"h").and_then(file_wpu).filter(|h| *h > 600) {
                            d.init.page_height = h;
                        }
                    }
                    b"pgMar" if !sect_seen => {
                        let g = |k: &[u8]| get_attr(e, k).and_then(file_wpu);
                        if let Some(v) = g(b"left") {
                            d.init.left = v;
                        }
                        if let Some(v) = g(b"right") {
                            d.init.right = v;
                        }
                        if let Some(v) = g(b"top") {
                            d.init.top = v;
                        }
                        if let Some(v) = g(b"bottom") {
                            d.init.bottom = v;
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::End(ref e)) => match local(e.name().as_ref()) {
                b"tblPr" | b"tcPr" if depth_tbl == 1 => {
                    if tctx == TblCtx::TblPr {
                        // (see `table_xml`: in an old file the indent is
                        // that of the text in the first cell)
                        let room = if AT_EDGE.get() { 0 } else { tin.pad[0].unwrap_or(90) };
                        let ind = wpu_from_twips(std::mem::take(&mut tbl_ind)) - room;
                        // small indents only line the cell text up with the margin
                        if ind.abs() > 150 && tin.pos.is_none() {
                            tin.pos = Some(TblPos::Set((left_margin.unwrap_or(d.init.left) + ind).max(0)));
                        }
                    }
                    tctx = TblCtx::None;
                }
                b"tblBorders" | b"tblCellMar" if matches!(tctx, TblCtx::TblBorders | TblCtx::TblCellMar) => tctx = TblCtx::TblPr,
                b"tcBorders" if tctx == TblCtx::TcBorders => tctx = TblCtx::TcPr,
                b"pBdr" => wpb.in_bdr = false,
                b"pPr" if in_ppr => {
                    in_ppr = false;
                    if depth_tbl == 0 {
                        wpb.close(&mut d);
                    }
                    if !drop_para && !ind_done {
                        ind_done = true;
                        let style = p_style.as_deref().and_then(|id| wstyles.get(id));
                        let list = num_id.clone().map(|n| (n, num_ilvl)).or_else(|| crate::docx_styles::style_list(&wstyles, p_style.as_deref()?)).filter(|(n, l)| wnum.def(n).is_some_and(|d| num_id.is_some() || wnum.defined(n) && !d.levels[(*l as usize).min(7)].text.is_empty()));
                        let ind = if list.is_some() { par_ind } else { par_ind.or(style.map(|s| s.ind).unwrap_or_default()).or(normal_ind) };
                        let j = para_jc.or(style.and_then(|s| s.jc));
                        (par_want.0, par_codes) = indents(&mut d, &mut sect, ind, list.as_ref().map(|(n, l)| (n.as_str(), *l)), j, &para_tabs, depth_tbl > 0, text_seen, &xml[(r.buffer_position() as usize).min(xml.len())..]);
                    }
                    // a cell at a decimal tab stop, without a tab in its text: [Dec Tab]
                    if depth_tbl == 1 && para_tabs.iter().min_by_key(|t| t.pos).is_some_and(|t| t.kind == TabKind::Decimal) {
                        let rest = &xml[(r.buffer_position() as usize).min(xml.len())..];
                        if !rest.split("</w:p>").next().unwrap_or("").contains("<w:tab/>") {
                            par_codes.push(El::Code(Code::Fmt(crate::fmt::Fmt::DecTab)));
                            para_tabs.sort_by_key(|t| t.pos);
                            if para_tabs.iter().enumerate().all(|(k, t)| t.pos == 600 * (k as i32 + 1) && !t.dot_leader && (k == 0 || t.kind == TabKind::Left)) {
                                para_tabs.clear();
                            }
                        }
                    }
                    if let Some(id) = p_style.take() {
                        // (a list the paragraph style brings: Word shows its number)
                        if num_id.is_none() {
                            if let Some((n, l)) = crate::docx_styles::style_list(&wstyles, &id) {
                                // (a level that shows nothing stays out: no number, no indent)
                                // (and a list numbering.xml does not define: Word shows no number)
                                if wnum.defined(&n) && wnum.def(&n).is_some_and(|d| !d.levels[(l as usize).min(7)].text.is_empty()) {
                                    num_ilvl = l;
                                    num_id = Some(n);
                                }
                            }
                        }
                        if let Some(name) = use_style(&mut d, &id, false, &base_font) {
                            style_jc = wstyles.get(&id).and_then(|w| w.jc);
                            enter(&mut d, 0, &name, &id, &mut cur_attrs, &mut cur_font, &base_font);
                            para_open = Some(name);
                        }
                    }
                    if let Some(id) = num_id.take() {
                        // (the justification of a numbered paragraph stands before
                        // its number: behind it the number would stay where the
                        // paragraph before it was, e.g. centred)
                        let j = para_jc.unwrap_or(Justify::Left);
                        if !(style_jc.is_some() && (para_jc.is_none() || para_jc == style_jc)) && j != cur_just && depth_tbl == 0 && wnum.def(&id).is_some() {
                            d.els.push(El::Code(Code::Just(j)));
                            cur_just = j;
                        }
                        let codes = lists.para(wnum, &id, num_ilvl);
                        d.els.extend(codes);
                    }
                }
                b"pPr" => in_ppr = false,
                b"rPr" => {
                    in_rpr = false;
                    wpb.in_mark = false;
                }
                b"t" | b"delText" => in_t = false,
                b"instrText" => in_instr = false,
                b"hyperlink" => d.els.push(El::Code(Code::LinkEnd)),
                b"fldSimple" => {
                    if fld_links.pop() == Some(true) {
                        d.els.push(El::Code(Code::LinkEnd));
                    }
                    fld_bars.pop();
                }
                b"ins" if !in_rpr && !in_ppr => d.els.push(El::Code(Code::RevOff { del: false })),
                b"del" if !in_rpr && !in_ppr => d.els.push(El::Code(Code::RevOff { del: true })),
                b"p" => {
                    in_body_para = false;
                    // (the result of such a field ends with its paragraph:
                    // one whose end is missing takes no more text along)
                    fld_bars.iter_mut().for_each(|b| *b = false);
                    if depth_tbl == 0 {
                        wpb.close(&mut d);
                    }
                    // line spacing or line height, and the room after the
                    // paragraph as paragraph spacing (of its line height)
                    if depth_tbl <= 1 && !drop_para && par_at <= d.els.len() {
                        let font = par_font.as_ref().unwrap_or(&cur_font);
                        let want = spacings.of(par_want.1, par_style.as_deref(), tbl_style.as_deref().filter(|_| depth_tbl > 0)).of(font);
                        let mut codes = vec![];
                        if want.0 != par_cur.1.0 {
                            codes.push(Code::LineSpacing(want.0));
                        }
                        if want.1 != par_cur.1.1 {
                            codes.push(Code::Fmt(crate::fmt::Fmt::LnHeight(want.1.map(wpu_of_twips))));
                        }
                        if want.2 != par_cur.1.2 {
                            codes.push(Code::Fmt(crate::fmt::Fmt::ParaSpacing(want.2)));
                        }
                        par_cur.1 = want;
                        d.els.splice(par_at..par_at, codes.into_iter().map(El::Code));
                    }
                    // first line indent
                    if depth_tbl == 0 && num_id.is_none() && par_at <= d.els.len() {
                        let first = par_want.0;
                        // (an [->Indent] goes to its tab stop from there too)
                        let same = first == 0 && (0..600).contains(&par_cur.0) && d.els[par_at..].iter().take_while(|e| matches!(e, El::Code(_))).any(|e| matches!(e, El::Code(Code::Indent | Code::DblIndent)));
                        if first != par_cur.0 && !same {
                            d.els.insert(par_at, El::Code(Code::Fmt(crate::fmt::Fmt::FirstIndent(first))));
                            par_cur.0 = first;
                        }
                    }
                    // the drop cap paragraph is read: how many characters
                    // it holds, their font and attributes → [Drop Cap Def]
                    if let Some((at, attrs0, font0, through)) = drop_state.take().filter(|s| drop_para && s.0 < d.els.len()) {
                        let n = d.els[at + 1..].iter().filter(|e| matches!(e, El::Ch(_))).count();
                        let opt = crate::fmt::DropOpt {
                            chars: n.clamp(1, crate::fmt::DropOpt::MAX_CHARS as usize) as u8,
                            font: if cur_font.name != font0.name { cur_font.name.clone() } else { String::new() },
                            attrs: AttrSet(cur_attrs.0 & !attrs0.0 & (Attr::Bold.bit() | Attr::Underline.bit() | Attr::Italic.bit() | Attr::Outline.bit() | Attr::Shadow.bit() | Attr::SmallCaps.bit())),
                            pct: 0,
                            wrap: !through,
                            shift: 0,
                        };
                        if !opt.font.is_empty() || !opt.attrs.is_empty() {
                            // (they are in the definition, not codes of the text)
                            let mut k = at + 1;
                            while k < d.els.len() {
                                let own = match &d.els[k] {
                                    El::Code(Code::Font(_)) => !opt.font.is_empty(),
                                    El::Code(Code::AttrOn(a) | Code::AttrOff(a)) => opt.attrs.has(*a),
                                    _ => false,
                                };
                                if own {
                                    d.els.remove(k);
                                } else {
                                    k += 1;
                                }
                            }
                            if !opt.font.is_empty() {
                                cur_font = font0;
                            }
                            cur_attrs.0 &= !opt.attrs.0;
                        }
                        if opt != drop_opt_cur {
                            drop_opt_cur = opt.clone();
                            d.els.insert(at, El::Code(Code::Fmt(crate::fmt::Fmt::DropCapOpt(Box::new(opt)))));
                        }
                    }
                    drop_join = std::mem::take(&mut drop_para);
                    sync_cstyle(&mut d, &mut cstyle_open, None, &mut cur_attrs, &mut cur_font, &base_font);
                    if let Some(n) = para_open.take() {
                        d.els.push(El::Code(Code::StyleOff(n)));
                        leave(0, &mut cur_attrs, &mut cur_font, &base_font);
                    }
                    if para_keep {
                        para_keep = false;
                        d.els.push(El::Code(Code::Fmt(crate::fmt::Fmt::BlockPro(false))));
                    }
                }
                b"tbl" => {
                    if depth_tbl == 1 {
                        for _ in 0..std::mem::take(&mut span_pad) {
                            d.els.push(El::Code(Code::Cell));
                        }
                        d.els.push(El::Code(Code::TblOff));
                        if let Some(at) = tbl_def_at {
                            fix_vmerge(&mut d.els, at);
                        }
                        // fill in missing grid widths
                        if let Some(at) = tbl_def_at.take() {
                            let ncols = crate::tables::parse(&d.els, at).map(|t| t.rows.iter().map(|r| r.len()).max().unwrap_or(1)).unwrap_or(1);
                            if let El::Code(Code::TblDef { cols }) = &mut d.els[at] {
                                if cols.len() < ncols {
                                    let w = (d.init.page_width - d.init.left - d.init.right) / ncols.max(1) as i32;
                                    cols.resize(ncols, w);
                                }
                            }
                            crate::fmt_build::apply_table_in(&mut d.els, at, &std::mem::take(&mut tin));
                        }
                        first_para = true;
                    }
                    depth_tbl -= 1;
                }
                b"sectPr" => {
                    sect_seen = true;
                    sect.close(&mut d, in_body_para);
                }
                _ => {}
            },
            Ok(Event::Text(t)) if in_instr => {
                if let Ok(s) = t.unescape() {
                    instr.push_str(&s);
                    instr_runs.push((s.to_string(), rstate_attrs(&run)));
                }
            }
            // (the digits shown as the result of a bar code field)
            Ok(Event::Text(_)) if in_t && fld_bars.iter().any(|b| *b) => {}
            Ok(Event::Text(t)) if in_t => {
                if let Ok(s) = t.unescape() {
                    text_seen = true;
                    par_font.get_or_insert_with(|| cur_font.clone());
                    for c in s.chars() {
                        d.els.push(if c == '\u{a0}' { El::Code(Code::HardSpace) } else { El::Ch(c) });
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }
    let _ = (in_body_para, depth_tbl);
    sect.starts.clear();
    sect.behind_first(&mut d, true);
    sect.next_section(&mut d);
    // (in a header or a note: nothing comes that this is for; the empty
    // line below a header has the indent of its last line, not its mark)
    while !with_styles && matches!(d.els.last(), Some(El::Code(Code::LineSpacing(_) | Code::LRMargin { .. } | Code::Fmt(crate::fmt::Fmt::LnHeight(_) | crate::fmt::Fmt::ParaSpacing(_) | crate::fmt::Fmt::FirstIndent(_))))) {
        d.els.pop();
    }
    // close open attributes
    for a in Attr::ALL.iter().rev() {
        if cur_attrs.has(*a) {
            d.els.push(El::Code(Code::AttrOff(*a)));
        }
    }
    // A page break run inside a paragraph followed by the HRt we insert for
    // the next paragraph: collapse "[HPg][HRt]" → "[HPg]".
    let mut out: Vec<El> = Vec::with_capacity(d.els.len());
    for e in d.els.drain(..) {
        if e == El::Code(Code::HRt) && out.last() == Some(&El::Code(Code::HPg)) {
            continue;
        }
        out.push(e);
    }
    d.els = out;
    // the initial justification of the doc follows the first paragraph
    d.init.justify = Justify::Left;
    if let Some(El::Code(Code::Just(j))) = d.els.first().cloned() {
        d.init.justify = j;
        d.els.remove(0);
    }
    d.normalize_attrs();
    d
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn sample() -> Document {
        let mut d = Document::from_text("Erste Zeile mit Umlauten äöü ß\nПривет мир\n\tTab");
        d.els.insert(0, El::Code(Code::AttrOn(Attr::Bold)));
        d.els.insert(6, El::Code(Code::AttrOff(Attr::Bold)));
        d
    }

    #[test]
    fn roundtrip_private_stream() {
        let d = sample();
        let bytes = write_docx(&d).unwrap();
        let d2 = read_docx(&bytes).unwrap();
        assert_eq!(d.els, d2.els);
    }

    #[test]
    fn notes_and_headers_via_xml() {
        let mut d = sample();
        d.els.insert(0, El::Code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: "Kopf".chars().map(El::Ch).collect() }));
        d.els.push(El::Code(Code::Note { kind: NoteKind::Foot, els: "Fußnote".chars().map(El::Ch).collect() }));
        let bytes = write_docx(&d).unwrap();
        // force the XML path by corrupting the private stream hash
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
        let mut out = std::io::Cursor::new(Vec::new());
        {
            let mut w = zip::ZipWriter::new(&mut out);
            for i in 0..z.len() {
                let mut f = z.by_index(i).unwrap();
                let name = f.name().to_string();
                let mut data = Vec::new();
                std::io::Read::read_to_end(&mut f, &mut data).unwrap();
                if name == STREAM_PART {
                    data = b"#HASH 0\n".to_vec();
                }
                w.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
                w.write_all(&data).unwrap();
            }
            w.finish().unwrap();
        }
        let d2 = read_docx(&out.into_inner()).unwrap();
        assert!(matches!(&d2.els[0], El::Code(Code::HeadFoot { which: 0, els, .. }) if els.len() == 4), "{:?}", &d2.els[..2]);
        assert!(d2.els.iter().any(|e| matches!(e, El::Code(Code::Note { kind: NoteKind::Foot, els }) if els.len() == 7)));
    }

    #[test]
    fn tracked_changes_via_xml() {
        let mut d = Document::from_text("ab");
        d.els.insert(1, El::Code(Code::RevOn { del: false, author: "Maria".into(), date: "2026-11-11T10:00:00Z".into() }));
        d.els.insert(2, El::Ch('X'));
        d.els.insert(3, El::Code(Code::RevOff { del: false }));
        d.els.push(El::Code(Code::RevOn { del: true, author: "Maria".into(), date: "2026-11-11T10:00:00Z".into() }));
        d.els.push(El::Ch('Z'));
        d.els.push(El::Code(Code::RevOff { del: true }));
        let xml = document_xml(&d, &mut Parts::default());
        assert!(xml.contains("<w:ins ") && xml.contains("<w:delText"), "{xml}");
        let d2 = parse_document_xml(&xml, None);
        let revs = d2.els.iter().filter(|e| matches!(e, El::Code(Code::RevOn { .. }))).count();
        assert_eq!(revs, 2, "{:?}", d2.els);
        assert_eq!(d2.plain_text(0, d2.len()), "aXbZ");
    }

    #[test]
    fn table_via_xml() {
        let mut d = Document::from_text("Vor\n");
        let mut t = crate::tables::new_table(2, 2, 7200);
        // put text in cells: after each [Cell]
        let mut k = 0;
        let mut out = vec![];
        for e in t.drain(..) {
            let is_cell = e == El::Code(Code::Cell);
            out.push(e);
            if is_cell {
                k += 1;
                out.extend(format!("Z{k}").chars().map(El::Ch));
            }
        }
        d.els.extend(out);
        d.els.extend("Nach".chars().map(El::Ch));
        let xml = document_xml(&d, &mut Parts::default());
        assert!(xml.contains("<w:tbl>"));
        let d2 = parse_document_xml(&xml, None);
        let t2 = d2.els.iter().position(|e| matches!(e, El::Code(Code::TblDef { .. }))).unwrap();
        let tb = crate::tables::parse(&d2.els, t2).unwrap();
        assert_eq!(tb.rows.len(), 2);
        assert_eq!(tb.cols.len(), 2);
        assert_eq!(d2.plain_text(0, d2.len()).replace('\n', "|"), d.plain_text(0, d.len()).replace('\n', "|"));
    }

    #[test]
    fn joined_cells_via_xml() {
        // 3×3: A1 joined across B1; A2 joined down to A3; B2:C3 a 2×2 block
        let mut d = Document::new();
        let mut els = vec![El::Code(Code::TblDef { cols: vec![2000, 2000, 2000] })];
        for r in 0..3 {
            els.push(El::Code(Code::Row));
            for c in 0..3 {
                els.push(El::Code(Code::Cell));
                match (r, c) {
                    (0, 0) => els.push(El::Code(Code::Join { cols: 2, rows: 1 })),
                    (1, 0) => els.push(El::Code(Code::Join { cols: 1, rows: 2 })),
                    (1, 1) => els.push(El::Code(Code::Join { cols: 2, rows: 2 })),
                    _ => {}
                }
                let covered = matches!((r, c), (0, 1) | (2, 0) | (1, 2) | (2, 1) | (2, 2));
                if !covered {
                    els.extend(format!("z{r}{c}").chars().map(El::Ch));
                }
            }
        }
        els.push(El::Code(Code::TblOff));
        d.els = els;
        let xml = document_xml(&d, &mut Parts::default());
        assert_eq!(xml.matches("<w:gridSpan w:val=\"2\"/>").count(), 3, "{xml}");
        assert_eq!(xml.matches("<w:vMerge w:val=\"restart\"/>").count(), 2, "{xml}");
        assert_eq!(xml.matches("<w:vMerge/>").count(), 2, "{xml}");
        let d2 = via_xml(&d);
        let t = crate::tables::parse(&d.els, 0).unwrap();
        let t2 = crate::tables::parse(&d2.els, d2.els.iter().position(|e| matches!(e, El::Code(Code::TblDef { .. }))).unwrap()).unwrap();
        assert_eq!(t2.slots(&d2.els), t.slots(&d.els), "{:?}", d2.els);
        assert_eq!(d2.plain_text(0, d2.len()), d.plain_text(0, d.len()));
    }

    #[test]
    fn table_lines_and_options_via_xml() {
        use crate::fmt_build::testkit::*;
        for pos in POSITIONS {
            let d = lines_doc(some_opt(pos));
            let xml = document_xml(&d, &mut Parts::default());
            assert_eq!(xml.matches("<w:tblHeader/>").count(), 2, "{xml}");
            assert_eq!(xml.matches("w:fill=\"BFBFBF\"").count(), 2, "{xml}");
            assert!(xml.contains("<w:top w:val=\"single\" w:sz=\"12\"") && xml.contains("<w:right w:val=\"single\" w:sz=\"24\"") && xml.contains("w:val=\"nil\""), "{xml}");
            assert!(xml.contains("<w:tblCellMar><w:top w:w=\"36\" w:type=\"dxa\"/><w:left w:w=\"72\" w:type=\"dxa\"/><w:bottom w:w=\"48\" w:type=\"dxa\"/><w:right w:w=\"216\" w:type=\"dxa\"/></w:tblCellMar>"), "{xml}");
            assert_same_look(&d, &via_xml(&d));
        }
        // lines and shading only: no [Tbl Opt] comes back
        let d = lines_doc(TblOpt::default());
        let d2 = via_xml(&d);
        assert_same_look(&d, &d2);
        assert!(!d2.els.iter().any(|e| matches!(e, El::Code(Code::TblOpt(_)))));
    }

    #[test]
    fn plain_table_is_written_as_before_and_reads_without_codes() {
        let mut d = Document::new();
        d.els = crate::tables::new_table(2, 2, 4800);
        let xml = document_xml(&d, &mut Parts::default());
        // (the indent of 0.08", the room in the cell: LibreOffice then has
        // the edge of the table at the margin, as in the .odt)
        assert!(xml.contains("<w:tbl><w:tblPr><w:tblW w:w=\"0\" w:type=\"auto\"/><w:tblInd w:w=\"115\" w:type=\"dxa\"/><w:tblBorders><w:top w:val=\"double\""), "{xml}");
        assert!(xml.contains("<w:tblCellMar><w:left w:w=\"115\" w:type=\"dxa\"/><w:right w:w=\"115\" w:type=\"dxa\"/></w:tblCellMar>"), "{xml}");
        assert!(xml.contains("<w:tr><w:tc><w:tcPr><w:tcW w:w=\"2880\" w:type=\"dxa\"/></w:tcPr>"), "{xml}");
        assert!(!xml.contains("tcBorders") && !xml.contains("w:shd") && !xml.contains("tblHeader"), "{xml}");
        assert_eq!(via_xml(&d).els, d.els);
    }

    /// A table as Word writes it.
    fn word_table(tbl_pr: &str, rows: &[&[(&str, &str)]], header: usize) -> Document {
        let mut x = String::from("<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:body><w:tbl><w:tblPr><w:tblStyle w:val=\"TableGrid\"/>");
        x.push_str(tbl_pr);
        x.push_str("<w:tblLook w:val=\"04A0\"/></w:tblPr><w:tblGrid><w:gridCol w:w=\"2880\"/><w:gridCol w:w=\"2880\"/></w:tblGrid>");
        for (r, row) in rows.iter().enumerate() {
            x.push_str("<w:tr>");
            if r < header {
                x.push_str("<w:trPr><w:tblHeader/></w:trPr>");
            }
            for (pr, text) in row.iter() {
                x.push_str(&format!("<w:tc><w:tcPr><w:tcW w:w=\"2880\" w:type=\"dxa\"/>{pr}</w:tcPr><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:tc>"));
            }
            x.push_str("</w:tr>");
        }
        x.push_str("</w:tbl><w:p><w:r><w:t>Ende</w:t></w:r></w:p><w:sectPr><w:pgSz w:w=\"12240\" w:h=\"15840\"/><w:pgMar w:top=\"1440\" w:right=\"1440\" w:bottom=\"1440\" w:left=\"1440\"/></w:sectPr></w:body></w:document>");
        parse_document_xml(&x, None)
    }

    const WORD_GRID: &str = "<w:tblW w:w=\"0\" w:type=\"auto\"/><w:tblBorders><w:top w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"auto\"/><w:left w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"auto\"/><w:bottom w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"auto\"/><w:right w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"auto\"/><w:insideH w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"auto\"/><w:insideV w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"auto\"/></w:tblBorders>";

    #[test]
    fn word_table_with_the_ordinary_grid_gets_no_codes() {
        // Word's own grid, its cell margins, a small indent, a white fill
        let pr = format!("{WORD_GRID}<w:tblInd w:w=\"108\" w:type=\"dxa\"/><w:tblCellMar><w:left w:w=\"108\" w:type=\"dxa\"/><w:right w:w=\"108\" w:type=\"dxa\"/></w:tblCellMar>");
        let white = "<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"FFFFFF\"/>";
        let d = word_table(&pr, &[&[(white, "A"), ("", "B")], &[("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"auto\"/>", "C"), ("", "D")]], 0);
        crate::fmt_build::testkit::assert_no_table_codes(&d);
        assert_eq!(d.plain_text(0, d.len()).replace('\n', "|"), "A\tB|C\tD|Ende");
        // no borders stated at all (they are in the table style): the same
        crate::fmt_build::testkit::assert_no_table_codes(&word_table("", &[&[("", "A"), ("", "B")]], 0));
    }

    #[test]
    fn word_table_lines_shading_header_and_position() {
        use LineStyle::{Dashed, Single, Thick};
        let pr = format!("<w:tblW w:w=\"0\" w:type=\"auto\"/><w:jc w:val=\"center\"/>{WORD_GRID}");
        let head = "<w:tcBorders><w:bottom w:val=\"single\" w:sz=\"12\" w:space=\"0\" w:color=\"auto\"/></w:tcBorders><w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"D9D9D9\"/>";
        let open = "<w:tcBorders><w:top w:val=\"dashed\" w:sz=\"4\" w:space=\"0\" w:color=\"auto\"/><w:right w:val=\"nil\"/></w:tcBorders>";
        let d = word_table(&pr, &[&[(head, "Name"), (head, "Ort")], &[("", "a"), ("", "b")], &[("<w:shd w:val=\"pct25\" w:color=\"auto\" w:fill=\"auto\"/>", "c"), (open, "d")]], 1);
        let def = crate::fmt_build::testkit::def_of(&d);
        let t = crate::tables::parse(&d.els, def).unwrap();
        // D9D9D9 is 15 % of black; one darkness per table: the first shaded cell counts
        assert_eq!(crate::tables::opt_at(&d.els, def), TblOpt { header_rows: 1, pos: TblPos::Center, gray: 15, ..Default::default() });
        let look = crate::fmt_build::table_look(&d.els, &t);
        // not the ordinary grid, so the single frame of the file is kept
        assert_eq!(look.cells[0][0], crate::fmt_build::CellLook { lines: [Single, Single, Single, Thick], shade: true });
        assert_eq!(look.cells[0][1], crate::fmt_build::CellLook { lines: [Single, Single, Single, Thick], shade: true });
        assert_eq!(look.cells[1][0], crate::fmt_build::CellLook { lines: [Single, Single, Thick, Single], shade: false });
        assert_eq!(look.cells[2][0], crate::fmt_build::CellLook { lines: [Single, Single, Single, Single], shade: true });
        assert_eq!(look.cells[2][1], crate::fmt_build::CellLook { lines: [Single, LineStyle::None, Dashed, Single], shade: false });
        assert_eq!(d.plain_text(0, d.len()).replace('\n', "|"), "Name\tOrt|a\tb|c\td|Ende");
        // an indent counts from the left margin; a table as wide as the text is Full
        let d = word_table("<w:tblW w:w=\"0\" w:type=\"auto\"/><w:tblInd w:w=\"720\" w:type=\"dxa\"/>", &[&[("", "A"), ("", "B")]], 0);
        assert_eq!(crate::tables::opt_at(&d.els, 0).pos, TblPos::Set(1200 + 600));
        let d = word_table("<w:tblW w:w=\"5000\" w:type=\"pct\"/>", &[&[("", "A"), ("", "B")]], 0);
        assert_eq!(crate::tables::opt_at(&d.els, 0).pos, TblPos::Full);
    }

    #[test]
    fn watermarks() {
        let chars = |s: &str| s.chars().map(El::Ch).collect::<Vec<El>>();
        let wm = |which, occ, s: &str| El::Code(Code::HeadFoot { which, occ, els: chars(s) });
        let mut d = sample();
        d.els.insert(0, wm(4, Occurrence::Every, "DRAFT"));
        d.els.insert(1, El::Code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: chars("Kopf") }));
        // our own file: the same codes again
        assert_eq!(read_docx(&write_docx(&d).unwrap()).unwrap().els, d.els);
        // for Word: a gray text box behind the text, in the header; nothing in the body
        let mut parts = Parts::default();
        let body = document_xml(&d, &mut parts);
        assert!(!body.contains("DRAFT") && body.matches("headerReference").count() == 1, "{body}");
        let h = &parts.hf[0].2;
        // (round 2.0.13: the header's line, the empty line below it, the one in the box)
        assert!(h.contains("behindDoc=\"1\"") && h.contains("<w:color w:val=\"BFBFBF\"/>") && h.matches("<w:p>").count() == 3, "{h}");
        // without the private part: still a watermark, and the header as it was
        let x = via_xml(&d);
        assert_eq!(x.els[..2], [El::Code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: chars("Kopf") }), wm(4, Occurrence::Every, "DRAFT")]);
        assert!(!x.plain_text(0, x.len()).contains("DRAFT"));
        // odd pages only: Word needs an (empty) header for the even pages
        let mut d = sample();
        d.els.insert(0, wm(5, Occurrence::Odd, "Odd"));
        let x = via_xml(&d);
        assert_eq!(x.els[0], wm(5, Occurrence::Odd, "Odd"));
        assert!(!x.els[1..].iter().any(|e| matches!(e, El::Code(Code::HeadFoot { .. }))));
        // even pages, with a footer for every page: the footer stays on all pages
        let mut d = sample();
        d.els.insert(0, wm(4, Occurrence::Even, "Even"));
        d.els.insert(1, El::Code(Code::HeadFoot { which: 2, occ: Occurrence::Every, els: chars("Fuss") }));
        let mut parts = Parts::default();
        document_xml(&d, &mut parts);
        let kinds: Vec<(bool, Occurrence, bool)> = parts.hf.iter().map(|(w, o, x)| (*w < 2, *o, x.contains("behindDoc"))).collect();
        assert_eq!(kinds, [(false, Occurrence::Every, false), (true, Occurrence::Even, true), (false, Occurrence::Even, false), (true, Occurrence::Odd, false)]);
        assert!(parts.hf[2].2.contains("Fuss"));
        // the text watermark Word makes itself
        let word = "<w:p><w:r><w:pict><v:shape id=\"PowerPlusWaterMarkObject1\" type=\"#_x0000_t136\"><v:textpath style=\"font-size:1pt\" string=\"TOP &amp; SECRET\"/></v:shape></w:pict></w:r></w:p>";
        let (rest, found) = crate::gfxdocx::take_watermarks(word);
        assert_eq!(rest, "<w:p><w:r></w:r></w:p>");
        assert!(found.len() == 1 && found[0].0 == 4 && found[0].1.contains(">TOP &amp; SECRET<"), "{found:?}");
    }

    /// Write, then read back through document.xml only (no private stream).
    /// For the tests of other modules: the document as another program
    /// gets it — the text of all its XML parts, and what reads back from
    /// them alone (without our private stream).
    pub(crate) fn as_foreign(doc: &Document) -> (String, Document) {
        let bytes = write_docx(doc).unwrap();
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
        let mut xml = String::new();
        let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for i in 0..z.len() {
            let mut f = z.by_index(i).unwrap();
            let name = f.name().to_string();
            if name.starts_with("wp51/") {
                continue;
            }
            let mut buf = vec![];
            std::io::Read::read_to_end(&mut f, &mut buf).unwrap();
            if name.starts_with("word/") && name.ends_with(".xml") {
                xml.push_str(&String::from_utf8_lossy(&buf));
            }
            out.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            std::io::Write::write_all(&mut out, &buf).unwrap();
        }
        (xml, read_docx(&out.finish().unwrap().into_inner()).unwrap())
    }

    fn via_xml(d: &Document) -> Document {
        let bytes = write_docx(d).unwrap();
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
        let mut out = std::io::Cursor::new(Vec::new());
        {
            let mut w = zip::ZipWriter::new(&mut out);
            for i in 0..z.len() {
                let mut f = z.by_index(i).unwrap();
                let name = f.name().to_string();
                let mut data = Vec::new();
                std::io::Read::read_to_end(&mut f, &mut data).unwrap();
                if name == STREAM_PART {
                    data = b"#HASH 0\n".to_vec();
                }
                w.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
                w.write_all(&data).unwrap();
            }
            w.finish().unwrap();
        }
        read_docx(&out.into_inner()).unwrap()
    }

    #[test]
    fn comments_bookmarks_refs_via_xml() {
        let mut d = Document::from_text("Text mit Kommentar");
        d.els.insert(4, El::Code(Code::Comment("Bitte prüfen\nZeile 2".into())));
        d.els.push(El::Code(Code::Mark(Mark::Target { name: "kap 1".into() })));
        d.els.extend(Document::from_text(" Seite ").els);
        d.els.push(El::Code(Code::Mark(Mark::Ref { name: "kap 1".into(), kind: 0, text: "7".into() })));
        d.els.push(El::Code(Code::HRt));
        d.els.extend(Document::from_text("Kapitel").els);
        d.els.push(El::Code(Code::FlushRightDot));
        d.els.extend(Document::from_text("3").els);
        let bytes = write_docx(&d).unwrap();
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
        let mut cx = String::new();
        std::io::Read::read_to_string(&mut z.by_name("word/comments.xml").unwrap(), &mut cx).unwrap();
        assert!(cx.contains("Bitte prüfen"), "{cx}");
        let xml = document_xml(&d, &mut Parts::default());
        assert!(xml.contains("<w:commentReference w:id=\"0\"/>") && xml.contains("w:name=\"WPT_kap_1\"") && xml.contains("w:leader=\"dot\""), "{xml}");
        let d2 = via_xml(&d);
        assert!(d2.els.contains(&El::Code(Code::Comment("Bitte prüfen\nZeile 2".into()))), "{:?}", d2.els);
        assert!(d2.els.contains(&El::Code(Code::Mark(Mark::Target { name: "kap_1".into() }))));
        assert!(d2.els.contains(&El::Code(Code::FlushRightDot)));
        assert_eq!(d2.plain_text(0, d2.len()), "Text mit Kommentar Seite 7\nKapitel3");
    }

    fn columns_doc(kind: ColKind) -> Document {
        let mut d = Document::from_text("Intro\n");
        let cols = crate::columns::even_columns(2, 600, d.init.left, d.init.page_width - d.init.right);
        d.els.push(El::Code(Code::ColDef { kind, cols }));
        d.els.push(El::Code(Code::ColOn));
        d.els.extend(Document::from_text("A\nB\u{c}C\n").els);
        d.els.push(El::Code(Code::ColOff));
        d.els.extend("Outro".chars().map(El::Ch));
        d
    }

    #[test]
    fn newspaper_columns_via_xml() {
        let d = columns_doc(ColKind::Newspaper);
        let xml = document_xml(&d, &mut Parts::default());
        assert!(xml.contains("<w:cols w:num=\"2\" w:space=\"720\"/>"), "{xml}");
        assert!(xml.contains("<w:br w:type=\"column\"/>"));
        assert_eq!(xml.matches("<w:sectPr>").count(), 3, "{xml}");
        assert_eq!(xml.matches("<w:type w:val=\"continuous\"/>").count(), 2);
        // (the document's settings say that the columns are not balanced)
        let d2 = via_xml(&d);
        let strip = |v: &[El]| v.iter().filter(|e| !matches!(e, El::Code(Code::Just(_)))).cloned().collect::<Vec<_>>();
        assert_eq!(strip(&d2.els), strip(&d.els), "{:?}", d2.els);
        // and the native round trip keeps everything
        let d3 = read_docx(&write_docx(&d).unwrap()).unwrap();
        assert_eq!(d3.els, d.els);
    }

    #[test]
    fn balanced_columns_and_the_line_between_via_xml() {
        use crate::fmt::{ColBorder, Fmt};
        let mut d = columns_doc(ColKind::Balanced);
        let at = d.els.iter().position(|e| matches!(e, El::Code(Code::ColDef { .. }))).unwrap();
        d.els.insert(at, El::Code(Code::Fmt(Fmt::ColBorder(Some(ColBorder::default())))));
        let xml = document_xml(&d, &mut Parts::default());
        assert!(xml.contains("<w:cols w:num=\"2\" w:sep=\"1\" w:space=\"720\"/>"), "{xml}");
        // Word balances columns in front of a continuous section break
        let d2 = via_xml(&d);
        let strip = |v: &[El]| v.iter().filter(|e| !matches!(e, El::Code(Code::Just(_)))).cloned().collect::<Vec<_>>();
        assert_eq!(strip(&d2.els), strip(&d.els), "{:?}", d2.els);
        // balanced columns up to the end of the text: a section break behind them
        let mut e = Document::from_text("Intro\n");
        let cols = crate::columns::even_columns(3, 600, e.init.left, e.init.page_width - e.init.right);
        e.els.extend([El::Code(Code::ColDef { kind: ColKind::Balanced, cols: cols.clone() }), El::Code(Code::ColOn)]);
        e.els.extend("abc".chars().map(El::Ch));
        let e2 = via_xml(&e);
        assert!(e2.els.iter().any(|x| *x == El::Code(Code::ColDef { kind: ColKind::Balanced, cols: cols.clone() })), "{:?}", e2.els);
        // plain newspaper columns say so in the settings; with both kinds
        // in one document the balanced ones win
        assert!(compat_xml(&columns_doc(ColKind::Newspaper), false).contains("noColumnBalance"));
        assert_eq!(compat_xml(&d, false), "");
    }

    #[test]
    fn parallel_columns_as_table() {
        let d = columns_doc(ColKind::ParallelProtect);
        let xml = document_xml(&d, &mut Parts::default());
        assert!(xml.contains("<w:tbl>") && xml.contains("<w:cantSplit/>") && xml.contains("w:val=\"none\""), "{xml}");
        assert!(!xml.contains("<w:cols"));
        let d2 = parse_document_xml(&xml, None);
        let t = d2.els.iter().position(|e| matches!(e, El::Code(Code::TblDef { .. }))).expect("table");
        let tb = crate::tables::parse(&d2.els, t).unwrap();
        assert_eq!(tb.rows.len(), 1);
        assert_eq!(tb.rows[0].len(), 2);
        let txt = d2.plain_text(0, d2.len());
        assert!(txt.starts_with("Intro") && txt.contains("A\nB") && txt.contains('C') && txt.ends_with("Outro"), "{txt:?}");
    }

    #[test]
    fn roundtrip_via_xml_only() {
        let d = sample();
        let xml = document_xml(&d, &mut Parts::default());
        let d2 = parse_document_xml(&xml, None);
        assert_eq!(d.plain_text(0, d.len()), d2.plain_text(0, d2.len()));
        assert_eq!(d2.els[0], El::Code(Code::AttrOn(Attr::Bold)));
    }
}

#[cfg(test)]
mod word_edit_tests {
    use super::*;

    /// Save, then read back the way a file edited in Word is read (the
    /// private stream part no longer matches): text, attributes and tabs.
    fn without_stream(doc: &Document) -> Document {
        let bytes = write_docx(doc).unwrap();
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for i in 0..z.len() {
            let mut f = z.by_index(i).unwrap();
            if f.name().starts_with("wp51/") {
                continue;
            }
            let name = f.name().to_string();
            let mut buf = vec![];
            std::io::Read::read_to_end(&mut f, &mut buf).unwrap();
            out.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            std::io::Write::write_all(&mut out, &buf).unwrap();
        }
        read_docx(&out.finish().unwrap().into_inner()).unwrap()
    }

    #[test]
    fn text_runs_and_tabs_survive_word() {
        let mut d = Document::from_text("Erster Absatz\tmit Tab.\n");
        d.els.push(El::Code(Code::AttrOn(Attr::Bold)));
        d.els.extend("fett".chars().map(El::Ch));
        d.els.push(El::Code(Code::AttrOff(Attr::Bold)));
        d.els.push(El::Code(Code::HRt));
        // a custom tab set: right tab at 4", decimal at 5.5"
        d.els.push(El::Code(Code::TabSet(TabSet {
            relative: true,
            stops: vec![
                TabStop { pos: 4800, kind: TabKind::Right, dot_leader: true },
                TabStop { pos: 6600, kind: TabKind::Decimal, dot_leader: false },
            ],
        })));
        d.els.extend("Preis\t12,50\n".chars().map(|c| if c == '\n' { El::Code(Code::HRt) } else if c == '\t' { El::Code(Code::Tab) } else { El::Ch(c) }));
        let r = without_stream(&d);
        assert_eq!(r.plain_text(0, r.len()).trim_end(), d.plain_text(0, d.len()).trim_end());
        assert!(r.els.contains(&El::Code(Code::AttrOn(Attr::Bold))));
        let ts = r.els.iter().find_map(|e| match e { El::Code(Code::TabSet(t)) if t.stops.iter().any(|s| s.kind == TabKind::Right) => Some(t.clone()), _ => None });
        let ts = ts.expect("custom tab set comes back");
        assert!(ts.stops.iter().any(|s| s.kind == TabKind::Right && s.dot_leader));
        assert!(ts.stops.iter().any(|s| s.kind == TabKind::Decimal));
    }
}
