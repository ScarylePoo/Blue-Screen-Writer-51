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
    if s.is_empty() { s } else { format!("<w:rPr>{s}</w:rPr>") }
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

/// Placeholder for the header/footer references in section breaks.
const SECT_REFS: &str = "\u{1}SECTREFS\u{1}";

/// Word makes the columns in front of a continuous section break equally
/// long.  A document with newspaper columns that are not balanced says
/// so in its settings (one setting for the whole document: with both
/// kinds in it, the balanced ones win).
fn no_balance_xml(doc: &Document) -> &'static str {
    let has = |k: ColKind| doc.els.iter().any(|e| matches!(e, El::Code(Code::ColDef { kind, .. }) if *kind == k));
    if has(ColKind::Newspaper) && !has(ColKind::Balanced) { "<w:compat><w:noColumnBalance/></w:compat>" } else { "" }
}

/// `<w:sectPr>` with page size and margins (and newspaper columns).
fn sect_pr(doc: &Document, refs: &str, parts: &mut Parts, cols: Option<&[(i32, i32)]>) -> String {
    let init = &doc.init;
    let sep = parts.col_sep;
    let (pw, ph, orient) = crate::fmtdocx::page_size(doc);
    // what the pages of this section ask for (docxpage.rs): the first
    // `w:sectPr` of a section that a [HPg] starts begins a page, and it
    // alone holds what is for its first page
    let px = if parts.sect_used { None } else { parts.sect_plan.get(parts.sect_no).copied() };
    let center = parts.sect_plan.get(parts.sect_no).is_some_and(|s| s.center);
    let continuous = parts.sections > 0 && (parts.sect_used || parts.sect_no == 0);
    let first = parts.sections == 0;
    parts.sect_used = true;
    // (the number the document starts with: in its first section only,
    // or every section would start with it again)
    let (num, valign) = {
        let x = crate::fmtdocx::pg_num_xml(doc);
        let (n, v) = match x.find("<w:vAlign") {
            Some(k) => (x[..k].to_string(), x[k..].to_string()),
            None => (x, String::new()),
        };
        let n = if first {
            n
        } else {
            let n = match (n.find(" w:start=\""), px.and_then(|s| s.number)) {
                (Some(a), own) => {
                    let b = n[a + 10..].find('"').map_or(n.len(), |q| a + 10 + q + 1);
                    format!("{}{}{}", &n[..a], own.map_or(String::new(), |v| format!(" w:start=\"{v}\"")), &n[b..])
                }
                (None, Some(v)) if n.is_empty() => format!("<w:pgNumType w:start=\"{v}\"/>"),
                (None, Some(v)) => n.replacen("/>", &format!(" w:start=\"{v}\"/>"), 1),
                (None, None) => n,
            };
            if n == "<w:pgNumType/>" { String::new() } else { n }
        };
        (n, if center && v.is_empty() { String::from("<w:vAlign w:val=\"center\"/>") } else { v })
    };
    let (first_refs, title) = match px.map(|s| s.suppress).filter(|b| *b != 0) {
        Some(b) => (crate::docxpage::first_mark(b), "<w:titlePg/>"),
        None => (String::new(), ""),
    };
    let lnnum = crate::fmtdocx::ln_num_xml(doc) + &num;
    let pgb = crate::borders::pg_borders_xml(doc);
    let ty = if continuous { "<w:type w:val=\"continuous\"/>" } else { "" };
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
    let sect = sect_pr(doc, SECT_REFS, parts, cols);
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

static BM_ID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);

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
    parts.sect_plan = crate::docxpage::plan(&els);
    (parts.sect_no, parts.sect_used, parts.sect_main) = (0, false, els.as_ptr() as usize);
    let body = body_xml(doc, &els, parts);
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
        refs.push_str(&format!("<w:{tag} w:type=\"{ty}\" r:id=\"rIdHF{k}\"/>"));
    }
    let final_cols = parts.final_cols.clone();
    let sect = sect_pr(doc, &refs, parts, final_cols.as_deref());
    let body = format!("{}{sect}", body.replace(SECT_REFS, &refs));
    // (the header and footer of first pages with a [Suppress])
    let body = crate::docxpage::resolve_first(doc, &body, &plain_hf, &mut parts.hf);
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:document xmlns:w=\"{W_NS}\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" {}><w:body>{body}</w:body></w:document>",
        crate::gfxdocx::NS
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
    let mut pf = ParaFmt { just: init.justify, left: init.left, right: init.right, spacing: init.line_spacing, tabs: init.tabs.clone(), par: (0, 0, 0, 100) };
    for e in &doc.initial_codes {
        if let El::Code(c) = e {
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
                        if !body.is_empty() {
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
                    let lead: Vec<El> = [El::Code(Code::LineSpacing(pf.spacing)), El::Code(Code::Font(st_font.clone()))].into_iter().chain(attrs.iter().map(|a| El::Code(Code::AttrOn(a)))).collect();
                    body.push_str(&table_xml(doc, els, &t, parts, (pf.just, pf.left, pf.right), &lead));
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
            ppr.push_str(&format!("<w:numPr><w:ilvl w:val=\"{}\"/><w:numId w:val=\"{}\"/></w:numPr>", l - 1, id + 1));
        }
        fps.scan(&els[i..j]);
        let (ppr_pre, ppr_mid) = fps.ppr(any_hyph);
        ppr.push_str(&ppr_pre);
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
                if t.kind != TabKind::Left || t.dot_leader || twips(pos) != 720 * n {
                    plain_half_inch = false;
                }
                let val = match t.kind {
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
        let line = 240 * pf.spacing / 100;
        ppr.push_str(&ppr_mid);
        // [Para Spacing]: the room after the paragraph, of its line height
        let after = (st_font.size_cpt as i64 / 5 * pf.spacing as i64 / 100 * (pf.par.3 as i64 - 100).max(0) / 100) as i32;
        ppr.push_str(&format!("<w:spacing w:before=\"0\" w:after=\"{after}\" w:line=\"{line}\" w:lineRule=\"auto\"/>"));
        // Indent: margins differing from the section margins, plus a
        // leading [->Indent] / [->Indent<-]
        let mut ind_left = pf.left - init.left;
        let mut ind_right = pf.right - init.right;
        let mut hanging = 0;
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
                    _ => break,
                }
                k += 1;
            }
            if indents > 0 {
                ind_left += indents * 600;
                if dbl {
                    ind_right += indents * 600;
                }
            } else if k < j {
                // "[Indent]…" after margin release handled above; a
                // paragraph starting with [<-Mar Rel] then text: hanging
            }
            if k > i && matches!(els[k.saturating_sub(1)], El::Code(Code::MarRel)) && indents == 0 {
                hanging = 600;
            }
        }
        if numbered {
            // the list level supplies the indent
            ind_left = pf.left - init.left;
            ind_right = pf.right - init.right;
            hanging = 0;
        }
        // paragraph margins and first line indent
        ind_left += pf.par.0;
        ind_right += pf.par.1;
        let first = if hanging == 0 && !numbered { pf.par.2 } else { 0 };
        if ind_left != 0 || ind_right != 0 || hanging != 0 || first != 0 {
            let h = if hanging > 0 {
                format!(" w:hanging=\"{}\"", twips(hanging))
            } else if first > 0 {
                format!(" w:firstLine=\"{}\"", twips(first))
            } else if first < 0 {
                format!(" w:hanging=\"{}\"", twips(-first))
            } else {
                String::new()
            };
            ppr.push_str(&format!("<w:ind w:left=\"{}\" w:right=\"{}\"{h}/>", twips(ind_left), twips(ind_right)));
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
                        Code::Tab => {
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
                            let paras: String = t
                                .split('\n')
                                .map(|l| format!("<w:p><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>", xml_esc(l)))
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
                            let id = BM_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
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
                        Code::HeadFoot { which, occ, els: hels } => {
                            if *occ != Occurrence::Discontinue && !parts.hf.iter().any(|(w, o, _)| *w == *which || (*w < 2) == (*which < 2) && *o == *occ) {
                                parts.nested += 1;
                                let x = body_xml(doc, hels, parts);
                                parts.nested -= 1;
                                parts.hf.push((*which, *occ, x));
                            }
                        }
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
                    let sect = sect_pr(doc, SECT_REFS, parts, None);
                    parts.sections += 1;
                    (parts.sect_no, parts.sect_used) = (next, false);
                    end_section(&mut body, &sect);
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
/// `at`: the justification and the left and right margin in force where
/// the table starts.  A cell starts with the justification the text
/// before it ended with (a `[Just]` holds until the next one, through the
/// cells: so a 5.1 file gives every cell its own), and each cell is
/// written by itself: it gets that justification in front.  The margins:
/// a table stands between those in force, which are not those of the
/// page when a `[L/R Mar]` further down changed them.
/// `lead`: the line spacing, font and attributes in force there, as codes.
fn table_xml(doc: &Document, els: &[El], t: &crate::tables::Table, parts: &mut Parts, at: (Justify, i32, i32), lead: &[El]) -> String {
    let opt = crate::tables::opt_at(els, t.def);
    let look = crate::fmt_build::table_look(els, t);
    let fill = crate::fmt_build::gray_hex(opt.gray);
    let fx = crate::tables::tblx::Info::of(els, t);
    // lines with colours and styles of 6.x, fills with colours and patterns
    let pens = if fx.plain { vec![] } else { crate::tables::tblx::resolved(els, t, &fx) };
    let mut cols = t.cols.clone();
    let mut pr = String::from("<w:tblW w:w=\"0\" w:type=\"auto\"/>");
    let (mut just, ml, mr) = at;
    let moved = (ml, mr) != (doc.init.left, doc.init.right);
    let ind = if ml != doc.init.left { format!("<w:tblInd w:w=\"{}\" w:type=\"dxa\"/>", twips(ml - doc.init.left)) } else { String::new() };
    match opt.pos {
        TblPos::Left => pr.push_str(&ind),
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
        TblPos::Set(x) => pr.push_str(&format!("<w:tblInd w:w=\"{}\" w:type=\"dxa\"/>", twips(x - doc.init.left))),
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
            // (the justification this cell starts with, and the one it leaves)
            let cell_just = just;
            if let Some(j) = els[a..b].iter().rev().find_map(|e| if let El::Code(Code::Just(j)) = e { Some(*j) } else { None }) {
                just = j;
            }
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
            let cell_els: Vec<El> = lead.iter().cloned().chain(std::iter::once(El::Code(Code::Just(cell_just)))).chain(els[a..b].iter().cloned()).collect();
            let inner = body_xml(doc, &cell_els, parts);
            x.push_str(if inner.is_empty() { "<w:p/>" } else { &inner });
            x.push_str("</w:tc>");
        }
        x.push_str("</w:tr>");
    }
    x.push_str("</w:tbl>");
    x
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
        _ => {}
    }
}

fn styles_xml(doc: &Document) -> String {
    let f = xml_esc(&doc.init.font.name);
    let sz = doc.init.font.size_cpt / 50;
    let lang = crate::fmtdocx::doc_lang(doc);
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:styles xmlns:w=\"{W_NS}\"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii=\"{f}\" w:hAnsi=\"{f}\" w:cs=\"{f}\" w:eastAsia=\"{f}\"/><w:sz w:val=\"{sz}\"/><w:szCs w:val=\"{sz}\"/><w:lang w:val=\"{lang}\"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr></w:pPrDefault></w:docDefaults><w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/><w:qFormat/></w:style><w:style w:type=\"character\" w:styleId=\"Hyperlink\"><w:name w:val=\"Hyperlink\"/><w:uiPriority w:val=\"99\"/><w:unhideWhenUsed/><w:rPr><w:color w:val=\"0563C1\" w:themeColor=\"hyperlink\"/><w:u w:val=\"single\"/></w:rPr></w:style>{}</w:styles>",
        crate::docx_styles::styles_xml(doc)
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
            let mut x = format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:{root} {ns}>{}", sep(kind));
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
            let x = format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:{tag} {ns}>{body}</w:{tag}>");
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
        let settings = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:settings {ns}>{}<w:defaultTabStop w:val=\"720\"/>{}{}</w:settings>",
            format!("{}{}{}", crate::pagex::settings_xml(doc).0, if even_odd { "<w:evenAndOddHeaders/>" } else { "" }, if doc.track { "<w:trackRevisions/>" } else { "" }),
            format!("{}{}", crate::fmtdocx::settings_xml(doc), crate::pagex::settings_xml(doc).1),
            crate::notes::settings_xml(doc) + no_balance_xml(doc)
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
            ("word/styles.xml".into(), styles_xml(doc)),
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
    let styles = read_part("word/styles.xml");
    let numbering = read_part("word/numbering.xml");
    // (what the file says of its fonts chooses the substitute for one that
    // is not installed)
    if let Some(t) = read_part("word/fontTable.xml") {
        crate::fonts::note_font_table(&t);
    }
    // (the lists in notes, headers and footers: each kind counts for itself)
    let wnum = numbering.as_deref().map(crate::docx_styles::read_numbering).unwrap_or_default();
    let mut notes: std::collections::HashMap<(bool, String), Vec<El>> = Default::default();
    for (part, tag, foot) in [("word/footnotes.xml", "footnote", true), ("word/endnotes.xml", "endnote", false)] {
        if let Some(x) = read_part(part) {
            let mut lists = crate::docx_styles::ListState::default();
            for (id, inner) in elements_with_id(&x, tag) {
                let mut d = parse_nested_xml(&wrap_body(&inner), styles.as_deref(), &wnum, &mut lists);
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
            comments.insert(id, cd.plain_text(0, cd.len()).trim_end_matches('\n').to_string());
        }
    }
    let rels0 = read_part("word/_rels/document.xml.rels").unwrap_or_default();
    let body_xml_conv = crate::gfxdocx::convert_drawings(&docxml, &rels0, media, styles.as_deref());
    let mut d = parse_document_xml_full(&body_xml_conv, styles.as_deref(), numbering.as_deref(), &notes, &comments, true);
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
    // headers / footers referenced from the (last) section
    let rels = read_part("word/_rels/document.xml.rels").unwrap_or_default();
    let mut hf: Vec<El> = vec![];
    let mut wms: Vec<(u8, Occurrence, Vec<El>)> = vec![];
    let has_even = docxml.contains("w:type=\"even\"");
    for (tag, base) in [("headerReference", 0u8), ("footerReference", 2u8)] {
        for t in tags(&docxml, tag) {
            let ty = attr_in(&t, "w:type").unwrap_or_else(|| "default".into());
            let Some(rid) = attr_in(&t, "r:id") else { continue };
            let occ = match ty.as_str() {
                "even" => Occurrence::Even,
                "first" => continue,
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
                let hd = parse_nested_xml(&wrap_body(&x), styles.as_deref(), &wnum, &mut Default::default());
                let mut els = hd.els;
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
        self.num = num.and_then(|v| v.parse().ok()).unwrap_or(1);
        if let Some(sp) = space.and_then(|v| v.parse::<i32>().ok()) {
            self.space = wpu_from_twips(sp);
        }
    }
    fn col(&mut self, w: Option<String>, space: Option<String>) {
        let w = w.and_then(|v| v.parse::<i32>().ok()).map(wpu_from_twips).unwrap_or(0);
        let sp = space.and_then(|v| v.parse::<i32>().ok()).map(wpu_from_twips).unwrap_or(0);
        self.widths.push((w, sp));
    }
    fn margins(&mut self, l: Option<String>, r: Option<String>) {
        let f = |v: Option<String>| v.and_then(|v| v.parse::<i32>().ok()).map(wpu_from_twips);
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
    /// A new paragraph/table begins: a section that ended with the
    /// previous paragraph is closed.
    fn next_section(&mut self, d: &mut Document) {
        if let Some(on) = self.ended.take() {
            if on {
                d.els.push(El::Code(Code::ColOff));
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
    parse_document_xml_lists(xml, styles, &wnum, &mut crate::docx_styles::ListState::default(), notes, comments, with_styles)
}

/// The text of a note, header or footer (`parse_document_xml`) with the
/// lists of numbering.xml; `lists` counts them from one such text to the
/// next, as Word does.
fn parse_nested_xml(xml: &str, styles: Option<&str>, wnum: &crate::docx_styles::WNumbering, lists: &mut crate::docx_styles::ListState) -> Document {
    lists.new_text();
    parse_document_xml_lists(xml, styles, wnum, lists, &Default::default(), &Default::default(), false)
}

/// `parse_document_xml_full` with the lists read and their state.
fn parse_document_xml_lists(
    xml: &str,
    styles: Option<&str>,
    wnum: &crate::docx_styles::WNumbering,
    lists: &mut crate::docx_styles::ListState,
    notes: &std::collections::HashMap<(bool, String), Vec<El>>,
    comments: &std::collections::HashMap<String, String>,
    with_styles: bool,
) -> Document {
    let wstyles = match styles {
        Some(s) if with_styles => crate::docx_styles::read_word_styles(s),
        _ => Default::default(),
    };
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
                        if let Some(v) = get_attr(&e, b"val").and_then(|v| v.parse::<u32>().ok()) {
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
    d.init.font = base_font.clone();

    let mut r = Reader::from_str(xml);
    let mut in_rpr = false;
    let mut in_ppr = false;
    let mut in_t = false;
    let mut run = RState::default();
    let mut cur_attrs = AttrSet::default();
    let mut cur_font = base_font.clone();
    let mut para_jc: Option<Justify> = None;
    // where the paragraph begins; its `w:ind w:firstLine`, `w:spacing
    // w:after` and `w:line` (twips); `[First Ln Ind]` and `[Para Spacing]`
    // in effect
    let mut par_at = 0usize;
    let mut par_want = (0i32, 0i32, 240i32);
    let mut par_cur = (0i32, 100u32);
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
    let (mut trows, mut tcol, mut tcol_next) = (0usize, 0usize, 0usize);
    // w:tblInd counts from the left margin, which stands at the end of the file
    let left_margin = xml.find("<w:pgMar").and_then(|i| {
        let tag = &xml[i..xml[i..].find('>').map(|k| i + k).unwrap_or(xml.len())];
        let v = tag.split("w:left=\"").nth(1)?;
        v[..v.find('"')?].parse::<i32>().ok().map(wpu_from_twips)
    });
    let mut sect_seen = false;
    // sections with <w:cols> → [Col Def][Col On] … [Col Off]
    let mut sect = SectCols::default();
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
    let sync_cstyle = |d: &mut Document, open: &mut Option<String>, want: Option<String>| {
        if *open != want {
            if let Some(o) = open.take() {
                d.els.push(El::Code(Code::StyleOff(o)));
            }
            if let Some(w) = want {
                d.els.push(El::Code(Code::StyleOn(w.clone())));
                *open = Some(w);
            }
        }
    };
    // print colour: a [Color] code wherever the runs' w:color changes
    let cur_color = std::cell::Cell::new(0u32);
    // not checked (w:noProof): a [Speller/Grammatik:Off] code where it begins, :On where it ends
    let cur_noproof = std::cell::Cell::new(false);
    let set_run_attrs = |d: &mut Document, cur: &mut AttrSet, cur_font: &mut FontSpec, rs: &RState, base: &FontSpec| {
        let color = rs.color.unwrap_or(0);
        if color != cur_color.get() {
            let (r, g, b) = crate::pcolor::from_rgb(color);
            d.els.push(El::Code(Code::Fmt(crate::fmt::Fmt::Color(r, g, b))));
            cur_color.set(color);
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
        want.set(Attr::Hidden, rs.vanish);
        let font = FontSpec {
            name: rs.font.clone().unwrap_or_else(|| base.name.clone()),
            size_cpt: rs.sz.map(|s| s * 50).unwrap_or(base.size_cpt),
        };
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
                        sect.next_section(&mut d);
                        first_para = false;
                        para_jc = None;
                        par_at = d.els.len();
                        par_want = (0, 0, 240);
                        para_tabs.clear();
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
                    b"pStyle" if in_ppr => p_style = get_attr(e, b"val"),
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
                                tin.pad[side] = num(b"w").map(wpu_from_twips);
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
                        // small indents only line the cell text up with the margin
                        let ind = get_attr(e, b"w").and_then(|v| v.parse::<i32>().ok()).map(wpu_from_twips).unwrap_or(0);
                        if ind.abs() > 150 && tin.pos.is_none() && get_attr(e, b"type").as_deref().unwrap_or("dxa") == "dxa" {
                            tin.pos = Some(TblPos::Set((left_margin.unwrap_or(d.init.left) + ind).max(0)));
                        }
                    }
                    b"trHeight" if depth_tbl == 1 && trows > 0 => {
                        // (only an exact height is a fixed one)
                        if let (Some("exact"), Some(h)) = (get_attr(e, b"hRule").as_deref(), get_attr(e, b"val").and_then(|v| v.parse::<i32>().ok())) {
                            tin.rows.entry(trows - 1).or_default().height = Some(wpu_from_twips(h).max(60));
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
                    b"ind" if in_ppr && depth_tbl == 0 && !wpb.in_mark => {
                        par_want.0 = get_attr(e, b"firstLine").and_then(|v| v.parse::<i32>().ok()).map(wpu_from_twips).unwrap_or(0);
                    }
                    b"spacing" if in_ppr && depth_tbl == 0 && !wpb.in_mark => {
                        par_want.1 = get_attr(e, b"after").and_then(|v| v.parse::<i32>().ok()).unwrap_or(0);
                        if get_attr(e, b"lineRule").as_deref().unwrap_or("auto") == "auto" {
                            par_want.2 = get_attr(e, b"line").and_then(|v| v.parse::<i32>().ok()).filter(|l| *l > 0).unwrap_or(240);
                        }
                    }
                    b"r" if !is_empty => {
                        run = RState::default();
                        if !pending_ppr_done {
                            pending_ppr_done = true;
                            if para_tabs != cur_tabs {
                                let ts = if para_tabs.is_empty() {
                                    d.init.tabs.clone()
                                } else {
                                    // Word continues with default stops every 0.5" after the last one
                                    let mut stops = para_tabs.clone();
                                    stops.sort_by_key(|t| t.pos);
                                    let last = stops.last().map(|t| t.pos).unwrap_or(0);
                                    let mut p = (last / 600 + 1) * 600;
                                    while p <= 9600 {
                                        stops.push(TabStop { pos: p, kind: TabKind::Left, dot_leader: false });
                                        p += 600;
                                    }
                                    TabSet { stops, relative: true }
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
                        }
                    }
                    b"rPr" if !is_empty && !in_ppr => in_rpr = true,
                    n if in_rpr && attr_of(n).is_some() => match attr_of(n).unwrap() {
                        "b" => run.b = toggle_on(e),
                        "i" => run.i = toggle_on(e),
                        "u" => {
                            run.u = match get_attr(e, b"val").as_deref() {
                                Some("none") | Some("0") => None,
                                Some("double") => Some(true),
                                _ => Some(false),
                            }
                        }
                        "strike" => run.strike = toggle_on(e),
                        "smallCaps" => run.smallcaps = toggle_on(e),
                        "vertAlign" => match get_attr(e, b"val").as_deref() {
                            Some("superscript") => run.sup = true,
                            Some("subscript") => run.sub = true,
                            _ => {}
                        },
                        "rFonts" => run.font = get_attr(e, b"ascii").or_else(|| get_attr(e, b"hAnsi")),
                        // (the size of a drop cap comes from its [Drop Cap] code)
                        "sz" if !drop_para => run.sz = get_attr(e, b"val").and_then(|v| v.parse().ok()),
                        "vanish" => run.vanish = toggle_on(e),
                        "noProof" => run.noproof = toggle_on(e),
                        // (not the gray our own watermark text is written in)
                        "color" => {
                            run.color = get_attr(e, b"val").and_then(|v| u32::from_str_radix(&v, 16).ok().filter(|_| v.len() == 6)).filter(|c| *c != crate::page::WATERMARK_GRAY as u32 * 0x010101)
                        }
                        _ => {}
                    },
                    b"t" if !is_empty => {
                        in_t = true;
                        let want = run.rstyle.clone().and_then(|id| use_style(&mut d, &id, true, &base_font));
                        sync_cstyle(&mut d, &mut cstyle_open, want);
                        set_run_attrs(&mut d, &mut cur_attrs, &mut cur_font, &run, &base_font);
                    }
                    b"tab" if in_ppr => {
                        // a tab stop (position relative to the paragraph's left edge)
                        let pos = get_attr(e, b"pos").and_then(|v| v.parse::<i64>().ok()).map(|t| (t * 1200 / 1440) as i32);
                        let kind = match get_attr(e, b"val").as_deref() {
                            Some("center") => Some(TabKind::Center),
                            Some("right") | Some("end") => Some(TabKind::Right),
                            Some("decimal") => Some(TabKind::Decimal),
                            Some("left") | Some("start") | None => Some(TabKind::Left),
                            _ => None, // clear, bar, num
                        };
                        if let (Some(pos), Some(kind)) = (pos, kind) {
                            if pos > 0 {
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
                        if !pending_ppr_done {
                            pending_ppr_done = true;
                            if para_tabs != cur_tabs {
                                let ts = if para_tabs.is_empty() {
                                    d.init.tabs.clone()
                                } else {
                                    // Word continues with default stops every 0.5" after the last one
                                    let mut stops = para_tabs.clone();
                                    stops.sort_by_key(|t| t.pos);
                                    let last = stops.last().map(|t| t.pos).unwrap_or(0);
                                    let mut p = (last / 600 + 1) * 600;
                                    while p <= 9600 {
                                        stops.push(TabStop { pos: p, kind: TabKind::Left, dot_leader: false });
                                        p += 600;
                                    }
                                    TabSet { stops, relative: true }
                                };
                                d.els.push(El::Code(Code::TabSet(ts)));
                                cur_tabs = para_tabs.clone();
                            }
                            let j = para_jc.unwrap_or(Justify::Left);
                            if j != cur_just {
                                d.els.push(El::Code(Code::Just(j)));
                                cur_just = j;
                            }
                        }
                        let target = match get_attr(e, b"anchor") {
                            Some(a) if get_attr(e, b"id").is_none() => format!("#{a}"),
                            _ => format!("\u{0}rid:{}", get_attr(e, b"id").unwrap_or_default()),
                        };
                        d.els.push(El::Code(Code::Link(target)));
                    }
                    b"bookmarkStart" => {
                        if !pending_ppr_done {
                            pending_ppr_done = true;
                            if para_tabs != cur_tabs {
                                let ts = if para_tabs.is_empty() {
                                    d.init.tabs.clone()
                                } else {
                                    // Word continues with default stops every 0.5" after the last one
                                    let mut stops = para_tabs.clone();
                                    stops.sort_by_key(|t| t.pos);
                                    let last = stops.last().map(|t| t.pos).unwrap_or(0);
                                    let mut p = (last / 600 + 1) * 600;
                                    while p <= 9600 {
                                        stops.push(TabStop { pos: p, kind: TabKind::Left, dot_leader: false });
                                        p += 600;
                                    }
                                    TabSet { stops, relative: true }
                                };
                                d.els.push(El::Code(Code::TabSet(ts)));
                                cur_tabs = para_tabs.clone();
                            }
                            let j = para_jc.unwrap_or(Justify::Left);
                            if j != cur_just {
                                d.els.push(El::Code(Code::Just(j)));
                                cur_just = j;
                            }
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
                        if !pending_ppr_done {
                            pending_ppr_done = true;
                            if para_tabs != cur_tabs {
                                let ts = if para_tabs.is_empty() {
                                    d.init.tabs.clone()
                                } else {
                                    // Word continues with default stops every 0.5" after the last one
                                    let mut stops = para_tabs.clone();
                                    stops.sort_by_key(|t| t.pos);
                                    let last = stops.last().map(|t| t.pos).unwrap_or(0);
                                    let mut p = (last / 600 + 1) * 600;
                                    while p <= 9600 {
                                        stops.push(TabStop { pos: p, kind: TabKind::Left, dot_leader: false });
                                        p += 600;
                                    }
                                    TabSet { stops, relative: true }
                                };
                                d.els.push(El::Code(Code::TabSet(ts)));
                                cur_tabs = para_tabs.clone();
                            }
                            let j = para_jc.unwrap_or(Justify::Left);
                            if j != cur_just {
                                d.els.push(El::Code(Code::Just(j)));
                                cur_just = j;
                            }
                        }
                        let url = get_attr(e, b"instr").as_deref().and_then(hyperlink_instr);
                        fld_links.push(url.is_some());
                        if let Some(u) = url {
                            d.els.push(El::Code(Code::Link(u)));
                        }
                        let bar = get_attr(e, b"instr").as_deref().and_then(field_fmt);
                        fld_bars.push(bar.is_some());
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
                        if let (Some(at), Some(w)) = (tbl_def_at, get_attr(e, b"w").and_then(|v| v.parse::<i32>().ok())) {
                            if let El::Code(Code::TblDef { cols }) = &mut d.els[at] {
                                cols.push(wpu_from_twips(w));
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
                        if let Some(w) = get_attr(e, b"w").and_then(|v| v.parse::<i32>().ok()) {
                            d.init.page_width = wpu_from_twips(w);
                        }
                        if let Some(h) = get_attr(e, b"h").and_then(|v| v.parse::<i32>().ok()) {
                            d.init.page_height = wpu_from_twips(h);
                        }
                    }
                    b"pgMar" if !sect_seen => {
                        let g = |k: &[u8]| get_attr(e, k).and_then(|v| v.parse::<i32>().ok()).map(wpu_from_twips);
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
                b"tblPr" | b"tcPr" if depth_tbl == 1 => tctx = TblCtx::None,
                b"tblBorders" | b"tblCellMar" if matches!(tctx, TblCtx::TblBorders | TblCtx::TblCellMar) => tctx = TblCtx::TblPr,
                b"tcBorders" if tctx == TblCtx::TcBorders => tctx = TblCtx::TcPr,
                b"pBdr" => wpb.in_bdr = false,
                b"pPr" if in_ppr => {
                    in_ppr = false;
                    if depth_tbl == 0 {
                        wpb.close(&mut d);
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
                            d.els.push(El::Code(Code::StyleOn(name.clone())));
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
                    if depth_tbl == 0 {
                        wpb.close(&mut d);
                    }
                    // first line indent, and the room after the paragraph
                    // as paragraph spacing (of its line height)
                    if depth_tbl == 0 && num_id.is_none() && par_at <= d.els.len() {
                        let first = par_want.0.max(0);
                        let space = if par_want.1 > 0 { (100 + par_want.1 as i64 * 100 / par_want.2.max(120) as i64).clamp(100, 2000) as u32 } else { 100 };
                        if space.abs_diff(par_cur.1) > 2 {
                            d.els.insert(par_at, El::Code(Code::Fmt(crate::fmt::Fmt::ParaSpacing(space))));
                            par_cur.1 = space;
                        }
                        if first != par_cur.0 {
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
                    sync_cstyle(&mut d, &mut cstyle_open, None);
                    if let Some(n) = para_open.take() {
                        d.els.push(El::Code(Code::StyleOff(n)));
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
    sect.next_section(&mut d);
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
        assert!(xml.contains("<w:tbl><w:tblPr><w:tblW w:w=\"0\" w:type=\"auto\"/><w:tblBorders><w:top w:val=\"double\""), "{xml}");
        assert!(xml.contains("<w:tblCellMar><w:left w:w=\"115\" w:type=\"dxa\"/><w:right w:w=\"115\" w:type=\"dxa\"/></w:tblCellMar>"), "{xml}");
        assert!(xml.contains("<w:tr><w:tc><w:tcPr><w:tcW w:w=\"2880\" w:type=\"dxa\"/></w:tcPr>"), "{xml}");
        assert!(!xml.contains("tcBorders") && !xml.contains("w:shd") && !xml.contains("tblHeader") && !xml.contains("tblInd"), "{xml}");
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
        assert!(no_balance_xml(&columns_doc(ColKind::Newspaper)).contains("noColumnBalance"));
        assert_eq!(no_balance_xml(&d), "");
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
