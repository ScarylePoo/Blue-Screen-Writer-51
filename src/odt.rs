//! OpenDocument Text import and export: `.odt` (zip package), `.ott`
//! (template, same package) and `.fodt` (flat single-file XML).
//!
//! Writing mirrors docx.rs: the WP code stream is cut into paragraphs at
//! `[HRt]`/`[HPg]`, paragraph formatting becomes automatic paragraph styles
//! (`P1`, `P2`, … deduplicated), attributes/fonts become automatic text
//! styles (`T1`, …) used by `text:span`.  Headers/footers live in the master
//! page in styles.xml, so their automatic styles are written there with an
//! `M` prefix (which also keeps names unique in a flat .fodt).
//!
//! Reading builds a small DOM (namespace prefixes canonicalised), resolves
//! styles (default style → parent chain → style; spans nest) and produces a
//! balanced, normalized code stream like the .docx / RTF readers.


use crate::doc::*;
use crate::fmt::{Border, Fmt};
use crate::notes::NoteOpts;
use quick_xml::Reader;
use quick_xml::events::Event;
use std::collections::{BTreeSet, HashMap};
use std::io::{Read, Write};

const MIME: &str = "application/vnd.oasis.opendocument.text";
const MIME_OTT: &str = "application/vnd.oasis.opendocument.text-template";

const NS: &[(&str, &str)] = &[
    ("office", "urn:oasis:names:tc:opendocument:xmlns:office:1.0"),
    ("style", "urn:oasis:names:tc:opendocument:xmlns:style:1.0"),
    ("text", "urn:oasis:names:tc:opendocument:xmlns:text:1.0"),
    ("table", "urn:oasis:names:tc:opendocument:xmlns:table:1.0"),
    ("draw", "urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"),
    ("fo", "urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"),
    ("xlink", "http://www.w3.org/1999/xlink"),
    ("dc", "http://purl.org/dc/elements/1.1/"),
    ("meta", "urn:oasis:names:tc:opendocument:xmlns:meta:1.0"),
    ("number", "urn:oasis:names:tc:opendocument:xmlns:datastyle:1.0"),
    ("svg", "urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0"),
];

fn ns_decls() -> String {
    NS.iter().map(|(p, u)| format!(" xmlns:{p}=\"{u}\"")).collect()
}

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        o.push_str(&esc_char(c));
    }
    o
}

fn esc_char(c: char) -> String {
    match c {
        '&' => "&amp;".into(),
        '<' => "&lt;".into(),
        '>' => "&gt;".into(),
        '"' => "&quot;".into(),
        c if (c as u32) < 0x20 && c != '\t' && c != '\n' && c != '\r' => String::new(),
        '\u{fffe}' | '\u{ffff}' => String::new(),
        c => c.to_string(),
    }
}

/// WPU → "1.2500in".
fn inch(wpu: i32) -> String {
    format!("{:.4}in", wpu as f64 / WPU_PER_INCH as f64)
}

fn pt(cpt: u32) -> String {
    if cpt % 100 == 0 { format!("{}pt", cpt / 100) } else { format!("{}pt", cpt as f64 / 100.0) }
}

// ================================================================= write

#[derive(Clone)]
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
        Code::Fmt(Fmt::ParaLeft(v)) => pf.par.0 = *v,
        Code::Fmt(Fmt::ParaRight(v)) => pf.par.1 = *v,
        Code::Fmt(Fmt::FirstIndent(v)) => pf.par.2 = *v,
        Code::Fmt(Fmt::ParaSpacing(v)) => pf.par.3 = *v,
        _ => {}
    }
}

/// Codes that are pure formatting (not text-like) — as in docx.rs.
fn is_formatting(e: &El) -> bool {
    match e {
        El::Ch(_) => false,
        El::Code(c) => !matches!(
            c,
            Code::Tab | Code::Indent | Code::DblIndent | Code::MarRel | Code::HardSpace | Code::HardHyphen | Code::HRt | Code::HPg
                | Code::Fmt(crate::fmt::Fmt::HardTab(_) | crate::fmt::Fmt::DecTab)
        ),
    }
}

fn size_pct(a: AttrSet) -> u32 {
    if a.has(Attr::ExtraLarge) {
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
    }
}

/// `style:text-properties` attributes for an attribute set + font
/// (relative to the document's base font).  Empty = plain text.
fn text_props(a: AttrSet, font: &FontSpec, base: &FontSpec, fonts: &mut BTreeSet<String>) -> String {
    let mut s = String::new();
    if font.name != base.name && !font.name.is_empty() {
        fonts.insert(font.name.clone());
        let n = esc(&font.name);
        s.push_str(&format!(" style:font-name=\"{n}\" style:font-name-complex=\"{n}\""));
    }
    // Relative sizes (Fine…Extra Large) are written as absolute sizes like
    // docx.rs does — LibreOffice ignores percentages in automatic text
    // styles.  The reader maps exact 60/80/120/150/200 % of the paragraph
    // size in a span back to the attribute.
    let pct = size_pct(a);
    if font.size_cpt != base.size_cpt || pct != 100 {
        let v = pt(font.size_cpt * pct / 100);
        s.push_str(&format!(" fo:font-size=\"{v}\" style:font-size-complex=\"{v}\""));
    }
    if a.has(Attr::Bold) {
        s.push_str(" fo:font-weight=\"bold\" style:font-weight-complex=\"bold\"");
    }
    if a.has(Attr::Italic) {
        s.push_str(" fo:font-style=\"italic\" style:font-style-complex=\"italic\"");
    }
    if a.has(Attr::DblUnderline) {
        s.push_str(" style:text-underline-style=\"solid\" style:text-underline-type=\"double\" style:text-underline-width=\"auto\" style:text-underline-color=\"font-color\"");
    } else if a.has(Attr::Underline) {
        s.push_str(" style:text-underline-style=\"solid\" style:text-underline-width=\"auto\" style:text-underline-color=\"font-color\"");
    }
    if a.has(Attr::Strikeout) {
        s.push_str(" style:text-line-through-style=\"solid\" style:text-line-through-type=\"single\"");
    }
    if a.has(Attr::SmallCaps) {
        s.push_str(" fo:font-variant=\"small-caps\"");
    }
    if a.has(Attr::Superscript) {
        s.push_str(" style:text-position=\"super 58%\"");
    } else if a.has(Attr::Subscript) {
        s.push_str(" style:text-position=\"sub 58%\"");
    }
    if a.has(Attr::Outline) {
        s.push_str(" style:text-outline=\"true\"");
    }
    if a.has(Attr::Shadow) {
        s.push_str(" fo:text-shadow=\"1pt 1pt\"");
    }
    if a.has(Attr::Hidden) {
        s.push_str(" text:display=\"none\"");
    }
    if a.has(Attr::Redline) {
        s.push_str(" fo:color=\"#c00000\"");
    }
    s
}

/// Automatic-style registry (deduplicated by content).
#[derive(Default)]
struct Reg {
    pfx: &'static str,
    map: HashMap<String, String>,
    xml: String,
    n: HashMap<&'static str, usize>,
}

impl Reg {
    /// `rest` is everything after the family attribute, starting with
    /// further attributes or `>`.
    fn get(&mut self, family: &str, letter: &'static str, rest: &str) -> String {
        let key = format!("{family}|{rest}");
        if let Some(n) = self.map.get(&key) {
            return n.clone();
        }
        let c = self.n.entry(letter).or_insert(0);
        *c += 1;
        let name = format!("{}{}{}", self.pfx, letter, c);
        self.xml.push_str(&format!("<style:style style:name=\"{name}\" style:family=\"{family}\"{rest}</style:style>"));
        self.map.insert(key, name.clone());
        name
    }
}

/// Paragraph output with span grouping and ODF whitespace rules.
struct POut {
    xml: String,
    span: Option<String>,
    buf: String,
    last_space: bool,
    s_run: usize,
    s_start: usize,
}

impl POut {
    fn new() -> Self {
        POut { xml: String::new(), span: None, buf: String::new(), last_space: true, s_run: 0, s_start: 0 }
    }
    fn flush(&mut self) {
        if !self.buf.is_empty() {
            match &self.span {
                Some(s) => self.xml.push_str(&format!("<text:span text:style-name=\"{s}\">{}</text:span>", self.buf)),
                None => self.xml.push_str(&self.buf),
            }
            self.buf.clear();
        }
        self.s_run = 0;
    }
    fn style(&mut self, s: Option<String>) {
        if self.span != s {
            self.flush();
            self.span = s;
        }
    }
    fn raw(&mut self, x: &str) {
        self.flush();
        self.xml.push_str(x);
        self.last_space = false;
    }
    fn ch(&mut self, c: char) {
        if c == ' ' {
            if self.last_space {
                self.s_run += 1;
                if self.s_run == 1 {
                    self.s_start = self.buf.len();
                }
                self.buf.truncate(self.s_start);
                if self.s_run == 1 {
                    self.buf.push_str("<text:s/>");
                } else {
                    self.buf.push_str(&format!("<text:s text:c=\"{}\"/>", self.s_run));
                }
            } else {
                self.buf.push(' ');
                self.last_space = true;
            }
        } else {
            self.buf.push_str(&esc_char(c));
            self.last_space = false;
            self.s_run = 0;
        }
    }
    fn number(&mut self) {
        self.buf.push_str("<text:page-number text:select-page=\"current\">1</text:page-number>");
        self.last_space = false;
        self.s_run = 0;
    }
    fn tab(&mut self) {
        self.buf.push_str("<text:tab/>");
        self.last_space = false;
        self.s_run = 0;
    }
    fn finish(mut self) -> String {
        self.flush();
        self.xml
    }
}

struct St {
    attrs: AttrSet,
    font: FontSpec,
    pf: ParaFmt,
    rev: Option<(bool, String, String)>,
    /// open insertion region id
    ins: Option<String>,
}

struct W<'a> {
    doc: &'a Document,
    base: FontSpec,
    pf0: ParaFmt,
    reg: Reg,
    hreg: Reg,
    fonts: BTreeSet<String>,
    changes: String,
    nchange: usize,
    nfoot: usize,
    nend: usize,
    ntable: usize,
    hf: Vec<(u8, Occurrence, String)>,
    /// print colour in effect (`[Color]`, 0 = black)
    color: u32,
    /// footnote / endnote options of the whole document and the number
    /// of the first note
    nopt: [(NoteOpts, u32); 2],
    /// paragraph numbers: the list styles written so far, the definition
    /// in force (None: the one the document starts with), the list style
    /// made from it with what follows the number on each level (true: a
    /// tab), and whether a list of that style stands in the text already
    lists: String,
    nlist: usize,
    list_def: Option<ParNumDef>,
    list_cur: Option<[bool; 8]>,
    list_begun: bool,
}

/// A list style for a paragraph number definition: its eight levels, the
/// number of level n at (n - 1) half inches; `tab[n]`: the text behind a
/// tab at the next half inch, otherwise right behind the number.
fn list_style_xml(name: &str, d: &ParNumDef, tab: &[bool; 8]) -> String {
    let mut x = format!("<text:list-style style:name=\"{name}\">");
    for (k, l) in d.levels.iter().enumerate().take(8) {
        let pos = if tab[k] {
            format!("text:label-followed-by=\"listtab\" text:list-tab-stop-position=\"{0}\" fo:text-indent=\"{1}\" fo:margin-left=\"{0}\"", inch((k as i32 + 1) * 600), inch(-600))
        } else {
            format!("text:label-followed-by=\"nothing\" fo:text-indent=\"0in\" fo:margin-left=\"{}\"", inch(k as i32 * 600))
        };
        let props = format!("<style:list-level-properties text:list-level-position-and-space-mode=\"label-alignment\"><style:list-level-label-alignment {pos}/></style:list-level-properties>");
        match crate::styles::level_parts(l, k + 1) {
            Some((before, after, shown)) => {
                let f = match l.fmt {
                    NumFmt::LowerLetter => "a",
                    NumFmt::UpperLetter => "A",
                    NumFmt::LowerRoman => "i",
                    NumFmt::UpperRoman => "I",
                    // (as LibreOffice writes and reads it)
                    NumFmt::Decimal2 => "01, 02, 03, ...",
                    _ => "1",
                };
                x.push_str(&format!("<text:list-level-style-number text:level=\"{}\" style:num-format=\"{f}\"", k + 1));
                if matches!(l.fmt, NumFmt::LowerLetter | NumFmt::UpperLetter) {
                    // (behind z: aa, bb, cc as we count, not aa, ab, ac)
                    x.push_str(" style:num-letter-sync=\"true\"");
                }
                if !before.is_empty() {
                    x.push_str(&format!(" style:num-prefix=\"{}\"", esc(&before)));
                }
                if !after.is_empty() {
                    x.push_str(&format!(" style:num-suffix=\"{}\"", esc(&after)));
                }
                if shown > 1 {
                    x.push_str(&format!(" text:display-levels=\"{shown}\""));
                }
                if l.start > 1 {
                    x.push_str(&format!(" text:start-value=\"{}\"", l.start));
                }
                x.push_str(&format!(">{props}</text:list-level-style-number>"));
            }
            None => {
                // a bullet (a pattern that is no number: its first character)
                let b = l.text.chars().find(|c| !c.is_whitespace() && *c != '%').unwrap_or('\u{2022}');
                x.push_str(&format!("<text:list-level-style-bullet text:level=\"{}\" text:bullet-char=\"{}\">{props}</text:list-level-style-bullet>", k + 1, esc_char(b)));
            }
        }
    }
    x.push_str("</text:list-style>");
    x
}

/// The page border of the document: its first `[Page Border]` code that
/// draws something (ODF has one border for a page layout).
fn first_page_border(doc: &Document) -> Option<Border> {
    doc.initial_codes.iter().chain(doc.els.iter()).find_map(|e| match e {
        El::Code(Code::Fmt(Fmt::PageBorder(Some(b)))) if !b.is_empty() => Some(*b),
        _ => None,
    })
}

/// Width of a border line in WPU (as `odf_border` writes it).
fn line_wpu(l: LineStyle) -> i32 {
    match l {
        LineStyle::None => 0,
        LineStyle::Single | LineStyle::Dashed | LineStyle::Dotted => 8,
        LineStyle::Double | LineStyle::Thick => 25,
        LineStyle::ExtraThick => 50,
    }
}

/// `style:num-format` of a numbering method (numbers, letters, characters).
fn note_num_format(method: u8) -> &'static str {
    ["1", "a", "*, †, ‡, §, **, ††, ..."][method.min(2) as usize]
}

/// `text:notes-configuration` for footnotes and endnotes: numbering
/// method, first number (`text:start-value` counts from 0) and footnote
/// numbers that start again on every page.
fn notes_config(nopt: &[(NoteOpts, u32); 2]) -> String {
    let (f, fs) = &nopt[0];
    let (e, es) = &nopt[1];
    format!(
        "<text:notes-configuration text:note-class=\"footnote\" style:num-format=\"{}\" text:start-value=\"{}\" text:footnotes-position=\"page\" text:start-numbering-at=\"{}\"/><text:notes-configuration text:note-class=\"endnote\" style:num-format=\"{}\" text:start-value=\"{}\"/>",
        note_num_format(f.method),
        fs.saturating_sub(1),
        if f.per_page { "page" } else { "document" },
        note_num_format(e.method),
        es.saturating_sub(1)
    )
}

fn change_info(author: &str, date: &str) -> String {
    let date = if date.is_empty() { "1970-01-01T00:00:00" } else { date };
    format!("<office:change-info><dc:creator>{}</dc:creator><dc:date>{}</dc:date></office:change-info>", esc(author), esc(date))
}

impl<'a> W<'a> {
    fn reg(&mut self, hdr: bool) -> &mut Reg {
        if hdr { &mut self.hreg } else { &mut self.reg }
    }

    fn tstyle(&mut self, st: &St, hdr: bool) -> Option<String> {
        let mut p = text_props(st.attrs, &st.font, &self.base, &mut self.fonts);
        // print colour (redlined text keeps its red)
        if self.color != 0 && !st.attrs.has(Attr::Redline) {
            p.push_str(&format!(" fo:color=\"#{}\"", crate::pcolor::hex(self.color).to_lowercase()));
        }
        if p.is_empty() { None } else { Some(self.reg(hdr).get("text", "T", &format!("><style:text-properties{p}/>"))) }
    }

    fn open_ins(&mut self, st: &mut St, out: &mut POut, author: &str, date: &str) {
        self.nchange += 1;
        let id = format!("ct{}", self.nchange);
        self.changes.push_str(&format!(
            "<text:changed-region xml:id=\"{id}\" text:id=\"{id}\"><text:insertion>{}</text:insertion></text:changed-region>",
            change_info(author, date)
        ));
        out.raw(&format!("<text:change-start text:change-id=\"{id}\"/>"));
        st.ins = Some(id);
    }

    #[allow(clippy::too_many_arguments)]
    fn deleted(&mut self, els: &[El], st: &mut St, out: &mut POut, hdr: bool, author: &str, date: &str) {
        let mut p = POut::new();
        let mut sk = false;
        self.inline(els, st, &mut p, hdr, true, &mut sk);
        let inner = p.finish();
        if hdr || inner.is_empty() {
            return;
        }
        self.nchange += 1;
        let id = format!("ct{}", self.nchange);
        self.changes.push_str(&format!(
            "<text:changed-region xml:id=\"{id}\" text:id=\"{id}\"><text:deletion>{}<text:p>{inner}</text:p></text:deletion></text:changed-region>",
            change_info(author, date)
        ));
        out.raw(&format!("<text:change text:change-id=\"{id}\"/>"));
    }

    /// Paragraph content (no paragraph-breaking codes in `els`).
    fn inline(&mut self, els: &[El], st: &mut St, out: &mut POut, hdr: bool, del: bool, skipping: &mut bool) {
        let mut k = 0;
        while k < els.len() {
            match &els[k] {
                El::Ch(c) => {
                    *skipping = false;
                    let s = self.tstyle(st, hdr);
                    out.style(s);
                    match c {
                        // (^B, the page number)
                        '\u{2}' => out.number(),
                        '\t' => out.tab(),
                        '\n' | '\r' => out.ch(' '),
                        c => out.ch(*c),
                    }
                }
                El::Code(code) => match code {
                    Code::Indent | Code::DblIndent | Code::MarRel if *skipping => {}
                    Code::Fmt(Fmt::InsertPgNum(style)) => {
                        *skipping = false;
                        let s = self.tstyle(st, hdr);
                        out.style(s);
                        for c in style.replace("^B", "\u{2}").chars() {
                            if c == '\u{2}' { out.number() } else { out.ch(c) }
                        }
                    }
                    Code::Tab | Code::Indent | Code::DblIndent | Code::Fmt(crate::fmt::Fmt::HardTab(_) | crate::fmt::Fmt::DecTab) => {
                        *skipping = false;
                        let s = self.tstyle(st, hdr);
                        out.style(s);
                        out.tab();
                    }
                    Code::MarRel => {}
                    Code::HardSpace | Code::HardHyphen | Code::SoftHyphen => {
                        *skipping = false;
                        let s = self.tstyle(st, hdr);
                        out.style(s);
                        out.ch(match code {
                            Code::HardSpace => '\u{a0}',
                            Code::HardHyphen => '\u{2011}',
                            _ => '\u{ad}',
                        });
                    }
                    // [Date:…]: a date field with a data style of its own
                    Code::DateCode(f) => {
                        *skipping = false;
                        let s = self.tstyle(st, hdr);
                        out.style(s);
                        let german = crate::datefmt51::german(self.doc);
                        let reg = self.reg(hdr);
                        let key = format!("date|{f}");
                        let known = reg.map.get(&key).cloned();
                        let name = known.clone().unwrap_or_else(|| {
                            let c = reg.n.entry("N").or_insert(0);
                            *c += 1;
                            format!("{}N{c}", reg.pfx)
                        });
                        let (style, time) = crate::datefmt51::odf_style(&name, f, german);
                        if known.is_none() {
                            // (in front of the text styles that may use it)
                            reg.xml.push_str(&style);
                            reg.map.insert(key, name.clone());
                        }
                        let tag = if time { "text:time" } else { "text:date" };
                        out.buf.push_str(&format!("<{tag} style:data-style-name=\"{name}\" text:fixed=\"false\">{}</{tag}>", esc(&crate::menus::format_date(f, german))));
                        out.last_space = false;
                        out.s_run = 0;
                    }
                    Code::Note { kind, els: nels } if !hdr && !del => {
                        // (the text of a note starts black)
                        let color = std::mem::take(&mut self.color);
                        let inner = self.body(nels, false);
                        self.color = color;
                        let (class, num, pre) = if *kind == NoteKind::Foot {
                            self.nfoot += 1;
                            ("footnote", self.nfoot, "ftn")
                        } else {
                            self.nend += 1;
                            ("endnote", self.nend, "edn")
                        };
                        // the number as the numbering method shows it
                        let (o, start) = &self.nopt[(*kind == NoteKind::End) as usize];
                        let label = esc(&o.label(start + num as u32 - 1));
                        out.raw(&format!(
                            "<text:note text:id=\"{pre}{num}\" text:note-class=\"{class}\"><text:note-citation>{label}</text:note-citation><text:note-body>{inner}</text:note-body></text:note>"
                        ));
                    }
                    Code::HeadFoot { which, occ, els: hels } if !hdr && !del => {
                        // a watermark has no place in the master page
                        if *occ != Occurrence::Discontinue
                            && *which < HF_WATERMARK
                            && !self.hf.iter().any(|(w, o, _)| *w == *which || (*w < 2) == (*which < 2) && *o == *occ)
                        {
                            let color = std::mem::take(&mut self.color);
                            let x = self.body(hels, true);
                            self.color = color;
                            self.hf.push((*which, *occ, x));
                        }
                    }
                    Code::Comment(s) if !hdr && !del => {
                        let mut x = String::from("<office:annotation>");
                        if !self.doc.summary.author.is_empty() {
                            x.push_str(&format!("<dc:creator>{}</dc:creator>", esc(&self.doc.summary.author)));
                        }
                        let mut at = AttrSet::default();
                        for line in s.split('\n') {
                            let mut p = POut::new();
                            for c in line.chars() {
                                if let Some((a, on)) = crate::comments::attr_mark(c) {
                                    at.set(a, on);
                                    continue;
                                }
                                let props = text_props(at, &self.base, &self.base, &mut self.fonts);
                                p.style(if props.is_empty() { None } else { Some(self.reg(hdr).get("text", "T", &format!("><style:text-properties{props}/>"))) });
                                if c == '\t' { p.tab() } else { p.ch(c) }
                            }
                            x.push_str(&format!("<text:p>{}</text:p>", p.finish()));
                        }
                        x.push_str("</office:annotation>");
                        out.raw(&x);
                    }
                    Code::RevOn { del: true, author, date } if !del => {
                        let e = (k + 1..els.len()).find(|&x| matches!(els[x], El::Code(Code::RevOff { del: true }))).unwrap_or(els.len());
                        st.rev = if e < els.len() { None } else { Some((true, author.clone(), date.clone())) };
                        if let Some(id) = st.ins.take() {
                            out.raw(&format!("<text:change-end text:change-id=\"{id}\"/>"));
                        }
                        self.deleted(&els[k + 1..e], st, out, hdr, author, date);
                        k = e + 1;
                        continue;
                    }
                    Code::RevOn { del: false, author, date } if !del => {
                        if !hdr {
                            if let Some(id) = st.ins.take() {
                                out.raw(&format!("<text:change-end text:change-id=\"{id}\"/>"));
                            }
                            self.open_ins(st, out, author, date);
                        }
                        st.rev = Some((false, author.clone(), date.clone()));
                    }
                    Code::RevOff { del: false } if !del => {
                        if let Some(id) = st.ins.take() {
                            out.raw(&format!("<text:change-end text:change-id=\"{id}\"/>"));
                        }
                        st.rev = None;
                    }
                    Code::AttrOn(a) => st.attrs.set(*a, true),
                    Code::AttrOff(a) => st.attrs.set(*a, false),
                    Code::Fmt(Fmt::Color(r, g, b)) => self.color = crate::pcolor::rgb(*r, *g, *b),
                    other => apply_para(&mut st.pf, &mut st.font, other),
                },
            }
            k += 1;
        }
    }

    /// Paragraphs and tables for a list of elements.
    fn body(&mut self, els: &[El], hdr: bool) -> String {
        let (mut pf, mut run) = (self.pf0.clone(), (AttrSet::default(), self.base.clone()));
        self.body_pf(els, hdr, &mut pf, &mut run)
    }

    /// Like `body`, starting from (and updating) paragraph format `pf` and
    /// the attributes and font `run` —
    /// table cells continue the surrounding format like in WP.
    fn body_pf(&mut self, els: &[El], hdr: bool, pf: &mut ParaFmt, run: &mut (AttrSet, FontSpec)) -> String {
        let doc = self.doc;
        let init = &doc.init;
        let mut st = St { attrs: run.0, font: run.1.clone(), pf: pf.clone(), rev: None, ins: None };
        // paragraph border in effect (main text)
        let mut border = None;
        if !hdr {
            crate::borders::scan_para(&mut border, &doc.initial_codes);
        }
        let mut x = String::new();
        let n = els.len();
        let mut i = 0;
        let mut brk = false;
        loop {
            if i < n {
                if let El::Code(Code::TblDef { .. }) = els[i] {
                    if let Some(t) = crate::tables::parse(els, i) {
                        // (the font and attributes in force hold in its cells,
                        // what a cell changes in the next ones and behind it)
                        let mut run = (st.attrs, st.font.clone());
                        x.push_str(&self.table(els, &t, hdr, brk, &mut st.pf, &mut run));
                        (st.attrs, st.font) = run;
                        brk = false;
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
            let mut j = i;
            while j < n && !matches!(els[j], El::Code(Code::HRt | Code::HPg | Code::TblDef { .. })) {
                j += 1;
            }
            let ends_at_table = j < n && matches!(els[j], El::Code(Code::TblDef { .. }));
            let p = &els[i..j];
            // codes alone in front of a table (`[HRt][SMALL][Tbl Def]`) are
            // no line of their own in 5.1: no empty paragraph for them (but
            // between two tables one stays)
            if ends_at_table && !x.is_empty() && !x.ends_with("</table:table>") && !brk && p.iter().all(|e| matches!(e, El::Code(Code::AttrOn(_) | Code::AttrOff(_) | Code::Font(_) | Code::Just(_) | Code::LRMargin { .. } | Code::LineSpacing(_) | Code::TabSet(_)))) {
                for e in p {
                    match e {
                        El::Code(Code::AttrOn(a)) => st.attrs.set(*a, true),
                        El::Code(Code::AttrOff(a)) => st.attrs.set(*a, false),
                        El::Code(c) => apply_para(&mut st.pf, &mut st.font, c),
                        _ => {}
                    }
                }
                i = j;
                continue;
            }
            // a paragraph number ([Par Num:n] before the text; main text
            // only): the paragraph is an item of a list, without the tabs
            // before its number and the one behind it
            let mut num: Option<(u8, bool)> = None;
            let mut numbered: Vec<El> = vec![];
            if !hdr {
                for (q, e) in p.iter().enumerate() {
                    match e {
                        El::Code(Code::ParNumDef(d)) if num.is_none() => {
                            self.list_def = Some(d.clone());
                            self.list_cur = None;
                        }
                        El::Code(Code::ParNum(Some(l))) if num.is_none() && !p[..q].iter().any(|e| matches!(e, El::Ch(_))) => {
                            let l = (*l).clamp(1, 8);
                            if self.list_cur.is_none() {
                                // what follows the number of each level, up to the next definition
                                let mut tab = [None; 8];
                                let mut q2 = i + q;
                                while q2 < n && !matches!(els[q2], El::Code(Code::ParNumDef(_))) {
                                    if let El::Code(Code::ParNum(Some(l2))) = els[q2] {
                                        let t = &mut tab[(l2.clamp(1, 8) - 1) as usize];
                                        *t = t.or(Some(matches!(els.get(q2 + 1), Some(El::Code(Code::Tab | Code::Indent | Code::DblIndent)))));
                                    }
                                    q2 += 1;
                                }
                                let tab = tab.map(|t| t.unwrap_or(true));
                                self.nlist += 1;
                                let def = self.list_def.clone().unwrap_or_else(crate::styles::default_def);
                                self.lists.push_str(&list_style_xml(&format!("L{}", self.nlist), &def, &tab));
                                self.list_cur = Some(tab);
                                self.list_begun = false;
                            }
                            let tab = self.list_cur.is_some_and(|t| t[(l - 1) as usize]);
                            num = Some((l, tab));
                            let lead = p[..q].iter().filter(|e| !matches!(e, El::Code(Code::Tab | Code::Indent | Code::DblIndent | Code::MarRel))).cloned();
                            let mut rest = q + 1;
                            if tab {
                                rest += 1;
                                while matches!(p.get(rest), Some(El::Code(Code::MarRel))) {
                                    rest += 1;
                                }
                            }
                            numbered = lead.chain(p[rest.min(p.len())..].iter().cloned()).collect();
                        }
                        _ => {}
                    }
                }
            }
            let p = if num.is_some() { &numbered[..] } else { p };
            // leading format codes → paragraph properties
            let mut para_just = None;
            let mut k = 0;
            while k < p.len() && p[k].code().is_some() && !matches!(p[k], El::Code(Code::Center | Code::CenterDot | Code::FlushRight)) {
                if let El::Code(c) = &p[k] {
                    apply_para(&mut st.pf, &mut st.font, c);
                }
                k += 1;
            }
            if k < p.len() {
                match p[k] {
                    El::Code(Code::Center | Code::CenterDot) => para_just = Some(Justify::Center),
                    El::Code(Code::FlushRight) => para_just = Some(Justify::Right),
                    _ => {}
                }
            }
            let align = match para_just.unwrap_or(st.pf.just) {
                Justify::Left => "start",
                Justify::Center => "center",
                Justify::Right => "end",
                Justify::Full | Justify::FullAll => "justify",
            };
            // indents (as docx.rs)
            let mut ml = st.pf.left - init.left + st.pf.par.0;
            let mut mr = st.pf.right - init.right + st.pf.par.1;
            let mut hanging = 0;
            {
                let mut k = 0;
                while k < p.len() && is_formatting(&p[k]) {
                    k += 1;
                }
                let mut indents = 0;
                let mut dbl = false;
                while k < p.len() {
                    match p[k] {
                        El::Code(Code::Indent) => indents += 1,
                        El::Code(Code::DblIndent) => {
                            indents += 1;
                            dbl = true
                        }
                        El::Code(Code::MarRel) if indents > 0 => hanging += 600,
                        _ => break,
                    }
                    k += 1;
                }
                if indents > 0 {
                    ml += indents * 600;
                    if dbl {
                        mr += indents * 600;
                    }
                }
                if k > 0 && matches!(p[k - 1], El::Code(Code::MarRel)) && indents == 0 {
                    hanging = 600;
                }
            }
            // [First Ln Ind], and [Para Spacing] as room below the paragraph
            let first = if hanging == 0 { st.pf.par.2 } else { -hanging };
            let below = crate::docx::wpu_of_twips(crate::layout::room_of_spacing(crate::layout::para_line(&st.font, st.pf.spacing, None), st.pf.par.3));
            let mut pp = format!(
                "<style:paragraph-properties fo:text-align=\"{align}\" fo:margin-left=\"{}\" fo:margin-right=\"{}\" fo:text-indent=\"{}\" fo:margin-top=\"0in\" fo:margin-bottom=\"{}\"",
                inch(ml),
                inch(mr),
                inch(first),
                if below > 0 { inch(below) } else { "0in".to_string() }
            );
            if num.is_some() && ml == 0 && first == 0 {
                // (the list says where the number and the text stand)
                pp = pp.replace(" fo:margin-left=\"0.0000in\"", "").replace(" fo:text-indent=\"0.0000in\"", "");
            }
            if para_just.unwrap_or(st.pf.just) == Justify::FullAll {
                pp.push_str(" fo:text-align-last=\"justify\"");
            }
            if st.pf.spacing != 100 {
                pp.push_str(&format!(" fo:line-height=\"{}%\"", st.pf.spacing));
            }
            if !hdr {
                crate::borders::scan_para(&mut border, p);
            }
            if let Some(d) = border.filter(|b| !hdr && !b.is_empty()).and_then(|b| b.deco) {
                // (linefill.rs: each side its own line and colour, the
                // spacing inside, a shadow, the fill as a flat colour)
                for (k, side) in ["left", "right", "top", "bottom"].iter().enumerate() {
                    pp.push_str(&format!(" fo:border-{side}=\"{}\"", crate::linefill::odt_pen(&doc.line_defs, d.sides[k])));
                    if let Some(w) = crate::linefill::odt_pen_widths(d.sides[k]) {
                        pp.push_str(&format!(" style:border-line-width-{side}=\"{w}\""));
                    }
                    pp.push_str(&format!(" fo:padding-{side}=\"{}\"", inch(if k < 2 { 67 } else { 33 } + d.inside[k])));
                }
                if let Some(c) = crate::linefill::odt_fill_color(d.fill) {
                    pp.push_str(&format!(" fo:background-color=\"{c}\""));
                }
                if d.shadow.dir != 0 && d.shadow.width > 0 {
                    pp.push_str(&format!(" style:shadow=\"{}\"", crate::linefill::odt_shadow(d.shadow)));
                }
            } else if let Some(b) = border.filter(|b| !hdr && !b.is_empty()) {
                if b.line != LineStyle::None {
                    for side in ["left", "right", "top", "bottom"] {
                        pp.push_str(&odf_border(side, b.line));
                    }
                    pp.push_str(" fo:padding-left=\"4pt\" fo:padding-right=\"4pt\" fo:padding-top=\"2pt\" fo:padding-bottom=\"2pt\"");
                }
                if b.fill > 0 {
                    pp.push_str(&format!(" fo:background-color=\"#{}\"", crate::fmt_build::gray_hex(b.fill).to_lowercase()));
                }
            }
            if brk {
                pp.push_str(" fo:break-before=\"page\"");
            }
            // child elements: the drop cap ([Drop Cap] before the first
            // letter of the paragraph; ODF has none in the margin), tabs
            let mut kids = String::new();
            if let Some((dc, _)) = crate::docx::drop_cap_at(p) {
                if let El::Code(Code::Fmt(Fmt::DropCap { lines, .. })) = &p[dc] {
                    // ([Drop Cap Def]: several characters or the first word)
                    let opt = crate::fmt::DropOpt::before(els, i + dc);
                    let len = match opt.chars {
                        0 => "word".to_string(),
                        n => n.to_string(),
                    };
                    // (Shift Text Left/Right: the distance to the text, never below 0)
                    let dist = if opt.shift == 0 { "0.03in".to_string() } else { format!("{:.4}in", (0.03 + opt.shift as f64 / crate::doc::WPU_PER_INCH as f64).max(0.0)) };
                    kids.push_str(&format!("<style:drop-cap style:lines=\"{lines}\" style:length=\"{len}\" style:distance=\"{dist}\"/>"));
                }
            }
            if st.pf.tabs != TabSet::default_tabs() {
                let mut t = String::new();
                for s in &st.pf.tabs.stops {
                    let abs = if st.pf.tabs.relative { st.pf.left + s.pos } else { s.pos };
                    let pos = abs - init.left - ml;
                    if pos <= 0 {
                        continue;
                    }
                    let ty = match s.kind {
                        TabKind::Left => "",
                        TabKind::Center => " style:type=\"center\"",
                        TabKind::Right => " style:type=\"right\"",
                        TabKind::Decimal => " style:type=\"char\" style:char=\".\"",
                    };
                    let lead = if s.dot_leader { " style:leader-style=\"dotted\" style:leader-text=\".\"" } else { "" };
                    t.push_str(&format!("<style:tab-stop style:position=\"{}\"{ty}{lead}/>", inch(pos)));
                }
                kids.push_str(&format!("<style:tab-stops>{t}</style:tab-stops>"));
            }
            if kids.is_empty() {
                pp.push_str("/>");
            } else {
                pp.push_str(&format!(">{kids}</style:paragraph-properties>"));
            }
            let pname = self.reg(hdr).get("paragraph", "P", &format!(" style:parent-style-name=\"Standard\">{pp}"));

            let mut out = POut::new();
            let mut start = 0;
            match st.rev.clone() {
                Some((true, a, d)) => {
                    // a deletion running on from the previous paragraph
                    let e = p.iter().position(|e| matches!(e, El::Code(Code::RevOff { del: true }))).unwrap_or(p.len());
                    if e < p.len() {
                        st.rev = None;
                    }
                    self.deleted(&p[..e], &mut st, &mut out, hdr, &a, &d);
                    start = (e + 1).min(p.len());
                }
                Some((false, a, d)) if !hdr => self.open_ins(&mut st, &mut out, &a, &d),
                _ => {}
            }
            let mut skipping = true;
            self.inline(&p[start..], &mut st, &mut out, hdr, false, &mut skipping);
            if let Some(id) = st.ins.take() {
                out.raw(&format!("<text:change-end text:change-id=\"{id}\"/>"));
            }
            let para = format!("<text:p text:style-name=\"{pname}\">{}</text:p>", out.finish());
            match num {
                Some((l, _)) => {
                    // a list of its own for every numbered paragraph, going
                    // on with the one before it; the levels above as items
                    // without a paragraph
                    let id = format!("list{}", self.nlist);
                    let goes_on = if std::mem::replace(&mut self.list_begun, true) { format!(" text:continue-list=\"{id}\" text:continue-numbering=\"true\"") } else { format!(" xml:id=\"{id}\"") };
                    x.push_str(&format!("<text:list text:style-name=\"L{}\"{goes_on}><text:list-item>", self.nlist));
                    x.push_str(&"<text:list><text:list-item>".repeat(l as usize - 1));
                    x.push_str(&para);
                    x.push_str(&"</text:list-item></text:list>".repeat(l as usize));
                }
                None => x.push_str(&para),
            }
            brk = j < n && matches!(els[j], El::Code(Code::HPg));
            if j >= n {
                break;
            }
            i = if ends_at_table { j } else { j + 1 };
        }
        (*pf, *run) = (st.pf, (st.attrs, st.font));
        x
    }

    /// A table.  A table without `[Tbl Opt]` / `[Cell Lines]` codes is
    /// written with one cell style (a thin line around every cell).
    /// Otherwise every cell gets the lines it shows (`fo:border-*`), a
    /// gray `fo:background-color` when shaded and the cell spacing
    /// (`fo:padding-*`).  Header rows stand in `table:table-header-rows`.
    /// Position: `table:align` (Full = "margins"), Set = a left margin.
    /// `run`: the attributes and font in force in front of it and, on
    /// return, behind it.  Margins changed further down in
    /// the text are indents of the paragraphs, but not in the cells.
    fn table(&mut self, els: &[El], t: &crate::tables::Table, hdr: bool, brk: bool, pf: &mut ParaFmt, run: &mut (AttrSet, FontSpec)) -> String {
        let outside = (pf.left, pf.right);
        (pf.left, pf.right) = (self.doc.init.left, self.doc.init.right);
        let x = self.table_in(els, t, hdr, brk, pf, run, outside);
        (pf.left, pf.right) = outside;
        x
    }

    #[allow(clippy::too_many_arguments)]
    fn table_in(&mut self, els: &[El], t: &crate::tables::Table, hdr: bool, brk: bool, pf: &mut ParaFmt, run: &mut (AttrSet, FontSpec), outside: (i32, i32)) -> String {
        self.ntable += 1;
        let ncols = t.rows.iter().map(|r| r.len()).max().unwrap_or(0).max(t.cols.len()).max(1);
        let mut widths: Vec<i32> = (0..ncols).map(|c| t.cols.get(c).copied().unwrap_or(1200).max(60)).collect();
        // (between margins that are not the page's: where it stands there,
        // as a distance from the page's)
        let opt = crate::tables::opt_at(els, t.def);
        let moved = crate::fmt_build::moved_table(&self.doc.init, outside, opt.pos, widths.iter().sum());
        if moved.is_some() && opt.pos == TblPos::Full {
            widths = crate::fmt_build::full_widths(&widths, self.doc.init.page_width - outside.0 - outside.1);
        }
        let total: i32 = widths.iter().sum();
        let brk = if brk { " fo:break-before=\"page\"" } else { "" };
        let align = match opt.pos {
            _ if moved.is_some() => format!("left\" fo:margin-left=\"{}", inch(moved.unwrap_or(0))),
            TblPos::Left => "left".to_string(),
            TblPos::Right => "right".to_string(),
            TblPos::Center => "center".to_string(),
            TblPos::Full => "margins".to_string(),
            TblPos::Set(x) => format!("left\" fo:margin-left=\"{}", inch(x - self.doc.init.left)),
        };
        let ts = self.reg(hdr).get("table", "Tbl", &format!("><style:table-properties style:width=\"{}\" table:align=\"{align}\"{brk}/>", inch(total)));
        let mut x = format!("<table:table table:name=\"Table{}\" table:style-name=\"{ts}\">", self.ntable);
        for w in &widths {
            let cs = self.reg(hdr).get("table-column", "Col", &format!("><style:table-column-properties style:column-width=\"{}\"/>", inch(*w)));
            x.push_str(&format!("<table:table-column table:style-name=\"{cs}\"/>"));
        }
        let look = crate::fmt_build::table_look(els, t);
        let plain = look.is_plain() && opt.pad == TblOpt::default().pad;
        let padding = if opt.pad == TblOpt::default().pad {
            String::from("fo:padding=\"0.04in\"")
        } else {
            format!("fo:padding-left=\"{}\" fo:padding-right=\"{}\" fo:padding-top=\"{}\" fo:padding-bottom=\"{}\"", inch(opt.pad[0]), inch(opt.pad[1]), inch(opt.pad[2]), inch(opt.pad[3]))
        };
        let fill = crate::fmt_build::gray_hex(opt.gray);
        let empty_row = vec![];
        let rows: Vec<&Vec<usize>> = if t.rows.is_empty() { vec![&empty_row] } else { t.rows.iter().collect() };
        let header = (opt.header_rows as usize).min(rows.len());
        // joined cells: spans on the first cell, the cells it covers as
        // <table:covered-table-cell/>
        use crate::tables::Slot;
        let slots = t.slots(els);
        for (r, row) in rows.iter().enumerate() {
            if r == 0 && header > 0 {
                x.push_str("<table:table-header-rows>");
            }
            x.push_str("<table:table-row>");
            for c in 0..ncols {
                let (span, sc, sr) = match slots.get(r).and_then(|s| s.get(c)) {
                    Some(Slot::Covered { .. }) => {
                        x.push_str("<table:covered-table-cell/>");
                        continue;
                    }
                    Some(Slot::Anchor { cols, rows }) => (format!(" table:number-columns-spanned=\"{cols}\" table:number-rows-spanned=\"{rows}\""), *cols, *rows),
                    _ => (String::new(), 1, 1),
                };
                let inner = if c < row.len() {
                    let (a, b) = t.cell_range(els, r, c);
                    self.body_pf(&els[a..b], hdr, pf, run)
                } else {
                    String::new()
                };
                let inner = if inner.is_empty() { "<text:p/>".to_string() } else { inner };
                let props = if plain {
                    String::from("fo:padding=\"0.04in\" fo:border=\"0.5pt solid #000000\"")
                } else {
                    let cell = look.area(r, c, sc, sr);
                    let mut p = padding.clone();
                    for (k, side) in ["left", "right", "top", "bottom"].iter().enumerate() {
                        p.push_str(&odf_border(side, cell.lines[k]));
                    }
                    if cell.shade {
                        p.push_str(&format!(" fo:background-color=\"#{fill}\""));
                    }
                    p
                };
                let cell = self.reg(hdr).get("table-cell", "Cell", &format!("><style:table-cell-properties {props}/>"));
                x.push_str(&format!("<table:table-cell table:style-name=\"{cell}\"{span} office:value-type=\"string\">{inner}</table:table-cell>"));
            }
            x.push_str("</table:table-row>");
            if header > 0 && r + 1 == header {
                x.push_str("</table:table-header-rows>");
            }
        }
        x.push_str("</table:table>");
        x
    }
}

/// One side of a cell as ` fo:border-<side>="…"`.
fn odf_border(side: &str, l: LineStyle) -> String {
    let v = match l {
        LineStyle::None => "none",
        LineStyle::Single => "0.5pt solid #000000",
        // LibreOffice wants the widths of line, gap, line as well
        LineStyle::Double => return format!(" fo:border-{side}=\"1.5pt double #000000\" style:border-line-width-{side}=\"0.5pt 0.5pt 0.5pt\""),
        LineStyle::Dashed => "0.5pt dashed #000000",
        LineStyle::Dotted => "0.5pt dotted #000000",
        LineStyle::Thick => "1.5pt solid #000000",
        LineStyle::ExtraThick => "3pt solid #000000",
    };
    format!(" fo:border-{side}=\"{v}\"")
}

/// All the XML pieces of a document, assembled into a package or a flat file.
struct Pieces {
    font_decls: String,
    common: String,
    auto_styles: String,
    master: String,
    auto_content: String,
    text: String,
    meta: String,
}

fn build(doc: &Document) -> Pieces {
    // (margins set at the top of the document: the margins of the page;
    // a table that fills the margins stands between them)
    let set_up = crate::docxpage::page_setup(doc);
    let doc = set_up.as_ref().unwrap_or(doc);
    // counters and file names as the text they show (no fields here)
    let counted = crate::counters::as_text(doc, true);
    let doc = counted.as_ref().unwrap_or(doc);
    // (notes behind a [Ftn Opt] in the text: its formatting in the note)
    let noted = crate::notes::for_export(doc);
    let doc = noted.as_ref().unwrap_or(doc);
    let baked = crate::tables::tblx::for_export(doc);
    let doc = &*baked;
    // paragraph numbers become lists: the styles that bring them as their
    // codes, every number a code with its level
    let has_num = |v: &[El]| v.iter().any(|e| matches!(e, El::Code(Code::ParNum(_))));
    let numbered = (has_num(&doc.els) || doc.styles.iter().any(|s| has_num(&s.on))).then(|| crate::styles::numbered_flat(doc)).flatten();
    let doc = numbered.as_ref().unwrap_or(doc);
    let init = &doc.init;
    let mut pf0 = ParaFmt { just: init.justify, left: init.left, right: init.right, spacing: init.line_spacing, tabs: init.tabs.clone(), par: (0, 0, 0, 100) };
    let mut base = init.font.clone();
    for e in &doc.initial_codes {
        if let El::Code(c) = e {
            apply_para(&mut pf0, &mut base, c);
        }
    }
    let mut w = W {
        doc,
        base: base.clone(),
        pf0,
        reg: Reg::default(),
        hreg: Reg { pfx: "M", ..Default::default() },
        fonts: BTreeSet::new(),
        changes: String::new(),
        nchange: 0,
        nfoot: 0,
        nend: 0,
        ntable: 0,
        hf: vec![],
        color: 0,
        nopt: [crate::notes::document_wide(doc, false), crate::notes::document_wide(doc, true)],
        lists: String::new(),
        nlist: 0,
        list_def: doc.initial_codes.iter().rev().find_map(|e| if let El::Code(Code::ParNumDef(d)) = e { Some(d.clone()) } else { None }),
        list_cur: None,
        list_begun: false,
    };
    for e in &doc.initial_codes {
        if let El::Code(Code::Fmt(Fmt::Color(r, g, b))) = e {
            w.color = crate::pcolor::rgb(*r, *g, *b);
        }
    }
    let body = w.body(&doc.els, false);
    w.fonts.insert(base.name.clone());

    // master page with headers / footers
    let mut hd: [Option<String>; 2] = [None, None];
    let mut ft: [Option<String>; 2] = [None, None];
    let (mut odd_h, mut odd_f) = (false, false);
    for (which, occ, x) in &w.hf {
        let slot = if *occ == Occurrence::Even { 1 } else { 0 };
        let x = if x.is_empty() { "<text:p/>".to_string() } else { x.clone() };
        if *which < 2 {
            hd[slot] = Some(x);
            odd_h |= *occ == Occurrence::Odd;
        } else {
            ft[slot] = Some(x);
            odd_f |= *occ == Occurrence::Odd;
        }
    }
    let mut master = String::from("<style:master-page style:name=\"Standard\" style:page-layout-name=\"pm1\">");
    for (tag, arr, odd) in [("header", &hd, odd_h), ("footer", &ft, odd_f)] {
        if arr[0].is_some() || arr[1].is_some() {
            master.push_str(&format!("<style:{tag}>{}</style:{tag}>", arr[0].as_deref().unwrap_or("<text:p/>")));
            if arr[1].is_some() || odd {
                master.push_str(&format!("<style:{tag}-left>{}</style:{tag}-left>", arr[1].as_deref().unwrap_or("<text:p/>")));
            }
        }
    }
    master.push_str("</style:master-page>");
    let has_h = hd.iter().any(|x| x.is_some());
    let has_f = ft.iter().any(|x| x.is_some());
    let orient = if init.page_width > init.page_height { "landscape" } else { "portrait" };
    // Page border: in ODF it stands inside the page margins, with the
    // padding between it and the text.  Ours stands 12 pt outside the
    // text area, so the margins shrink by the padding and the line.  A
    // fill alone is the background of the page.
    let mut pb = String::new();
    let mut inset = 0;
    if let Some(d) = first_page_border(doc).and_then(|b| b.deco) {
        // (linefill.rs: each side its own line and colour, a shadow)
        let w = (0..4).map(|k| crate::linefill::pen_width(&doc.line_defs, d.sides[k], 0)).max().unwrap_or(0);
        if w > 0 {
            inset = crate::borders::GAP_PAGE + w.max(8);
            for (k, side) in ["left", "right", "top", "bottom"].iter().enumerate() {
                pb.push_str(&format!(" fo:border-{side}=\"{}\"", crate::linefill::odt_pen(&doc.line_defs, d.sides[k])));
                if let Some(w) = crate::linefill::odt_pen_widths(d.sides[k]) {
                    pb.push_str(&format!(" style:border-line-width-{side}=\"{w}\""));
                }
            }
            pb.push_str(&format!(" fo:padding=\"{}\"", inch(crate::borders::GAP_PAGE)));
        }
        if let Some(c) = crate::linefill::odt_fill_color(d.fill) {
            pb.push_str(&format!(" fo:background-color=\"{c}\""));
        }
        if d.shadow.dir != 0 && d.shadow.width > 0 {
            pb.push_str(&format!(" style:shadow=\"{}\"", crate::linefill::odt_shadow(d.shadow)));
        }
    } else if let Some(b) = first_page_border(doc) {
        if b.line != LineStyle::None {
            inset = crate::borders::GAP_PAGE + line_wpu(b.line);
            pb.push_str(&odf_border("", b.line).replace("border-=", "border=").replace("width-=", "width="));
            pb.push_str(&format!(" fo:padding=\"{}\"", inch(crate::borders::GAP_PAGE)));
        }
        if b.fill > 0 {
            pb.push_str(&format!(" fo:background-color=\"#{}\"", crate::fmt_build::gray_hex(b.fill).to_lowercase()));
        }
    }
    let inset = inset.min(init.top).min(init.bottom).min(init.left).min(init.right).max(0);
    // [Header Sep], [Footer Sep] at the start of the document (without
    // one: 0.1667in); how the page number is written
    let seps = doc.initial_codes.iter().chain(doc.els.iter().take_while(|e| matches!(e, El::Code(_)))).fold([None; 2], |mut s, e| {
        if let El::Code(Code::Fmt(crate::fmt::Fmt::HfSep { footer, dist })) = e {
            s[*footer as usize] = Some(*dist);
        }
        s
    });
    let hf_room = |k: usize| seps[k].map_or("0.1667in".to_string(), inch);
    let numfmt = match crate::fmtdocx::start_numbering(doc).1 {
        crate::fmt::NumMethod::Numbers => "",
        crate::fmt::NumMethod::LowerLetters => " style:num-format=\"a\"",
        crate::fmt::NumMethod::UpperLetters => " style:num-format=\"A\"",
        crate::fmt::NumMethod::LowerRoman => " style:num-format=\"i\"",
        crate::fmt::NumMethod::UpperRoman => " style:num-format=\"I\"",
    };
    let mut auto_styles = format!(
        "<style:page-layout style:name=\"pm1\"><style:page-layout-properties fo:page-width=\"{}\" fo:page-height=\"{}\" style:print-orientation=\"{orient}\"{numfmt} fo:margin-top=\"{}\" fo:margin-bottom=\"{}\" fo:margin-left=\"{}\" fo:margin-right=\"{}\"{pb} style:writing-mode=\"lr-tb\"/><style:header-style>{}</style:header-style><style:footer-style>{}</style:footer-style></style:page-layout>",
        inch(init.page_width),
        inch(init.page_height),
        inch(init.top - inset),
        inch(init.bottom - inset),
        inch(init.left - inset),
        inch(init.right - inset),
        if has_h { format!("<style:header-footer-properties fo:min-height=\"0in\" fo:margin-bottom=\"{}\"/>", hf_room(0)) } else { String::new() },
        if has_f { format!("<style:header-footer-properties fo:min-height=\"0in\" fo:margin-top=\"{}\"/>", hf_room(1)) } else { String::new() },
    );
    auto_styles.push_str(&w.hreg.xml);

    let f = esc(&base.name);
    let sz = pt(base.size_cpt);
    let (lang, country) = crate::fmtdocx::doc_lang(doc).split_once('-').unwrap_or(("en", "US"));
    let common = format!(
        "<style:default-style style:family=\"paragraph\"><style:paragraph-properties style:tab-stop-distance=\"0.5in\" style:writing-mode=\"page\"/><style:text-properties style:font-name=\"{f}\" fo:font-size=\"{sz}\" fo:language=\"{lang}\" fo:country=\"{country}\" style:font-name-asian=\"{f}\" style:font-size-asian=\"{sz}\" style:font-name-complex=\"{f}\" style:font-size-complex=\"{sz}\"/></style:default-style><style:style style:name=\"Standard\" style:family=\"paragraph\" style:class=\"text\"/>{}",
        notes_config(&w.nopt)
    );
    let mut font_decls = String::from("<office:font-face-decls>");
    for name in &w.fonts {
        let n = esc(name);
        font_decls.push_str(&format!("<style:font-face style:name=\"{n}\" svg:font-family=\"'{n}'\"/>"));
    }
    font_decls.push_str("</office:font-face-decls>");

    let mut text = String::new();
    if doc.track || !w.changes.is_empty() {
        text.push_str(&format!("<text:tracked-changes text:track-changes=\"{}\">{}</text:tracked-changes>", doc.track, w.changes));
    }
    text.push_str(&body);

    let s = &doc.summary;
    let mut meta = String::from("<meta:generator>Blue Screen Writer 51</meta:generator>");
    for (tag, v) in [("dc:title", &s.descriptive_name), ("dc:subject", &s.subject), ("dc:description", &s.comments), ("meta:initial-creator", &s.author)] {
        if !v.is_empty() {
            meta.push_str(&format!("<{tag}>{}</{tag}>", esc(v)));
        }
    }
    let creator = if s.typist.is_empty() { &s.author } else { &s.typist };
    if !creator.is_empty() {
        meta.push_str(&format!("<dc:creator>{}</dc:creator>", esc(creator)));
    }
    Pieces { font_decls, common, auto_styles, master, auto_content: w.reg.xml + &w.lists, text, meta }
}

const XML_HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n";

fn content_xml(p: &Pieces) -> String {
    format!(
        "{XML_HEAD}<office:document-content{} office:version=\"1.3\">{}<office:automatic-styles>{}</office:automatic-styles><office:body><office:text>{}</office:text></office:body></office:document-content>",
        ns_decls(),
        p.font_decls,
        p.auto_content,
        p.text
    )
}

fn styles_xml(p: &Pieces) -> String {
    format!(
        "{XML_HEAD}<office:document-styles{} office:version=\"1.3\">{}<office:styles>{}</office:styles><office:automatic-styles>{}</office:automatic-styles><office:master-styles>{}</office:master-styles></office:document-styles>",
        ns_decls(),
        p.font_decls,
        p.common,
        p.auto_styles,
        p.master
    )
}

fn meta_xml(p: &Pieces) -> String {
    format!("{XML_HEAD}<office:document-meta{} office:version=\"1.3\"><office:meta>{}</office:meta></office:document-meta>", ns_decls(), p.meta)
}

fn write_package(doc: &Document, mime: &str) -> std::io::Result<Vec<u8>> {
    let p = build(doc);
    let manifest = format!(
        "{XML_HEAD}<manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\" manifest:version=\"1.3\"><manifest:file-entry manifest:full-path=\"/\" manifest:version=\"1.3\" manifest:media-type=\"{mime}\"/><manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/><manifest:file-entry manifest:full-path=\"styles.xml\" manifest:media-type=\"text/xml\"/><manifest:file-entry manifest:full-path=\"meta.xml\" manifest:media-type=\"text/xml\"/></manifest:manifest>"
    );
    let mut buf = std::io::Cursor::new(Vec::new());
    {
        let mut z = zip::ZipWriter::new(&mut buf);
        let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        let deflated = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        z.start_file("mimetype", stored).map_err(std::io::Error::other)?;
        z.write_all(mime.as_bytes())?;
        for (name, data) in [
            ("META-INF/manifest.xml", manifest),
            ("content.xml", content_xml(&p)),
            ("styles.xml", styles_xml(&p)),
            ("meta.xml", meta_xml(&p)),
        ] {
            z.start_file(name, deflated).map_err(std::io::Error::other)?;
            z.write_all(data.as_bytes())?;
        }
        z.finish().map_err(std::io::Error::other)?;
    }
    Ok(buf.into_inner())
}

/// Write an OpenDocument Text package (.odt).
pub fn write_odt(doc: &Document) -> std::io::Result<Vec<u8>> {
    write_package(doc, MIME)
}

/// Write an OpenDocument Text template (.ott).
pub fn write_ott(doc: &Document) -> std::io::Result<Vec<u8>> {
    write_package(doc, MIME_OTT)
}

/// Write a flat OpenDocument Text file (.fodt).
pub fn write_fodt(doc: &Document) -> String {
    let p = build(doc);
    format!(
        "{XML_HEAD}<office:document{} office:version=\"1.3\" office:mimetype=\"{MIME}\"><office:meta>{}</office:meta>{}<office:styles>{}</office:styles><office:automatic-styles>{}{}</office:automatic-styles><office:master-styles>{}</office:master-styles><office:body><office:text>{}</office:text></office:body></office:document>",
        ns_decls(),
        p.meta,
        p.font_decls,
        p.common,
        p.auto_styles,
        p.auto_content,
        p.master,
        p.text
    )
}

// ================================================================= detect

fn package_mime(bytes: &[u8]) -> Option<String> {
    if bytes.len() < 30 || &bytes[..4] != b"PK\x03\x04" {
        return None;
    }
    let u16at = |o: usize| u16::from_le_bytes([bytes[o], bytes[o + 1]]) as usize;
    let nl = u16at(26);
    let xl = u16at(28);
    if bytes.get(30..30 + nl) == Some(b"mimetype".as_slice()) && u16at(8) == 0 {
        let size = u32::from_le_bytes([bytes[18], bytes[19], bytes[20], bytes[21]]) as usize;
        let s = 30 + nl + xl;
        if let Some(d) = bytes.get(s..s.saturating_add(size.min(200))) {
            if let Ok(m) = std::str::from_utf8(d) {
                return Some(m.trim().to_string());
            }
        }
    }
    // not stored first: look inside the zip
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).ok()?;
    z.by_name("content.xml").ok()?;
    let f = z.by_name("mimetype").ok()?;
    let mut s = String::new();
    f.take(200).read_to_string(&mut s).ok()?;
    Some(s.trim().to_string())
}

/// An OpenDocument Text package (.odt, or the .ott template).
pub fn is_odt(bytes: &[u8]) -> bool {
    matches!(package_mime(bytes).as_deref(), Some(MIME) | Some(MIME_OTT))
}

/// An OpenDocument Text template package (.ott).
pub fn is_ott(bytes: &[u8]) -> bool {
    package_mime(bytes).as_deref() == Some(MIME_OTT)
}

/// A flat OpenDocument Text XML file (.fodt).
pub fn is_fodt(bytes: &[u8]) -> bool {
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(4096)]);
    let h = head.trim_start_matches('\u{feff}').trim_start();
    if !h.starts_with('<') {
        return false;
    }
    let mut found = false;
    let mut i = 0;
    while let Some(k) = h[i..].find("<office:document") {
        let after = h[i + k + 16..].chars().next();
        if matches!(after, Some(c) if c.is_whitespace() || c == '>') {
            found = true;
            break;
        }
        i += k + 16;
    }
    found && (h.contains(&format!("\"{MIME}\"")) || h.contains(&format!("'{MIME}'")) || h.contains(&format!("\"{MIME_OTT}\"")))
}

// ================================================================= DOM

#[derive(Clone, Debug, Default)]
struct Node {
    name: String,
    attrs: Vec<(String, String)>,
    kids: Vec<Kid>,
}

#[derive(Clone, Debug)]
enum Kid {
    N(Node),
    T(String),
}

impl Node {
    fn attr(&self, k: &str) -> Option<&str> {
        self.attrs.iter().find(|(a, _)| a == k).map(|(_, v)| v.as_str())
    }
    fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.kids.iter().filter_map(|k| if let Kid::N(n) = k { Some(n) } else { None })
    }
    fn child(&self, name: &str) -> Option<&Node> {
        self.nodes().find(|n| n.name == name)
    }
    fn path(&self, p: &[&str]) -> Option<&Node> {
        let mut n = self;
        for s in p {
            n = n.child(s)?;
        }
        Some(n)
    }
}

/// The text directly in `n`.
fn node_text(n: &Node) -> String {
    n.kids.iter().filter_map(|k| if let Kid::T(t) = k { Some(t.as_str()) } else { None }).collect()
}

const MAX_DEPTH: usize = 120;

fn qname(raw: &[u8], map: &HashMap<String, String>) -> String {
    let s = String::from_utf8_lossy(raw);
    let (pfx, local) = match s.find(':') {
        Some(p) => (&s[..p], &s[p + 1..]),
        None => ("", &s[..]),
    };
    if pfx == "xmlns" || s == "xmlns" {
        return s.into_owned();
    }
    match map.get(pfx) {
        Some(c) => format!("{c}:{local}"),
        None => s.into_owned(),
    }
}

fn make_node(e: &quick_xml::events::BytesStart, map: &mut HashMap<String, String>, root: bool) -> Node {
    let raw: Vec<(Vec<u8>, String)> = e
        .attributes()
        .with_checks(false)
        .flatten()
        .map(|a| {
            let v = a.unescape_value().map(|v| v.into_owned()).unwrap_or_else(|_| String::from_utf8_lossy(&a.value).into_owned());
            (a.key.as_ref().to_vec(), v)
        })
        .collect();
    if root {
        for (k, v) in &raw {
            let k = String::from_utf8_lossy(k);
            let pfx = if k == "xmlns" { Some("") } else { k.strip_prefix("xmlns:") };
            if let Some(p) = pfx {
                if let Some((c, _)) = NS.iter().find(|(_, u)| u == v) {
                    map.insert(p.to_string(), c.to_string());
                }
            }
        }
    }
    Node { name: qname(e.name().as_ref(), map), attrs: raw.iter().map(|(k, v)| (qname(k, map), v.clone())).collect(), kids: vec![] }
}

/// Parse XML into a tree (never fails; stops at the first error).
fn parse_dom(xml: &str) -> Node {
    let mut r = Reader::from_str(xml);
    let mut stack: Vec<Node> = vec![Node { name: "#doc".into(), ..Default::default() }];
    let mut map: HashMap<String, String> = HashMap::new();
    let mut seen_root = false;
    let mut skip = 0usize;
    loop {
        match r.read_event() {
            Ok(Event::Start(e)) => {
                if skip > 0 || stack.len() > MAX_DEPTH {
                    skip += 1;
                    continue;
                }
                let n = make_node(&e, &mut map, !seen_root);
                seen_root = true;
                stack.push(n);
            }
            Ok(Event::Empty(e)) => {
                if skip > 0 || stack.len() > MAX_DEPTH {
                    continue;
                }
                let n = make_node(&e, &mut map, !seen_root);
                seen_root = true;
                if let Some(top) = stack.last_mut() {
                    top.kids.push(Kid::N(n));
                }
            }
            Ok(Event::End(_)) => {
                if skip > 0 {
                    skip -= 1;
                    continue;
                }
                if stack.len() > 1 {
                    let n = stack.pop().unwrap_or_default();
                    if let Some(top) = stack.last_mut() {
                        top.kids.push(Kid::N(n));
                    }
                }
            }
            Ok(Event::Text(t)) => {
                if skip == 0 && stack.len() > 1 {
                    let s = t.unescape().map(|c| c.into_owned()).unwrap_or_else(|_| String::from_utf8_lossy(&t).into_owned());
                    if let Some(top) = stack.last_mut() {
                        top.kids.push(Kid::T(s));
                    }
                }
            }
            Ok(Event::CData(c)) => {
                if skip == 0 && stack.len() > 1 {
                    let s = String::from_utf8_lossy(&c).into_owned();
                    if let Some(top) = stack.last_mut() {
                        top.kids.push(Kid::T(s));
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    while stack.len() > 1 {
        let n = stack.pop().unwrap_or_default();
        if let Some(top) = stack.last_mut() {
            top.kids.push(Kid::N(n));
        }
    }
    stack.pop().unwrap_or_default()
}

/// The document element (first element child of the synthetic root).
fn doc_elem(n: &Node) -> Option<&Node> {
    n.nodes().next()
}

// ================================================================= styles

fn len_in(v: &str) -> Option<f64> {
    let v = v.trim();
    let idx = v.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == '+')).unwrap_or(v.len());
    let num: f64 = v[..idx].parse().ok()?;
    if !num.is_finite() {
        return None;
    }
    let f = match v[idx..].trim() {
        "in" | "inch" => 1.0,
        "cm" => 1.0 / 2.54,
        "mm" => 1.0 / 25.4,
        "pt" => 1.0 / 72.0,
        "pc" => 1.0 / 6.0,
        "px" => 1.0 / 96.0,
        _ => return None,
    };
    let x = num * f;
    if x.abs() > 1000.0 { None } else { Some(x) }
}

fn len_wpu(v: &str) -> Option<i32> {
    len_in(v).map(|x| (x * WPU_PER_INCH as f64).round() as i32)
}

fn pct_of(v: &str) -> Option<f64> {
    let n: f64 = v.trim().strip_suffix('%')?.trim().parse().ok()?;
    if n.is_finite() && n.abs() < 10000.0 { Some(n) } else { None }
}

fn unquote(s: &str) -> String {
    s.split(',').next().unwrap_or("").trim().trim_matches(|c| c == '\'' || c == '"').to_string()
}

#[derive(Clone, Default)]
struct SInfo {
    parent: Option<String>,
    ppr: Vec<(String, String)>,
    tabs: Option<Vec<TabStop>>,
    tpr: Vec<(String, String)>,
    col_w: Option<i32>,
    tbl_brk: bool,
    /// table: `table:align` and the left margin
    tbl_align: Option<String>,
    tbl_left: Option<i32>,
    /// cell: lines, fill and padding (left, right, top, bottom)
    cell: crate::fmt_build::CellIn,
    cell_pad: [Option<i32>; 4],
    /// paragraph: `style:drop-cap`, its lines (0 = said to have none)
    drop: Option<u8>,
    /// … and its length in characters (0 = the first word)
    drop_len: u8,
    /// … and Shift Text Right (WPU): `style:distance` beyond the 0.03"
    /// the program writes for none
    drop_shift: i32,
}

/// One `fo:border…` / `fo:background-color` attribute of a paragraph or
/// a page layout: the lines top, left, bottom, right and the gray fill.
fn border_attr(sides: &mut [Option<LineStyle>; 4], fill: &mut u8, k: &str, v: &str) {
    match k {
        "fo:border" => {
            if let Some(l) = crate::fmt_build::css_border(v) {
                *sides = [Some(l); 4];
            }
        }
        "fo:background-color" => *fill = crate::fmt_build::gray_of_hex(v).unwrap_or(0),
        _ => {
            if let Some(i) = ["fo:border-top", "fo:border-left", "fo:border-bottom", "fo:border-right"].iter().position(|x| *x == k) {
                sides[i] = crate::fmt_build::css_border(v).or(sides[i]);
            }
        }
    }
}

/// `#rrggbb` → `0xRRGGBB`.
fn hex_color(v: &str) -> Option<u32> {
    let h = v.trim().strip_prefix('#')?;
    if h.len() == 6 && h.is_ascii() { u32::from_str_radix(h, 16).ok() } else { None }
}

fn sinfo(n: &Node) -> SInfo {
    let mut s = SInfo { parent: n.attr("style:parent-style-name").map(String::from), ..Default::default() };
    for k in n.nodes() {
        match k.name.as_str() {
            "style:paragraph-properties" => {
                s.ppr = k.attrs.clone();
                if let Some(dc) = k.child("style:drop-cap") {
                    s.drop = Some(dc.attr("style:lines").and_then(|v| v.parse::<u32>().ok()).unwrap_or(0).min(9) as u8);
                    s.drop_len = match dc.attr("style:length") {
                        Some("word") => 0,
                        v => v.and_then(|v| v.parse::<u32>().ok()).unwrap_or(1).clamp(1, crate::fmt::DropOpt::MAX_CHARS as u32) as u8,
                    };
                    s.drop_shift = dc.attr("style:distance").and_then(len_wpu).map_or(0, |d| (d - 36).clamp(0, crate::fmt::DropOpt::MAX_SHIFT));
                }
                if let Some(ts) = k.child("style:tab-stops") {
                    let mut v = vec![];
                    for t in ts.nodes().filter(|t| t.name == "style:tab-stop") {
                        let Some(pos) = t.attr("style:position").and_then(len_wpu) else { continue };
                        let kind = match t.attr("style:type") {
                            Some("center") => TabKind::Center,
                            Some("right") => TabKind::Right,
                            Some("char") => TabKind::Decimal,
                            _ => TabKind::Left,
                        };
                        let lt = t.attr("style:leader-text").unwrap_or("");
                        let ls = t.attr("style:leader-style").unwrap_or("none");
                        let dot_leader = (!lt.trim().is_empty()) || (ls != "none" && !ls.is_empty());
                        v.push(TabStop { pos, kind, dot_leader });
                    }
                    if !v.is_empty() {
                        s.tabs = Some(v);
                    }
                }
            }
            "style:text-properties" => s.tpr = k.attrs.clone(),
            "style:table-column-properties" => s.col_w = k.attr("style:column-width").and_then(len_wpu),
            "style:table-properties" => {
                s.tbl_brk = k.attr("fo:break-before") == Some("page");
                s.tbl_align = k.attr("table:align").map(String::from);
                s.tbl_left = k.attr("fo:margin-left").and_then(len_wpu);
            }
            "style:table-cell-properties" => {
                let all = k.attr("fo:border").and_then(crate::fmt_build::css_border);
                let pad = k.attr("fo:padding").and_then(len_wpu);
                for (i, side) in ["left", "right", "top", "bottom"].iter().enumerate() {
                    s.cell.lines[i] = k.attr(&format!("fo:border-{side}")).and_then(crate::fmt_build::css_border).or(all);
                    s.cell_pad[i] = k.attr(&format!("fo:padding-{side}")).and_then(len_wpu).or(pad);
                }
                s.cell.fill = k.attr("fo:background-color").and_then(crate::fmt_build::gray_of_hex);
            }
            _ => {}
        }
    }
    s
}

#[derive(Clone)]
struct ListLevel {
    level: usize,
    number: bool,
    bullet: String,
    prefix: String,
    suffix: String,
    /// how the number is written (`1`, `a`, `A`, `i`, `I`), the first
    /// number, how many levels show (`1.2.3`)
    fmt: NumFmt,
    start: u32,
    display: usize,
    /// the text stands behind a tab (not right behind the number or a blank)
    tab: bool,
}

/// `text:label-followed-by` of a list level: a tab unless it says otherwise.
fn label_tab(l: &Node) -> bool {
    !matches!(l.path(&["style:list-level-properties", "style:list-level-label-alignment"]).and_then(|a| a.attr("text:label-followed-by")), Some("nothing" | "space"))
}

/// The paragraph number definition a list style makes: its levels 1 to 8
/// (a level it leaves out, or one without a number, as the paragraph
/// numbers of the program).
fn list_def(levels: &[ListLevel]) -> ParNumDef {
    let mut d = crate::styles::preset(0);
    for l in levels.iter().filter(|l| (1..=8).contains(&l.level)) {
        let k = l.level;
        d.levels[k - 1] = if l.number {
            // (the levels above that show with it, a full stop between them as LibreOffice writes them)
            let shown: Vec<String> = (k + 1 - l.display.clamp(1, k)..=k).map(|m| format!("%{m}")).collect();
            NumLevel { fmt: l.fmt, text: format!("{}{}{}", l.prefix, shown.join("."), l.suffix), start: l.start.max(1) }
        } else {
            NumLevel { fmt: NumFmt::Bullet, text: l.bullet.clone(), start: 1 }
        };
    }
    d
}

#[derive(Default)]
struct Styles {
    fonts: HashMap<String, String>,
    common: HashMap<String, SInfo>,
    auto_c: HashMap<String, SInfo>,
    auto_s: HashMap<String, SInfo>,
    defaults: HashMap<String, SInfo>,
    lists: HashMap<String, Vec<ListLevel>>,
    /// what cells and rows that repeat more than 64 times have made in the
    /// whole file (a few bytes can say a million of them)
    repeated: std::cell::Cell<usize>,
    layouts: HashMap<String, Vec<(String, String)>>,
    /// date formats of the data styles, `1|name` in content.xml
    dates: HashMap<String, String>,
    masters: Vec<Node>,
    /// `text:notes-configuration` of footnotes and endnotes: numbering
    /// method, numbers restarting on each page, first number
    notes: [Option<(u8, bool, u32)>; 2],
    /// the file was written by this program (its dark red is redlined
    /// text, not a print colour)
    own: bool,
}

#[derive(Clone, PartialEq, Debug)]
struct TS {
    attrs: AttrSet,
    font: FontSpec,
    /// `fo:color` (0 = black / automatic)
    color: u32,
}

#[derive(Clone, Default)]
struct PP {
    align: Option<Justify>,
    ml: i32,
    mr: i32,
    ti: i32,
    /// room below the paragraph; the last line is justified too
    mb: i32,
    last: bool,
    lh: Option<u32>,
    bb: bool,
    ba: bool,
    tabs: Option<Vec<TabStop>>,
    /// border lines top, left, bottom, right and the gray fill
    sides: [Option<LineStyle>; 4],
    fill: u8,
    /// … and all of the border: each side, colours, shadow (linefill.rs)
    bx: crate::linefill::OdtBorder,
    /// lines of a drop cap, its length in characters (0 = the first word)
    drop: u8,
    drop_len: u8,
    drop_shift: i32,
}

fn list_levels(n: &Node) -> Vec<ListLevel> {
    let mut v = vec![];
    for l in n.nodes() {
        let level = l.attr("text:level").and_then(|x| x.parse().ok()).unwrap_or(1);
        match l.name.as_str() {
            "text:list-level-style-number" => v.push(ListLevel {
                level,
                number: l.attr("style:num-format").is_some_and(|f| !f.is_empty()),
                bullet: String::new(),
                prefix: l.attr("style:num-prefix").unwrap_or("").to_string(),
                suffix: l.attr("style:num-suffix").unwrap_or("").to_string(),
                fmt: match l.attr("style:num-format").unwrap_or("1") {
                    "a" => NumFmt::LowerLetter,
                    "A" => NumFmt::UpperLetter,
                    "i" => NumFmt::LowerRoman,
                    "I" => NumFmt::UpperRoman,
                    f if f.starts_with("01") => NumFmt::Decimal2,
                    _ => NumFmt::Decimal,
                },
                start: l.attr("text:start-value").and_then(|v| v.parse::<u32>().ok()).unwrap_or(1).clamp(1, 100_000),
                display: l.attr("text:display-levels").and_then(|v| v.parse().ok()).unwrap_or(1),
                tab: label_tab(l),
            }),
            "text:list-level-style-bullet" | "text:list-level-style-image" => {
                let b = l.attr("text:bullet-char").and_then(|b| b.chars().next()).unwrap_or('•');
                let b = if ('\u{e000}'..='\u{f8ff}').contains(&b) || b.is_control() { '•' } else { b };
                v.push(ListLevel { level, number: false, bullet: b.to_string(), prefix: String::new(), suffix: String::new(), fmt: NumFmt::Bullet, start: 1, display: 1, tab: label_tab(l) })
            }
            _ => {}
        }
    }
    v
}

impl Styles {
    /// Load the style sections of a document element.  `content`: its
    /// automatic styles belong to content.xml (else styles.xml).
    fn load(&mut self, root: &Node, content: bool) {
        for sec in root.nodes() {
            match sec.name.as_str() {
                "office:font-face-decls" => {
                    for f in sec.nodes().filter(|f| f.name == "style:font-face") {
                        if let Some(n) = f.attr("style:name") {
                            let fam = f.attr("svg:font-family").map(unquote).filter(|s| !s.is_empty()).unwrap_or_else(|| n.to_string());
                            self.fonts.insert(n.to_string(), fam);
                        }
                    }
                }
                "office:styles" if !content => {
                    for s in sec.nodes() {
                        match s.name.as_str() {
                            "style:style" => {
                                if let (Some(n), Some(f)) = (s.attr("style:name"), s.attr("style:family")) {
                                    self.common.insert(format!("{f}|{n}"), sinfo(s));
                                }
                            }
                            "style:default-style" => {
                                if let Some(f) = s.attr("style:family") {
                                    self.defaults.insert(f.to_string(), sinfo(s));
                                }
                            }
                            "text:list-style" => {
                                if let Some(n) = s.attr("style:name") {
                                    self.lists.insert(n.to_string(), list_levels(s));
                                }
                            }
                            "text:notes-configuration" => {
                                let end = s.attr("text:note-class") == Some("endnote");
                                // (roman numbers and the like stay numbers)
                                let method = match s.attr("style:num-format").unwrap_or("1") {
                                    "a" | "A" => 1,
                                    f if f.contains('*') => 2,
                                    _ => 0,
                                };
                                let per_page = !end && s.attr("text:start-numbering-at") == Some("page");
                                let start = s.attr("text:start-value").and_then(|v| v.parse::<u32>().ok()).unwrap_or(0).min(9998) + 1;
                                self.notes[end as usize] = Some((method, per_page, start));
                            }
                            _ => {}
                        }
                    }
                }
                "office:automatic-styles" => {
                    for s in sec.nodes() {
                        match s.name.as_str() {
                            "style:style" => {
                                if let (Some(n), Some(f)) = (s.attr("style:name"), s.attr("style:family")) {
                                    let m = if content { &mut self.auto_c } else { &mut self.auto_s };
                                    m.insert(format!("{f}|{n}"), sinfo(s));
                                }
                            }
                            "number:date-style" | "number:time-style" => {
                                let on = |k: &Node, a: &str, v: &str| k.attr(a) == Some(v);
                                let kids: Vec<_> = s
                                    .nodes()
                                    .map(|k| (k.name.trim_start_matches("number:").to_string(), on(k, "number:textual", "true"), on(k, "number:style", "long"), node_text(k)))
                                    .collect();
                                if let (Some(n), Some(f)) = (s.attr("style:name"), crate::datefmt51::from_odf(&kids)) {
                                    self.dates.insert(format!("{}|{n}", content as u8), f);
                                }
                            }
                            "style:page-layout" if !content => {
                                if let Some(n) = s.attr("style:name") {
                                    let a = s.child("style:page-layout-properties").map(|p| p.attrs.clone()).unwrap_or_default();
                                    self.layouts.insert(n.to_string(), a);
                                }
                            }
                            "text:list-style" => {
                                if let Some(n) = s.attr("style:name") {
                                    self.lists.insert(n.to_string(), list_levels(s));
                                }
                            }
                            _ => {}
                        }
                    }
                }
                "office:master-styles" if !content => {
                    for m in sec.nodes().filter(|m| m.name == "style:master-page") {
                        self.masters.push(m.clone());
                    }
                }
                _ => {}
            }
        }
    }

    fn get(&self, fam: &str, name: &str, hdr: bool) -> Option<&SInfo> {
        let key = format!("{fam}|{name}");
        let auto = if hdr { &self.auto_s } else { &self.auto_c };
        auto.get(&key).or_else(|| self.common.get(&key))
    }

    /// Style chain root-first (without the default style).
    fn chain(&self, fam: &str, name: Option<&str>, hdr: bool) -> Vec<&SInfo> {
        let mut v = vec![];
        let mut cur = name.map(String::from);
        while let Some(n) = cur {
            if v.len() > 16 {
                break;
            }
            match self.get(fam, &n, hdr) {
                Some(s) => {
                    cur = s.parent.clone();
                    v.push(s);
                }
                None => break,
            }
        }
        v.reverse();
        v
    }

    fn apply_tpr(&self, ts: &mut TS, tpr: &[(String, String)], span: bool) {
        let get = |k: &str| tpr.iter().find(|(a, _)| a == k).map(|(_, v)| v.as_str());
        if let Some(n) = get("style:font-name") {
            ts.font.name = self.fonts.get(n).cloned().unwrap_or_else(|| n.to_string());
        } else if let Some(f) = get("fo:font-family") {
            let f = unquote(f);
            if !f.is_empty() {
                ts.font.name = f;
            }
        }
        const SIZES: [Attr; 5] = [Attr::Fine, Attr::Small, Attr::Large, Attr::VeryLarge, Attr::ExtraLarge];
        if let Some(v) = get("fo:font-size") {
            if let Some(p) = pct_of(v) {
                let rel = match p.round() as i64 {
                    60 => Some(Attr::Fine),
                    80 => Some(Attr::Small),
                    120 => Some(Attr::Large),
                    150 => Some(Attr::VeryLarge),
                    200 => Some(Attr::ExtraLarge),
                    _ => None,
                };
                if let Some(a) = rel {
                    for s in SIZES {
                        ts.attrs.set(s, false);
                    }
                    ts.attrs.set(a, true);
                } else if p > 0.0 {
                    ts.font.size_cpt = ((ts.font.size_cpt as f64 * p / 100.0).round() as u32).clamp(100, 100_000);
                }
            } else if let Some(x) = len_in(v) {
                if x > 0.0 {
                    let new = ((x * 7200.0).round() as u32).clamp(100, 100_000);
                    for s in SIZES {
                        ts.attrs.set(s, false);
                    }
                    // in a span: exactly 60/80/120/150/200 % of the
                    // paragraph size = a WP relative size attribute
                    let rel = [(60, Attr::Fine), (80, Attr::Small), (120, Attr::Large), (150, Attr::VeryLarge), (200, Attr::ExtraLarge)]
                        .into_iter()
                        .find(|(p, _)| span && new == ts.font.size_cpt * p / 100);
                    match rel {
                        Some((_, a)) => ts.attrs.set(a, true),
                        None => ts.font.size_cpt = new,
                    }
                }
            }
        }
        if let Some(v) = get("fo:font-weight") {
            ts.attrs.set(Attr::Bold, v == "bold" || v.parse::<u32>().is_ok_and(|n| n >= 600));
        }
        if let Some(v) = get("fo:font-style") {
            ts.attrs.set(Attr::Italic, v == "italic" || v == "oblique");
        }
        if let Some(v) = get("style:text-underline-style") {
            let on = v != "none";
            let dbl = on && get("style:text-underline-type") == Some("double");
            ts.attrs.set(Attr::Underline, on && !dbl);
            ts.attrs.set(Attr::DblUnderline, dbl);
        }
        if let Some(v) = get("style:text-line-through-style") {
            ts.attrs.set(Attr::Strikeout, v != "none" && get("style:text-line-through-type") != Some("none"));
        }
        if let Some(v) = get("fo:font-variant") {
            ts.attrs.set(Attr::SmallCaps, v == "small-caps");
        }
        if let Some(v) = get("style:text-position") {
            let first = v.split_whitespace().next().unwrap_or("0%");
            let (sup, sub) = match first {
                "super" => (true, false),
                "sub" => (false, true),
                x => {
                    let n = pct_of(x).unwrap_or(0.0);
                    (n > 0.0, n < 0.0)
                }
            };
            ts.attrs.set(Attr::Superscript, sup);
            ts.attrs.set(Attr::Subscript, sub);
        }
        if let Some(v) = get("style:text-outline") {
            ts.attrs.set(Attr::Outline, v == "true");
        }
        if let Some(v) = get("fo:text-shadow") {
            ts.attrs.set(Attr::Shadow, v != "none");
        }
        if let Some(v) = get("text:display") {
            ts.attrs.set(Attr::Hidden, v == "none");
        }
        // print colour; "window font colour" is the automatic one
        if let Some(c) = get("fo:color").and_then(hex_color) {
            ts.color = if self.own && c == 0xC00000 { 0 } else { c };
        }
        if get("style:use-window-font-color") == Some("true") {
            ts.color = 0;
        }
    }

    /// Text state of a paragraph style (default style + chain).
    fn para_ts(&self, name: Option<&str>, hdr: bool) -> TS {
        let mut ts = TS { attrs: AttrSet::default(), font: FontSpec { name: "Times New Roman".into(), size_cpt: 1200 }, color: 0 };
        if let Some(d) = self.defaults.get("paragraph") {
            self.apply_tpr(&mut ts, &d.tpr, false);
        }
        // An automatic paragraph style (LibreOffice moves a size that
        // covers the whole paragraph there) may carry a relative size too.
        let auto = name.is_some_and(|n| {
            let key = format!("paragraph|{n}");
            if hdr { self.auto_s.contains_key(&key) } else { self.auto_c.contains_key(&key) }
        });
        let ch = self.chain("paragraph", name, hdr);
        let last = ch.len().saturating_sub(1);
        for (k, s) in ch.into_iter().enumerate() {
            self.apply_tpr(&mut ts, &s.tpr, auto && k == last && k > 0);
        }
        ts
    }

    fn span_ts(&self, base: &TS, name: Option<&str>, hdr: bool) -> TS {
        let mut ts = base.clone();
        for s in self.chain("text", name, hdr) {
            self.apply_tpr(&mut ts, &s.tpr, true);
        }
        ts
    }

    fn para_props(&self, name: Option<&str>, hdr: bool) -> PP {
        let mut p = PP::default();
        let mut layers: Vec<&SInfo> = self.defaults.get("paragraph").into_iter().collect();
        layers.extend(self.chain("paragraph", name, hdr));
        for s in layers {
            for (k, v) in &s.ppr {
                match k.as_str() {
                    "fo:text-align" => {
                        p.align = Some(match v.as_str() {
                            "center" => Justify::Center,
                            "end" | "right" => Justify::Right,
                            "justify" => Justify::Full,
                            _ => Justify::Left,
                        })
                    }
                    "fo:margin-left" => p.ml = len_wpu(v).unwrap_or(p.ml),
                    "fo:margin-right" => p.mr = len_wpu(v).unwrap_or(p.mr),
                    "fo:text-indent" => p.ti = len_wpu(v).unwrap_or(p.ti),
                    "fo:margin-bottom" => p.mb = len_wpu(v).unwrap_or(p.mb),
                    "fo:text-align-last" => p.last = v == "justify",
                    "fo:line-height" => {
                        p.lh = pct_of(v).filter(|x| *x > 0.0).map(|x| (x.round() as u32).min(1000));
                    }
                    "fo:break-before" => p.bb = v == "page",
                    "fo:break-after" => p.ba = v == "page",
                    _ => {
                        p.bx.attr(k, v);
                        border_attr(&mut p.sides, &mut p.fill, k, v)
                    }
                }
            }
            if s.tabs.is_some() {
                p.tabs = s.tabs.clone();
            }
            if let Some(n) = s.drop {
                p.drop = n;
                p.drop_len = s.drop_len;
                p.drop_shift = s.drop_shift;
            }
        }
        p
    }
}

// ================================================================= read

struct Change {
    del: bool,
    author: String,
    date: String,
    node: Option<Node>,
}

struct Rd<'a> {
    s: &'a Styles,
    changes: &'a HashMap<String, Change>,
    init: &'a InitialFormat,
    hdr: bool,
    els: Vec<El>,
    attrs: AttrSet,
    font: FontSpec,
    ts: Vec<TS>,
    need_sep: bool,
    page_next: bool,
    just: Justify,
    left: i32,
    right: i32,
    spacing: u32,
    tabs: TabSet,
    last_space: bool,
    ins_open: bool,
    in_del: bool,
    prefix: Option<String>,
    /// the number of the next paragraph as codes: a definition to put
    /// before it (a list begins, an item sets its number), its level (from 0)
    num: Option<(usize, bool)>,
    num_def: Option<ParNumDef>,
    /// the list style whose definition stands in the text, and the last
    /// number of each of its levels
    list_cur: Option<String>,
    list_cnt: [u32; 8],
    /// a second definition due behind `num_def` (a list taken up again:
    /// its levels go on from the numbers the first one sets)
    num_def2: Option<ParNumDef>,
    /// `num_def` is the definition of a list that begins (no number yet)
    num_fresh: bool,
    /// the style the list before this one names itself (it may go on with
    /// a list of another style: `list_cur` is that one's)
    list_prev: Option<String>,
    /// the lists so far by `xml:id`: the list each one continues (itself
    /// when it starts one), and for such a first list its style and the
    /// last number of each level; the first list of the one in force
    list_ids: std::collections::HashMap<String, String>,
    list_at: std::collections::HashMap<String, (Option<String>, [u32; 8])>,
    list_root: String,
    list_n: usize,
    in_table: usize,
    /// print colour of the text so far (`[Color]`)
    color: u32,
    /// inside `text:a`: the colour of a link is not a print colour
    in_link: usize,
    /// paragraph border in effect (`[Para Border]`, main text only)
    border: Option<Border>,
    /// the text of a note
    nested: bool,
    /// where the text of the current paragraph begins
    para_at: usize,
    /// the length of the drop caps as the last `[Drop Cap Def]` has it
    drop_len: u8,
    /// … and its Shift Text Right
    drop_shift: i32,
    /// `[First Ln Ind]` and `[Para Spacing]` in effect
    par: (i32, u32),
}

fn is_fmt_code(e: &El) -> bool {
    matches!(
        e,
        El::Code(
            Code::Just(_) | Code::LRMargin { .. } | Code::LineSpacing(_) | Code::TabSet(_) | Code::Font(_) | Code::AttrOn(_) | Code::AttrOff(_)
        )
    )
}

/// `[RevOff][HRt]…[RevOn]` of the same insertion split at a paragraph
/// end by the writer → one insertion containing the `[HRt]`.
fn merge_revs(els: Vec<El>) -> Vec<El> {
    let n = els.len();
    let mut out = Vec::with_capacity(n);
    let mut last: Option<(String, String)> = None;
    let mut skip_on: Option<usize> = None;
    let mut i = 0;
    while i < n {
        match &els[i] {
            El::Code(Code::RevOn { del: false, author, date }) => {
                if skip_on == Some(i) {
                    skip_on = None;
                    i += 1;
                    continue;
                }
                last = Some((author.clone(), date.clone()));
            }
            El::Code(Code::RevOff { del: false }) => {
                if let Some((a, d)) = &last {
                    let mut j = i + 1;
                    if j < n && els[j] == El::Code(Code::HRt) {
                        j += 1;
                        while j < n && is_fmt_code(&els[j]) {
                            j += 1;
                        }
                        if matches!(&els.get(j), Some(El::Code(Code::RevOn { del: false, author, date })) if author == a && date == d) {
                            skip_on = Some(j);
                            i += 1;
                            continue;
                        }
                    }
                }
            }
            _ => {}
        }
        out.push(els[i].clone());
        i += 1;
    }
    out
}

/// The reader closes attributes lazily (at the next text), which puts
/// `[bold]` after the `[HRt]`: move such off-codes before the break, as WP
/// users would have typed it.
fn offs_before_breaks(els: Vec<El>) -> Vec<El> {
    let mut out: Vec<El> = Vec::with_capacity(els.len());
    let mut i = 0;
    while i < els.len() {
        if matches!(els[i], El::Code(Code::HRt | Code::HPg)) {
            let mut j = i + 1;
            while j < els.len()
                && matches!(els[j], El::Code(Code::Just(_) | Code::LRMargin { .. } | Code::LineSpacing(_) | Code::TabSet(_) | Code::Fmt(Fmt::ParaBorder(_) | Fmt::Color(..))))
            {
                j += 1;
            }
            let mut k = j;
            while k < els.len() && matches!(els[k], El::Code(Code::AttrOff(_))) {
                k += 1;
            }
            if k > j {
                out.extend_from_slice(&els[j..k]);
                out.extend_from_slice(&els[i..j]);
                i = k;
                continue;
            }
        }
        out.push(els[i].clone());
        i += 1;
    }
    out
}

fn is_foreign(name: &str) -> bool {
    ["draw:", "svg:", "dr3d:", "form:", "chart:", "math:", "office:binary-data", "office:forms", "presentation:"]
        .iter()
        .any(|p| name.starts_with(p))
}

/// Plain text of a node (for comments).
fn plain(n: &Node, out: &mut String) {
    for k in &n.kids {
        match k {
            Kid::T(t) => out.push_str(t),
            Kid::N(c) => match c.name.as_str() {
                "text:s" => {
                    let c = c.attr("text:c").and_then(|x| x.parse::<usize>().ok()).unwrap_or(1).min(1000);
                    out.push_str(&" ".repeat(c));
                }
                "text:tab" => out.push('\t'),
                "text:line-break" => out.push('\n'),
                "dc:creator" | "dc:date" | "meta:creator-initials" => {}
                _ => plain(c, out),
            },
        }
    }
}

fn collect_paras<'n>(n: &'n Node, out: &mut Vec<&'n Node>) {
    for c in n.nodes() {
        match c.name.as_str() {
            "text:p" | "text:h" => out.push(c),
            "office:change-info" => {}
            _ => collect_paras(c, out),
        }
    }
}

fn first_para(n: &Node) -> Option<&Node> {
    for c in n.nodes() {
        match c.name.as_str() {
            "text:p" | "text:h" => return Some(c),
            "text:tracked-changes" | "text:sequence-decls" => {}
            x if is_foreign(x) => {}
            _ => {
                if let Some(p) = first_para(c) {
                    return Some(p);
                }
            }
        }
    }
    None
}

impl<'a> Rd<'a> {
    fn new(s: &'a Styles, changes: &'a HashMap<String, Change>, init: &'a InitialFormat, hdr: bool) -> Self {
        Rd {
            s,
            changes,
            init,
            hdr,
            els: vec![],
            attrs: AttrSet::default(),
            font: init.font.clone(),
            ts: vec![],
            need_sep: false,
            page_next: false,
            just: init.justify,
            left: init.left,
            right: init.right,
            spacing: 100,
            tabs: TabSet::default_tabs(),
            last_space: true,
            ins_open: false,
            in_del: false,
            prefix: None,
            num: None,
            num_def: None,
            list_cur: None,
            list_cnt: [0; 8],
            num_fresh: false,
            list_prev: None,
            num_def2: None,
            list_ids: Default::default(),
            list_at: Default::default(),
            list_root: String::new(),
            list_n: 0,
            in_table: 0,
            color: 0,
            in_link: 0,
            border: None,
            nested: false,
            para_at: 0,
            drop_len: 1,
            drop_shift: 0,
            par: (0, 100),
        }
    }

    fn sub(&self, hdr: bool) -> Rd<'a> {
        Rd { nested: true, ..Rd::new(self.s, self.changes, self.init, hdr) }
    }

    fn finish(mut self) -> Vec<El> {
        if self.ins_open {
            self.els.push(El::Code(Code::RevOff { del: false }));
        }
        let els = merge_revs(std::mem::take(&mut self.els));
        crate::rtf::finish_els(offs_before_breaks(els), self.attrs)
    }

    fn sync(&mut self) {
        let t = self.ts.last().cloned().unwrap_or_else(|| TS { attrs: AttrSet::default(), font: self.init.font.clone(), color: 0 });
        // print colour: a [Color] code wherever the colour of the text changes
        let color = if self.in_link > 0 { 0 } else { t.color };
        if color != self.color {
            let (r, g, b) = crate::pcolor::from_rgb(color);
            self.els.push(El::Code(Code::Fmt(Fmt::Color(r, g, b))));
            self.color = color;
        }
        crate::rtf::sync_attrs(&mut self.els, &mut self.attrs, &mut self.font, t.attrs, t.font);
    }

    /// Attributes and font for a code that stands outside the spans (a
    /// note, a comment): the print colour stays as it is.
    /// The text of an annotation, bold and the like with it.
    fn note_text(&self, n: &Node, attrs: AttrSet, out: &mut String) {
        for k in &n.kids {
            match k {
                Kid::N(c) if c.name == "text:span" => {
                    let base = TS { attrs, font: self.init.font.clone(), color: 0 };
                    let own = self.s.span_ts(&base, c.attr("text:style-name"), self.hdr).attrs;
                    out.push_str(&crate::comments::change(attrs, own));
                    self.note_text(c, own, out);
                    out.push_str(&crate::comments::change(own, attrs));
                }
                Kid::N(c) if matches!(c.name.as_str(), "text:s" | "text:tab" | "text:line-break" | "dc:creator" | "dc:date" | "meta:creator-initials") => {
                    plain(&Node { kids: vec![k.clone()], ..Default::default() }, out)
                }
                Kid::N(c) => self.note_text(c, attrs, out),
                Kid::T(t) => out.push_str(&crate::comments::plain(t)),
            }
        }
    }

    fn sync_attrs(&mut self) {
        let t = self.ts.last().cloned().unwrap_or_else(|| TS { attrs: AttrSet::default(), font: self.init.font.clone(), color: 0 });
        crate::rtf::sync_attrs(&mut self.els, &mut self.attrs, &mut self.font, t.attrs, t.font);
    }

    fn close_attrs(&mut self) {
        let f = self.font.clone();
        crate::rtf::sync_attrs(&mut self.els, &mut self.attrs, &mut self.font, AttrSet::default(), f);
    }

    fn put(&mut self, e: El) {
        self.sync();
        self.els.push(e);
    }

    fn sep(&mut self, page: bool) {
        if self.need_sep {
            self.els.push(El::Code(if page { Code::HPg } else { Code::HRt }));
        } else if page && !self.els.is_empty() {
            self.els.push(El::Code(Code::HPg));
        }
        self.need_sep = true;
    }

    fn blocks(&mut self, n: &Node) {
        for c in n.nodes() {
            self.block(c);
        }
    }

    fn block(&mut self, c: &Node) {
        match c.name.as_str() {
            "text:p" | "text:h" => self.para(c),
            "table:table" => self.table(c),
            "text:list" => self.list(c, None, 0),
            "text:tracked-changes" | "text:sequence-decls" | "text:variable-decls" | "text:user-field-decls" | "text:dde-connection-decls"
            | "table:calculation-settings" | "table:content-validations" | "table:label-ranges" | "text:soft-page-break" | "office:annotation"
            | "text:note-citation" => {}
            x if is_foreign(x) || x.ends_with("-source") || x.starts_with("office:change") => {}
            _ => self.blocks(c),
        }
    }

    fn list(&mut self, n: &Node, inherited: Option<&str>, level: usize) {
        let style = n.attr("text:style-name").or(inherited).map(String::from);
        let info = style.as_deref().and_then(|s| self.s.lists.get(s)).and_then(|v| v.iter().find(|l| l.level == level + 1)).cloned();
        // in the main text the numbers are paragraph numbers ([Par Num Def],
        // [Par Num:Auto] behind a tab for each level); in a note, a header
        // or a footer they are the text they show
        let codes = !self.hdr && !self.nested && level < 8 && style.as_deref().is_some_and(|s| self.s.lists.contains_key(s));
        if codes && level == 0 {
            // a list starts its numbers again, unless it goes on with the one before it
            // (`text:continue-list`: with the list of that id, whatever
            // stands between; `text:continue-numbering`: with the list
            // before it when that has the same style)
            self.list_n += 1;
            let from = n.attr("text:continue-list").and_then(|id| self.list_ids.get(id)).cloned();
            let root = match &from {
                Some(r) => r.clone(),
                None if n.attr("text:continue-numbering") == Some("true") && (self.list_cur == style || self.list_prev == style) && !self.list_root.is_empty() => self.list_root.clone(),
                None => format!("#{}", self.list_n),
            };
            self.list_prev = style.clone();
            if let Some(id) = n.attr("xml:id") {
                self.list_ids.insert(id.to_string(), root.clone());
            }
            if root != self.list_root {
                if !self.list_root.is_empty() {
                    self.list_at.insert(self.list_root.clone(), (self.list_cur.clone(), self.list_cnt));
                }
                self.num_def2 = None;
                match self.list_at.get(&root).cloned() {
                    Some((st, cnt)) => {
                        // taken up again behind another list: a definition
                        // that sets the numbers, and behind it one whose
                        // levels go on from there (so that a level starts
                        // at 1 again when the one above it counts)
                        let own = st.as_deref().and_then(|s| self.s.lists.get(s)).map(|v| list_def(v)).unwrap_or_else(|| crate::styles::preset(0));
                        let (mut a, mut b) = (own.clone(), own.clone());
                        for k in 0..8 {
                            a.levels[k].start = cnt[k] + 1;
                            b.levels[k].start = if own.levels[k].start <= 1 { crate::styles::GO_ON } else { cnt[k] + 1 };
                        }
                        if (1..8).any(|k| cnt[k] + 1 != own.levels[k].start.max(1) && own.levels[k].start <= 1) {
                            self.num_def2 = Some(b);
                        }
                        self.num_def = Some(a);
                        self.num_fresh = false;
                        self.list_cur = st;
                        self.list_cnt = cnt;
                    }
                    None => {
                        self.num_def = style.as_deref().and_then(|s| self.s.lists.get(s)).map(|v| list_def(v));
                        self.num_fresh = true;
                        self.list_cur = style.clone();
                        self.list_cnt = [0; 8];
                    }
                }
                self.list_root = root;
            }
        }
        let mut counter = 0;
        for item in n.nodes() {
            let header = match item.name.as_str() {
                "text:list-item" => false,
                "text:list-header" => true,
                _ => continue,
            };
            if !header {
                counter += 1;
                if let Some(sv) = item.attr("text:start-value").and_then(|v| v.parse::<usize>().ok()) {
                    counter = sv.min(100_000);
                }
            }
            self.num = None;
            if codes && !header && info.as_ref().is_some_and(|l| l.number || !l.bullet.is_empty()) {
                // an item with a number of its own: the definition again,
                // starting there (the other levels go on where they are)
                if let Some(sv) = item.attr("text:start-value").and_then(|v| v.parse::<u32>().ok()).filter(|sv| *sv != self.list_cnt[level] + 1 || self.num_def.is_some()) {
                    // (a list that begins here keeps the starts of the levels above)
                    let fresh = self.num_def.is_some();
                    let mut def = self.num_def.take().or_else(|| self.list_cur.as_deref().and_then(|s| self.s.lists.get(s)).map(|v| list_def(v))).unwrap_or_else(|| crate::styles::preset(0));
                    let sv = sv.clamp(1, 100_000);
                    let own = def.levels[level].start;
                    for (k, l) in def.levels.iter_mut().enumerate() {
                        l.start = if k == level { sv } else if k < level && !fresh { crate::styles::GO_ON } else { l.start };
                    }
                    // (below the first level: the level starts at 1 again
                    // when the one above it counts, so a second definition
                    // lets it go on from the number set)
                    self.num_def2 = (level > 0 && own <= 1 && sv != 1).then(|| {
                        let mut b = def.clone();
                        for l in b.levels[..=level].iter_mut() {
                            if l.start <= 1 {
                                l.start = crate::styles::GO_ON;
                            }
                        }
                        b.levels[level].start = crate::styles::GO_ON;
                        b
                    });
                    self.list_cnt[level] = sv - 1;
                    self.num_def = Some(def);
                }
                self.list_cnt[level] += 1;
                for c in self.list_cnt.iter_mut().skip(level + 1) {
                    *c = 0;
                }
                self.num = Some((level, info.as_ref().is_none_or(|l| l.tab)));
            }
            self.prefix = if header || self.num.is_some() {
                None
            } else {
                match &info {
                    Some(l) if l.number => Some(format!("{}{}{} ", l.prefix, counter, l.suffix)),
                    Some(l) if !l.number && !l.bullet.is_empty() => Some(format!("{} ", l.bullet)),
                    Some(_) => None,
                    None => Some("• ".into()),
                }
            };
            for c in item.nodes() {
                if c.name == "text:list" {
                    self.list(c, style.as_deref(), level + 1);
                } else {
                    self.block(c);
                }
            }
            self.prefix = None;
            self.num = None;
        }
    }

    fn para(&mut self, n: &Node) {
        let sn = n.attr("text:style-name");
        let pp = self.s.para_props(sn, self.hdr);
        let page = (pp.bb || std::mem::take(&mut self.page_next)) && self.in_table == 0;
        self.sep(page);
        self.page_next = pp.ba;
        let just = match pp.align.unwrap_or(Justify::Left) {
            Justify::Full if pp.last => Justify::FullAll,
            j => j,
        };
        if just != self.just {
            self.els.push(El::Code(Code::Just(just)));
            self.just = just;
        }
        let hang = pp.ti < 0 && (pp.ti + 600).abs() <= 12 && pp.ml + pp.ti >= 0;
        let base_ml = if hang { pp.ml + pp.ti } else { pp.ml };
        let (left, right) = (self.init.left + base_ml, self.init.right + pp.mr);
        if (left, right) != (self.left, self.right) {
            self.els.push(El::Code(Code::LRMargin { left, right }));
            self.left = left;
            self.right = right;
        }
        let sp = pp.lh.unwrap_or(100);
        if sp != self.spacing {
            self.els.push(El::Code(Code::LineSpacing(sp)));
            self.spacing = sp;
        }
        let tabs = match &pp.tabs {
            Some(v) => TabSet { stops: v.iter().map(|t| TabStop { pos: t.pos + pp.ml - base_ml, ..*t }).collect(), relative: true },
            None => TabSet::default_tabs(),
        };
        if tabs != self.tabs {
            self.els.push(El::Code(Code::TabSet(tabs.clone())));
            self.tabs = tabs;
        }
        // border and fill of the paragraph (main text outside tables)
        if !self.hdr && !self.nested && self.in_table == 0 {
            // (each side its own line and colour, the shadow, a fill in colour)
            let b = pp.bx.deco().map(crate::fmt::Border::from_deco);
            if b != self.border {
                self.els.push(El::Code(Code::Fmt(Fmt::ParaBorder(b))));
                self.border = b;
            }
        }
        self.ts.clear();
        self.ts.push(self.s.para_ts(sn, self.hdr));
        self.last_space = true;
        if hang {
            self.put(El::Code(Code::Indent));
            self.els.push(El::Code(Code::MarRel));
        }
        // first line indent, and the room below as paragraph spacing (of
        // its line height)
        let first = if hang { 0 } else { pp.ti };
        let sp = if pp.mb > 12 { self.ts.last().map_or(100, |t| crate::layout::spacing_of_room(crate::layout::para_line(&t.font, sp.max(50), None), (pp.mb as i64 * 6 / 5) as i32)) } else { 100 };
        if !self.hdr && !self.nested && self.in_table == 0 {
            if first != self.par.0 {
                self.els.push(El::Code(Code::Fmt(Fmt::FirstIndent(first))));
                self.par.0 = first;
            }
            if sp.abs_diff(self.par.1) > 2 {
                self.els.push(El::Code(Code::Fmt(Fmt::ParaSpacing(sp))));
                self.par.1 = sp;
            }
        } else if first > 0 {
            self.put(El::Code(Code::Tab));
        }
        if let Some(p) = self.prefix.take() {
            for c in p.chars() {
                self.put(El::Ch(c));
            }
        }
        if let Some((level, tab)) = self.num.take() {
            if let Some(mut def) = self.num_def.take() {
                if std::mem::take(&mut self.num_fresh) {
                    // (the first number of a list below its first level:
                    // a level above it shows the number it starts with,
                    // as if it had an item; with us a level shows its
                    // last number; a level of bullets has no number)
                    for l in def.levels.iter_mut().take(level) {
                        if !matches!(l.fmt, NumFmt::Bullet) && l.start < crate::styles::GO_ON - 1 {
                            l.start += 1;
                        }
                    }
                }
                self.els.push(El::Code(Code::ParNumDef(def)));
                if let Some(def) = self.num_def2.take() {
                    self.els.push(El::Code(Code::ParNumDef(def)));
                }
            }
            for _ in 0..level {
                self.els.push(El::Code(Code::Tab));
            }
            self.put(El::Code(Code::ParNum(None)));
            if tab {
                self.els.push(El::Code(Code::Indent));
            }
            self.last_space = true;
        }
        if pp.drop >= 2 {
            if (pp.drop_len, pp.drop_shift) != (self.drop_len, self.drop_shift) {
                (self.drop_len, self.drop_shift) = (pp.drop_len, pp.drop_shift);
                self.els.push(El::Code(Code::Fmt(Fmt::DropCapOpt(Box::new(crate::fmt::DropOpt { chars: pp.drop_len, shift: pp.drop_shift, ..Default::default() })))));
            }
            self.els.push(El::Code(Code::Fmt(Fmt::DropCap { lines: pp.drop, margin: false })));
        }
        self.para_at = self.els.len();
        self.inline(n);
    }

    fn text_char(&mut self, c: char) {
        match c {
            ' ' | '\t' | '\n' | '\r' => {
                if !self.last_space {
                    self.put(El::Ch(' '));
                    self.last_space = true;
                }
            }
            '\u{a0}' => {
                self.put(El::Code(Code::HardSpace));
                self.last_space = false;
            }
            '\u{ad}' => {
                self.put(El::Code(Code::SoftHyphen));
                self.last_space = false;
            }
            '\u{2011}' => {
                self.put(El::Code(Code::HardHyphen));
                self.last_space = false;
            }
            c if c.is_control() => {}
            c => {
                self.put(El::Ch(c));
                self.last_space = false;
            }
        }
    }

    fn inline(&mut self, n: &Node) {
        for k in &n.kids {
            match k {
                Kid::T(t) => {
                    for c in t.chars() {
                        self.text_char(c);
                    }
                }
                Kid::N(e) => self.inline_el(e),
            }
        }
    }

    fn inline_el(&mut self, e: &Node) {
        match e.name.as_str() {
            "text:s" => {
                let c = e.attr("text:c").and_then(|x| x.parse::<usize>().ok()).unwrap_or(1).clamp(1, 1000);
                for _ in 0..c {
                    self.put(El::Ch(' '));
                }
                self.last_space = false;
            }
            "text:tab" => {
                self.put(El::Code(Code::Tab));
                self.last_space = false;
            }
            "text:page-number" if matches!(e.attr("text:select-page"), None | Some("current")) => {
                self.put(El::Code(Code::Fmt(Fmt::InsertPgNum("\u{2}".into()))));
                self.last_space = false;
            }
            // (a date that is not fixed: a code; another one is its text)
            "text:date" | "text:time" if e.attr("text:fixed") != Some("true") && e.attr("style:data-style-name").is_some_and(|n| self.s.dates.contains_key(&format!("{}|{n}", !self.hdr as u8))) => {
                let f = self.s.dates[&format!("{}|{}", !self.hdr as u8, e.attr("style:data-style-name").unwrap_or(""))].clone();
                self.put(El::Code(Code::DateCode(f)));
                self.last_space = false;
            }
            "text:line-break" => {
                self.put(El::Code(Code::HRt));
                self.last_space = false;
            }
            "text:span" => {
                let base = self.ts.last().cloned().unwrap_or_else(|| self.s.para_ts(None, self.hdr));
                let t = self.s.span_ts(&base, e.attr("text:style-name"), self.hdr);
                self.ts.push(t);
                self.inline(e);
                self.ts.pop();
            }
            // What LibreOffice makes of the drop cap of a Word or RTF file:
            // a text frame at the start of the paragraph that holds the
            // letter alone, in lines as high as the cap (6 lines to an inch).
            "draw:frame" if !self.in_del && self.in_table == 0 && !self.els[self.para_at.min(self.els.len())..].iter().any(|x| x.is_char()) => {
                let paras: Vec<&Node> = e.child("draw:text-box").map(|b| b.nodes().filter(|p| p.name == "text:p").collect()).unwrap_or_default();
                let [p] = paras[..] else { return };
                let mut t = String::new();
                plain(p, &mut t);
                let mut cs = t.trim().chars();
                let (Some(c), None) = (cs.next(), cs.next()) else { return };
                let lh = self.s.chain("paragraph", p.attr("text:style-name"), self.hdr).iter().rev().find_map(|s| s.ppr.iter().find(|(k, _)| k == "fo:line-height")).and_then(|(_, v)| len_in(v));
                let lines = lh.map_or(3, |x| (x * 6.0).round() as i64).clamp(2, 9) as u8;
                self.els.push(El::Code(Code::Fmt(Fmt::DropCap { lines, margin: false })));
                self.put(El::Ch(c));
                self.last_space = false;
            }
            "text:a" => {
                self.in_link += 1;
                self.inline(e);
                self.in_link -= 1;
            }
            "text:note" => {
                if self.in_del {
                    return;
                }
                self.sync_attrs();
                let kind = if e.attr("text:note-class") == Some("endnote") { NoteKind::End } else { NoteKind::Foot };
                let mut sub = self.sub(self.hdr);
                if let Some(b) = e.child("text:note-body") {
                    sub.blocks(b);
                }
                let mut els = sub.finish();
                while matches!(els.last(), Some(El::Code(Code::HRt))) {
                    els.pop();
                }
                self.els.push(El::Code(Code::Note { kind, els }));
                self.last_space = false;
            }
            "office:annotation" => {
                self.sync_attrs();
                let mut s = String::new();
                let mut first = true;
                for p in e.nodes() {
                    if matches!(p.name.as_str(), "dc:creator" | "dc:date" | "meta:creator-initials") {
                        continue;
                    }
                    let mut paras = vec![];
                    if p.name == "text:p" || p.name == "text:h" {
                        paras.push(p);
                    } else {
                        collect_paras(p, &mut paras);
                    }
                    for q in paras {
                        if !first {
                            s.push('\n');
                        }
                        first = false;
                        self.note_text(q, AttrSet::default(), &mut s);
                    }
                }
                self.els.push(El::Code(Code::Comment(crate::comments::joined(&s))));
            }
            "text:change-start" if !self.in_del => {
                if let Some(c) = e.attr("text:change-id").and_then(|id| self.changes.get(id)) {
                    if !c.del && !self.ins_open {
                        self.sync();
                        self.els.push(El::Code(Code::RevOn { del: false, author: c.author.clone(), date: c.date.clone() }));
                        self.ins_open = true;
                    }
                }
            }
            "text:change-end" if !self.in_del => {
                if let Some(c) = e.attr("text:change-id").and_then(|id| self.changes.get(id)) {
                    if !c.del && self.ins_open {
                        self.sync();
                        self.els.push(El::Code(Code::RevOff { del: false }));
                        self.ins_open = false;
                    }
                }
            }
            "text:change" if !self.in_del => {
                let changes = self.changes;
                let Some(c) = e.attr("text:change-id").and_then(|id| changes.get(id)) else { return };
                let Some(node) = c.node.as_ref().filter(|_| c.del) else { return };
                let reopen = self.ins_open;
                if reopen {
                    self.els.push(El::Code(Code::RevOff { del: false }));
                    self.ins_open = false;
                }
                self.close_attrs();
                self.els.push(El::Code(Code::RevOn { del: true, author: c.author.clone(), date: c.date.clone() }));
                let saved = (self.ts.clone(), self.last_space);
                self.in_del = true;
                let mut paras = vec![];
                collect_paras(node, &mut paras);
                for (k, p) in paras.into_iter().enumerate() {
                    if k > 0 {
                        self.els.push(El::Code(Code::HRt));
                    }
                    self.ts = vec![self.s.para_ts(p.attr("text:style-name"), self.hdr)];
                    self.last_space = true;
                    self.inline(p);
                }
                self.in_del = false;
                self.close_attrs();
                self.els.push(El::Code(Code::RevOff { del: true }));
                (self.ts, self.last_space) = saved;
                if reopen {
                    self.els.push(El::Code(Code::RevOn { del: false, author: String::new(), date: String::new() }));
                    // restore the author/date of the surrounding insertion
                    if let Some(El::Code(Code::RevOn { author, date, .. })) =
                        self.els.iter().rev().skip(1).find(|x| matches!(x, El::Code(Code::RevOn { del: false, .. }))).cloned()
                    {
                        if let Some(El::Code(Code::RevOn { author: a, date: d, .. })) = self.els.last_mut() {
                            *a = author;
                            *d = date;
                        }
                    }
                    self.ins_open = true;
                }
            }
            "text:change-start" | "text:change-end" | "text:change" => {}
            "text:soft-page-break" | "office:annotation-end" | "text:note-citation" | "text:bookmark" | "text:bookmark-start" | "text:bookmark-end"
            | "text:reference-mark" | "text:reference-mark-start" | "text:reference-mark-end" | "text:ruby-text" => {}
            "text:p" | "text:h" | "text:list" | "table:table" => {} // not allowed inline
            x if is_foreign(x) => {}
            _ => self.inline(e),
        }
    }

    fn table(&mut self, t: &Node) {
        fn repeats(n: &Node, what: &str) -> usize {
            n.attr(what).and_then(|v| v.parse::<usize>().ok()).unwrap_or(1).max(1)
        }
        fn cells(row: &Node) -> impl Iterator<Item = &Node> {
            row.nodes().filter(|c| c.name == "table:table-cell" || c.name == "table:covered-table-cell")
        }
        // a cell without content that goes on for more than 64 columns
        fn filler(cell: &Node) -> bool {
            cell.nodes().next().is_none() && repeats(cell, "table:number-columns-repeated") > 64
        }
        // how many columns a row has, without the empty ones to the end of
        // a sheet
        fn extent(row: &Node) -> usize {
            let (mut n, mut last) = (0usize, 0);
            for c in cells(row) {
                n = n.saturating_add(repeats(c, "table:number-columns-repeated")).min(MAX_COLS);
                if !filler(c) {
                    last = n;
                }
            }
            last
        }
        /// More columns than that no repeated cell makes.
        const MAX_COLS: usize = 1024;
        // `header`: the number of rows at the top that stand in
        // <table:table-header-rows>
        fn rows<'n>(n: &'n Node, out: &mut Vec<&'n Node>, in_header: bool, header: &mut usize) {
            for c in n.nodes() {
                match c.name.as_str() {
                    // (a table of 100,000 rows is none of a document)
                    "table:table-row" if out.len() < 100_000 => {
                        // (what repeats leaves room for the rows behind it)
                        let rep = repeats(c, "table:number-rows-repeated").min(50_000usize.saturating_sub(out.len()).max(1));
                        for _ in 0..rep {
                            if in_header && *header == out.len() {
                                *header += 1;
                            }
                            out.push(c);
                        }
                    }
                    "table:table-header-rows" => rows(c, out, true, header),
                    "table:table-rows" | "table:table-row-group" => rows(c, out, in_header, header),
                    _ => {}
                }
            }
        }
        fn cols(n: &Node, s: &Styles, hdr: bool, out: &mut Vec<Option<i32>>) {
            for c in n.nodes() {
                match c.name.as_str() {
                    "table:table-column" => {
                        let rep = repeats(c, "table:number-columns-repeated").min(MAX_COLS);
                        let w = c.attr("table:style-name").and_then(|sn| s.get("table-column", sn, hdr)).and_then(|i| i.col_w);
                        for _ in 0..rep {
                            if out.len() < MAX_COLS {
                                out.push(w);
                            }
                        }
                    }
                    "table:table-header-columns" | "table:table-columns" | "table:table-column-group" => cols(c, s, hdr, out),
                    _ => {}
                }
            }
        }
        let mut rv = vec![];
        let mut tin = crate::fmt_build::TableIn::default();
        rows(t, &mut rv, false, &mut tin.header_rows);
        // (empty rows to the end of a sheet are one)
        while let [.., a, b] = rv[..] {
            if !std::ptr::eq(a, b) || repeats(b, "table:number-rows-repeated") <= 64 || cells(b).any(|c| c.nodes().next().is_some()) {
                break;
            }
            rv.pop();
        }
        tin.header_rows = tin.header_rows.min(rv.len());
        if self.in_table > 0 {
            // WP tables cannot nest: flatten into tabs / lines
            self.sep(false);
            self.need_sep = false;
            for (ri, row) in rv.iter().enumerate() {
                if ri > 0 {
                    self.els.push(El::Code(Code::HRt));
                }
                for (ci, cell) in row.nodes().filter(|c| c.name == "table:table-cell").enumerate() {
                    if ci > 0 {
                        self.put(El::Code(Code::Tab));
                    }
                    self.need_sep = false;
                    self.blocks(cell);
                }
            }
            self.need_sep = true;
            return;
        }
        let brk = t.attr("table:style-name").and_then(|sn| self.s.get("table", sn, self.hdr)).is_some_and(|i| i.tbl_brk);
        let page = brk || std::mem::take(&mut self.page_next);
        self.sep(page);
        self.close_attrs();
        let mut cv = vec![];
        cols(t, self.s, self.hdr, &mut cv);
        let def_at = self.els.len();
        self.els.push(El::Code(Code::TblDef { cols: vec![] }));
        self.in_table += 1;
        let mut max_cells = 0;
        let wide = rv.iter().enumerate().filter(|(k, r)| *k == 0 || !std::ptr::eq(**r, rv[k - 1])).map(|(_, r)| extent(r)).max().unwrap_or(0).max(1);
        // (no more of what repeats: `Styles::repeated`)
        let full = |more: usize| {
            self.s.repeated.set(self.s.repeated.get() + more);
            self.s.repeated.get() > 1_000_000
        };
        let (mut same, mut row_at) = (0, 0);
        for (ri, row) in rv.iter().enumerate() {
            same = if ri > 0 && std::ptr::eq(*row, rv[ri - 1]) { same + 1 } else { 0 };
            if same > 0 && self.els.len() - def_at > 1_000_000 || same >= 64 && full(self.els.len() - row_at) {
                continue;
            }
            row_at = self.els.len();
            self.close_attrs();
            self.els.push(El::Code(Code::Row));
            let mut ncell = 0;
            let last = cells(row).filter(|c| !filler(c)).last();
            let mut behind = last.is_none();
            for cell in cells(row) {
                // (those between cells with content stay, those behind the
                // last one fill the row up to the width of the table)
                let most = if behind { wide } else { MAX_COLS };
                behind |= last.is_some_and(|l| std::ptr::eq(l, cell));
                if ncell >= most && most == wide {
                    continue;
                }
                let rep = repeats(cell, "table:number-columns-repeated").min(most.saturating_sub(ncell).max(1));
                let mut cell_at = self.els.len();
                // a cell hidden under a joined cell stays as an empty cell
                let covered = cell.name == "table:covered-table-cell";
                let span = |a: &str| cell.attr(a).and_then(|v| v.parse::<usize>().ok()).unwrap_or(1).clamp(1, 255) as u8;
                let (sc, sr) = (span("table:number-columns-spanned"), span("table:number-rows-spanned"));
                let style = cell.attr("table:style-name").and_then(|sn| self.s.get("table-cell", sn, self.hdr));
                for k in 0..rep {
                    // (what repeats is an empty cell or a few words: rows
                    // and cells that repeat 64 times each say one of a
                    // megabyte 4096 times)
                    if k > 0 && self.els.len() - def_at > 1_000_000 || k >= 64 && full(self.els.len() - cell_at) {
                        break;
                    }
                    cell_at = self.els.len();
                    self.close_attrs();
                    self.els.push(El::Code(Code::Cell));
                    self.need_sep = false;
                    if let Some(st) = style {
                        *tin.cell(ri, ncell) = st.cell;
                        // the spacing of the table: that of its first cell
                        if tin.pad.iter().all(|p| p.is_none()) {
                            tin.pad = st.cell_pad;
                        }
                    }
                    if covered {
                        ncell += 1;
                        continue;
                    }
                    if sc > 1 || sr > 1 {
                        self.els.push(El::Code(Code::Join { cols: sc, rows: sr }));
                    }
                    self.blocks(cell);
                    ncell += 1;
                }
            }
            max_cells = max_cells.max(ncell);
        }
        self.close_attrs();
        self.els.push(El::Code(Code::TblOff));
        self.in_table -= 1;
        let ncols = max_cells.max(1);
        let text_w = (self.init.page_width - self.init.left - self.init.right).max(1200);
        let known: Vec<i32> = cv.iter().flatten().copied().collect();
        let mut widths: Vec<i32> = if known.len() == cv.len() && !cv.is_empty() { known } else { vec![] };
        if widths.len() > ncols {
            widths.truncate(ncols);
        }
        if widths.len() < ncols {
            let rest = (text_w - widths.iter().sum::<i32>()).max(600 * (ncols - widths.len()) as i32);
            let w = rest / (ncols - widths.len()) as i32;
            widths.resize(ncols, w);
        }
        // position: "margins" (as wide as the text) is how LibreOffice
        // makes every table, with columns that fill the width; it only
        // counts as Full when the columns do not fill it themselves
        let style = t.attr("table:style-name").and_then(|sn| self.s.get("table", sn, self.hdr));
        let total: i32 = widths.iter().sum();
        tin.pos = match style.and_then(|i| i.tbl_align.as_deref()) {
            Some("center") => Some(TblPos::Center),
            Some("right") => Some(TblPos::Right),
            Some("margins") if (total - text_w).abs() > text_w / 100 => Some(TblPos::Full),
            Some("left") => style.and_then(|i| i.tbl_left).filter(|m| m.abs() > 20).map(|m| TblPos::Set((self.init.left + m).max(0))),
            _ => None,
        };
        if let El::Code(Code::TblDef { cols }) = &mut self.els[def_at] {
            *cols = widths;
        }
        crate::fmt_build::apply_table_in(&mut self.els, def_at, &tin);
        self.need_sep = false;
    }
}

fn convert(content: &Node, styles: Option<&Node>, meta: Option<&Node>) -> Document {
    let mut s = Styles::default();
    let meta = meta.and_then(|m| if m.name == "office:meta" { Some(m) } else { m.child("office:meta") });
    s.own = meta.and_then(|m| m.child("meta:generator")).is_some_and(|g| {
        let mut t = String::new();
        plain(g, &mut t);
        t.trim_start().starts_with("Blue Screen Writer")
    });
    if let Some(st) = styles {
        s.load(st, false);
    }
    s.load(content, true);
    let mut d = Document::new();
    let mut init = InitialFormat::default();
    let mut page_border = None;
    let master = s.masters.iter().find(|m| m.attr("style:name") == Some("Standard")).or(s.masters.first());
    if let Some(pl) = master.and_then(|m| m.attr("style:page-layout-name")).and_then(|n| s.layouts.get(n)) {
        for (k, v) in pl {
            let Some(w) = len_wpu(v) else { continue };
            match k.as_str() {
                "fo:page-width" if w > 600 => init.page_width = w,
                "fo:page-height" if w > 600 => init.page_height = w,
                "fo:margin-left" if w >= 0 => init.left = w,
                "fo:margin-right" if w >= 0 => init.right = w,
                "fo:margin-top" if w >= 0 => init.top = w,
                "fo:margin-bottom" if w >= 0 => init.bottom = w,
                _ => {}
            }
        }
        // Page border: it stands inside the margins, so the text begins
        // behind margin, line and padding.
        let get = |k: &str| pl.iter().find(|(a, _)| a == k).map(|(_, v)| v.as_str());
        let (mut sides, mut fill) = ([None; 4], 0);
        let mut bx = crate::linefill::OdtBorder::default();
        for (k, v) in pl {
            border_attr(&mut sides, &mut fill, k, v);
            bx.attr(k, v);
        }
        for (i, side) in ["top", "left", "bottom", "right"].iter().enumerate() {
            if sides[i].is_none_or(|l| l == LineStyle::None) {
                continue;
            }
            let v = get(&format!("fo:border-{side}")).or(get("fo:border")).unwrap_or("");
            let line = v.split_whitespace().find_map(crate::fmt_build::css_len_pt).map_or(0, |p| (p * WPU_PER_INCH as f64 / 72.0).round() as i32);
            let pad = get(&format!("fo:padding-{side}")).or(get("fo:padding")).and_then(len_wpu).unwrap_or(0);
            let m = [&mut init.top, &mut init.left, &mut init.bottom, &mut init.right];
            *m.into_iter().nth(i).unwrap() += (line + pad).clamp(0, 1200);
        }
        let _ = fill;
        page_border = bx.deco().map(crate::fmt::Border::from_deco);
    }
    init.font = s.para_ts(Some("Standard"), false).font;
    init.line_spacing = 100;
    init.tabs = TabSet::default_tabs();
    let text = content.path(&["office:body", "office:text"]);
    let mut changes = HashMap::new();
    if let Some(tc) = text.and_then(|t| t.child("text:tracked-changes")) {
        d.track = tc.attr("text:track-changes") != Some("false");
        for r in tc.nodes().filter(|r| r.name == "text:changed-region") {
            let Some(id) = r.attr("text:id").or_else(|| r.attr("xml:id")) else { continue };
            let Some(kind) = r.nodes().find(|k| matches!(k.name.as_str(), "text:insertion" | "text:deletion" | "text:format-change")) else { continue };
            let info = kind.child("office:change-info");
            let txt = |tag: &str| {
                let mut s = String::new();
                if let Some(n) = info.and_then(|i| i.child(tag)) {
                    plain(n, &mut s);
                }
                s
            };
            let del = kind.name == "text:deletion";
            if kind.name == "text:format-change" {
                continue;
            }
            changes.insert(id.to_string(), Change { del, author: txt("dc:creator"), date: txt("dc:date"), node: if del { Some(kind.clone()) } else { None } });
        }
    }
    init.justify = text.and_then(first_para).map(|p| s.para_props(p.attr("text:style-name"), false).align.unwrap_or(Justify::Left)).unwrap_or(Justify::Left);

    let mut hf: Vec<El> = vec![];
    if let Some(m) = master {
        let shown = |n: &&Node| n.attr("style:display") != Some("false");
        for (tag, base) in [("header", 0u8), ("footer", 2u8)] {
            let left = m.child(&format!("style:{tag}-left")).filter(shown);
            let main = m.child(&format!("style:{tag}")).filter(shown);
            for (node, which, occ) in [
                (main, base, if left.is_some() { Occurrence::Odd } else { Occurrence::Every }),
                (left, base + 1, Occurrence::Even),
            ] {
                let Some(node) = node else { continue };
                let mut rd = Rd::new(&s, &changes, &init, true);
                rd.blocks(node);
                let mut els = rd.finish();
                while matches!(els.last(), Some(El::Code(Code::HRt))) {
                    els.pop();
                }
                if !els.iter().all(|e| is_fmt_code(e) || *e == El::Code(Code::HRt)) {
                    hf.push(El::Code(Code::HeadFoot { which, occ, els }));
                }
            }
        }
    }
    let mut rd = Rd::new(&s, &changes, &init, false);
    if let Some(t) = text {
        rd.blocks(t);
    }
    let els = rd.finish();
    // what holds for the whole document stands at its top: footnote and
    // endnote numbering that differs from ours, the page border
    for (end, cfg) in s.notes.iter().enumerate() {
        let Some((method, per_page, start)) = *cfg else { continue };
        let o = NoteOpts { method, per_page, ..NoteOpts::new(end == 1) };
        if o != NoteOpts::new(end == 1) {
            d.els.push(El::Code(Code::Fmt(Fmt::NoteOpt(Box::new(o)))));
        }
        if start > 1 {
            d.els.push(El::Code(Code::Fmt(Fmt::NoteNum { end: end == 1, n: start })));
        }
    }
    if page_border.is_some() {
        d.els.push(El::Code(Code::Fmt(Fmt::PageBorder(page_border))));
    }
    d.els.extend(hf);
    d.els.extend(els);
    d.init = init;

    if let Some(m) = meta {
        let get = |tag: &str| {
            let mut s = String::new();
            if let Some(n) = m.child(tag) {
                plain(n, &mut s);
            }
            s.trim().to_string()
        };
        d.summary.descriptive_name = get("dc:title");
        d.summary.subject = get("dc:subject");
        d.summary.comments = get("dc:description");
        let initial = get("meta:initial-creator");
        let creator = get("dc:creator");
        if initial.is_empty() {
            d.summary.author = creator;
        } else {
            if creator != initial {
                d.summary.typist = creator;
            }
            d.summary.author = initial;
        }
    }
    d
}

fn bad(msg: &str) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, msg.to_string())
}

/// Read an OpenDocument Text package (.odt / .ott).
pub fn read_odt(bytes: &[u8]) -> std::io::Result<Document> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(std::io::Error::other)?;
    let mut part = |name: &str| -> Option<String> {
        let f = z.by_name(name).ok()?;
        let mut v = Vec::new();
        f.take(256 << 20).read_to_end(&mut v).ok()?;
        Some(String::from_utf8_lossy(&v).into_owned())
    };
    let content = part("content.xml").ok_or_else(|| bad("not an OpenDocument text file (no content.xml)"))?;
    let styles = part("styles.xml");
    let meta = part("meta.xml");
    let c = parse_dom(&content);
    let s = styles.as_deref().map(parse_dom);
    let m = meta.as_deref().map(parse_dom);
    let croot = doc_elem(&c).ok_or_else(|| bad("content.xml is empty"))?;
    let sroot = s.as_ref().and_then(doc_elem);
    let mroot = m.as_ref().and_then(doc_elem);
    let mut d = convert(croot, sroot, mroot);
    d.hide_foreign_hidden();
    Ok(d)
}

/// Read a flat OpenDocument Text file (.fodt).
pub fn read_fodt(bytes: &[u8]) -> std::io::Result<Document> {
    let s = String::from_utf8_lossy(bytes);
    let dom = parse_dom(s.trim_start_matches('\u{feff}'));
    let root = doc_elem(&dom).filter(|r| r.name == "office:document").ok_or_else(|| bad("not a flat OpenDocument text file"))?;
    let mut d = convert(root, Some(root), Some(root));
    d.hide_foreign_hidden();
    Ok(d)
}

// ================================================================= tests

#[cfg(test)]
mod tests {
    use super::*;

    fn chars(s: &str) -> Vec<El> {
        s.chars().map(El::Ch).collect()
    }
    fn code(c: Code) -> El {
        El::Code(c)
    }
    fn text(d: &Document) -> String {
        d.plain_text(0, d.len())
    }
    fn rt(d: &Document) -> Document {
        read_odt(&write_odt(d).unwrap()).unwrap()
    }
    /// Text written while `a` is on.
    fn attr_text(els: &[El], a: Attr) -> String {
        let mut on = false;
        let mut s = String::new();
        for e in els {
            match e {
                El::Code(Code::AttrOn(x)) if *x == a => on = true,
                El::Code(Code::AttrOff(x)) if *x == a => on = false,
                El::Ch(c) if on => s.push(*c),
                _ => {}
            }
        }
        s
    }
    fn part(bytes: &[u8], name: &str) -> String {
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        let mut s = String::new();
        z.by_name(name).unwrap().read_to_string(&mut s).unwrap();
        s
    }
    fn balanced(els: &[El]) {
        let mut d = Document { els: els.to_vec(), ..Default::default() };
        let before = d.els.clone();
        d.normalize_attrs();
        assert_eq!(before, d.els, "attributes not normalized");
        let mut st = AttrSet::default();
        for e in els {
            if let Some((a, on)) = e.code().and_then(|c| c.attr()) {
                st.set(a, on);
            }
        }
        assert!(st.is_empty(), "unbalanced attributes {els:?}");
    }

    fn sample() -> Document {
        let mut d = Document::new();
        d.els.extend(chars("Größe äöü ß – "));
        d.els.push(code(Code::AttrOn(Attr::Bold)));
        d.els.extend(chars("fett"));
        d.els.push(code(Code::AttrOff(Attr::Bold)));
        d.els.push(code(Code::HRt));
        d.els.extend(chars("Привет "));
        d.els.push(code(Code::AttrOn(Attr::Italic)));
        d.els.extend(chars("мир"));
        d.els.push(code(Code::AttrOff(Attr::Italic)));
        d.els.push(code(Code::HRt));
        d.els.extend(chars("Ça été "));
        d.els.push(code(Code::AttrOn(Attr::Underline)));
        d.els.extend(chars("souligné"));
        d.els.push(code(Code::AttrOff(Attr::Underline)));
        d.els.push(code(Code::Tab));
        d.els.push(code(Code::AttrOn(Attr::DblUnderline)));
        d.els.extend(chars("double"));
        d.els.push(code(Code::AttrOff(Attr::DblUnderline)));
        d.els.push(code(Code::HardSpace));
        d.els.push(code(Code::AttrOn(Attr::Strikeout)));
        d.els.extend(chars("weg"));
        d.els.push(code(Code::AttrOff(Attr::Strikeout)));
        d.els.push(code(Code::AttrOn(Attr::SmallCaps)));
        d.els.extend(chars("Kap"));
        d.els.push(code(Code::AttrOff(Attr::SmallCaps)));
        d.els.extend(chars("x"));
        d.els.push(code(Code::AttrOn(Attr::Superscript)));
        d.els.extend(chars("2"));
        d.els.push(code(Code::AttrOff(Attr::Superscript)));
        d.els.extend(chars("H"));
        d.els.push(code(Code::AttrOn(Attr::Subscript)));
        d.els.extend(chars("2"));
        d.els.push(code(Code::AttrOff(Attr::Subscript)));
        d.els.extend(chars("O Bind"));
        d.els.push(code(Code::HardHyphen));
        d.els.extend(chars("strich Trenn"));
        d.els.push(code(Code::SoftHyphen));
        d.els.extend(chars("bar"));
        d
    }

    #[test]
    fn roundtrip_text_and_attributes() {
        let d = sample();
        let d2 = rt(&d);
        assert_eq!(text(&d2), text(&d));
        // exact stream (Just is folded into init)
        assert_eq!(d2.els, d.els);
        assert_eq!(attr_text(&d2.els, Attr::Bold), "fett");
        assert_eq!(attr_text(&d2.els, Attr::Italic), "мир");
        assert_eq!(attr_text(&d2.els, Attr::DblUnderline), "double");
        balanced(&d2.els);
    }

    #[test]
    fn spaces_are_preserved() {
        let mut d = Document::from_text("  zwei vorne,   drei innen, eins hinten \nx");
        d.els.insert(5, code(Code::AttrOn(Attr::Bold)));
        d.els.insert(9, code(Code::AttrOff(Attr::Bold)));
        let bytes = write_odt(&d).unwrap();
        let c = part(&bytes, "content.xml");
        assert!(c.contains("<text:s text:c=\"2\"/>"), "{c}");
        assert_eq!(text(&rt(&d)), text(&d));
    }

    #[test]
    fn fonts_and_sizes() {
        let mut d = Document::from_text("Basis ");
        d.init.font = FontSpec { name: "Courier New".into(), size_cpt: 1200 };
        d.els.push(code(Code::Font(FontSpec { name: "Arial".into(), size_cpt: 1450 })));
        d.els.extend(chars("Arial"));
        d.els.push(code(Code::Font(FontSpec { name: "Courier New".into(), size_cpt: 1200 })));
        d.els.push(code(Code::AttrOn(Attr::Large)));
        d.els.extend(chars("groß"));
        d.els.push(code(Code::AttrOff(Attr::Large)));
        d.els.push(code(Code::AttrOn(Attr::Fine)));
        d.els.extend(chars("fein"));
        d.els.push(code(Code::AttrOff(Attr::Fine)));
        let bytes = write_odt(&d).unwrap();
        let st = part(&bytes, "styles.xml");
        assert!(st.contains("style:font-name=\"Courier New\"") && st.contains("fo:font-size=\"12pt\""), "{st}");
        let d2 = read_odt(&bytes).unwrap();
        assert_eq!(d2.init.font, d.init.font);
        assert_eq!(d2.els, d.els);
    }

    #[test]
    fn alignment_margins_spacing() {
        let mut d = Document::new();
        d.init.justify = Justify::Left;
        d.els.extend(chars("links"));
        d.els.push(code(Code::HRt));
        d.els.push(code(Code::Just(Justify::Full)));
        d.els.extend(chars("Blocksatz"));
        d.els.push(code(Code::HRt));
        d.els.push(code(Code::Just(Justify::Right)));
        d.els.push(code(Code::LRMargin { left: 1800, right: 1500 }));
        d.els.push(code(Code::LineSpacing(150)));
        d.els.extend(chars("rechts"));
        d.els.push(code(Code::HRt));
        d.els.push(code(Code::Center));
        d.els.extend(chars("mitte"));
        let d2 = rt(&d);
        assert_eq!(d2.init.justify, Justify::Left);
        assert_eq!(text(&d2), text(&d));
        assert!(d2.els.contains(&code(Code::Just(Justify::Full))));
        assert!(d2.els.contains(&code(Code::Just(Justify::Right))));
        assert!(d2.els.contains(&code(Code::Just(Justify::Center))));
        assert!(d2.els.contains(&code(Code::LRMargin { left: 1800, right: 1500 })));
        assert!(d2.els.contains(&code(Code::LineSpacing(150))));
        // hanging indent [->Indent][<-Mar Rel] survives
        let mut h = Document::from_text("x\n");
        h.els.push(code(Code::Indent));
        h.els.push(code(Code::MarRel));
        h.els.extend(chars("hängend"));
        let h2 = rt(&h);
        assert!(h2.els.windows(2).any(|w| w == [code(Code::Indent), code(Code::MarRel)]), "{:?}", h2.els);
    }

    #[test]
    fn tabs_and_tab_stops() {
        let mut d = Document::new();
        let ts = TabSet {
            stops: vec![
                TabStop { pos: 1200, kind: TabKind::Left, dot_leader: false },
                TabStop { pos: 3000, kind: TabKind::Center, dot_leader: false },
                TabStop { pos: 4800, kind: TabKind::Right, dot_leader: true },
                TabStop { pos: 6000, kind: TabKind::Decimal, dot_leader: false },
            ],
            relative: true,
        };
        d.els.push(code(Code::TabSet(ts.clone())));
        d.els.extend(chars("a"));
        d.els.push(code(Code::Tab));
        d.els.extend(chars("b"));
        d.els.push(code(Code::Tab));
        d.els.extend(chars("c"));
        let bytes = write_odt(&d).unwrap();
        let c = part(&bytes, "content.xml");
        assert!(c.contains("style:type=\"char\"") && c.contains("style:leader-text=\".\"") && c.contains("<text:tab/>"), "{c}");
        let d2 = read_odt(&bytes).unwrap();
        assert_eq!(text(&d2), "a\tb\tc");
        assert!(d2.els.contains(&code(Code::TabSet(ts))), "{:?}", d2.els);
    }

    #[test]
    fn page_setup_and_summary() {
        let mut d = Document::from_text("Seite");
        d.init.page_width = 10200;
        d.init.page_height = 13200;
        d.init.left = 1800;
        d.init.right = 900;
        d.init.top = 1500;
        d.init.bottom = 600;
        d.summary.descriptive_name = "Übersetzung".into();
        d.summary.subject = "Vertrag".into();
        d.summary.author = "Maria".into();
        let d2 = rt(&d);
        let (a, b) = (&d.init, &d2.init);
        assert_eq!((b.page_width, b.page_height, b.left, b.right, b.top, b.bottom), (a.page_width, a.page_height, a.left, a.right, a.top, a.bottom));
        assert_eq!(d2.summary.descriptive_name, "Übersetzung");
        assert_eq!(d2.summary.subject, "Vertrag");
        assert_eq!(d2.summary.author, "Maria");
        assert_eq!(d2.els, d.els);
    }

    fn table_doc() -> Document {
        let mut d = Document::from_text("Vor\n");
        let mut k = 0;
        for e in crate::tables::new_table(2, 2, 7200) {
            let is_cell = e == code(Code::Cell);
            d.els.push(e);
            if is_cell {
                k += 1;
                d.els.extend(chars(&format!("Zelle{k}")));
            }
        }
        d.els.extend(chars("Nach"));
        d
    }

    #[test]
    fn table_roundtrip() {
        let d = table_doc();
        let bytes = write_odt(&d).unwrap();
        assert!(part(&bytes, "content.xml").contains("<table:table-column"));
        let d2 = read_odt(&bytes).unwrap();
        assert_eq!(d2.els, d.els);
        let tp = d2.els.iter().position(|e| matches!(e, El::Code(Code::TblDef { .. }))).unwrap();
        let t = crate::tables::parse(&d2.els, tp).unwrap();
        assert_eq!(t.cols, vec![3600, 3600]);
        assert_eq!(t.rows.len(), 2);
    }

    #[test]
    fn joined_cells_roundtrip() {
        let d = crate::rtf::tests::joined_doc();
        let bytes = write_odt(&d).unwrap();
        let xml = part(&bytes, "content.xml");
        assert_eq!(xml.matches("table:number-columns-spanned=\"2\"").count(), 2, "{xml}");
        assert_eq!(xml.matches("table:number-rows-spanned=\"2\"").count(), 2, "{xml}");
        assert_eq!(xml.matches("<table:covered-table-cell/>").count(), 5, "{xml}");
        let d2 = read_odt(&bytes).unwrap();
        crate::rtf::tests::same_joins(&d, &d2);
        assert_eq!(d2.els, d.els);
    }

    #[test]
    fn table_lines_and_options_roundtrip() {
        use crate::fmt_build::testkit::*;
        for pos in POSITIONS {
            let d = lines_doc(some_opt(pos));
            let bytes = write_odt(&d).unwrap();
            let xml = part(&bytes, "content.xml");
            assert!(xml.contains("<table:table-header-rows><table:table-row>") && xml.matches("</table:table-row>").count() == 4, "{xml}");
            assert_eq!(xml.matches("fo:background-color=\"#BFBFBF\"").count(), 2, "{xml}");
            assert!(xml.contains("fo:border-top=\"1.5pt solid #000000\"") && xml.contains("fo:border-right=\"3pt solid #000000\"") && xml.contains("fo:border-left=\"none\""), "{xml}");
            assert!(xml.contains("fo:padding-left=\"0.0500in\" fo:padding-right=\"0.1500in\" fo:padding-top=\"0.0250in\""), "{xml}");
            let d2 = read_odt(&bytes).unwrap();
            assert_same_look(&d, &d2);
            let (a, b) = (def_of(&d), def_of(&d2));
            assert_eq!(d2.els[b], d.els[a]);
        }
        let d = lines_doc(TblOpt::default());
        let d2 = read_odt(&write_odt(&d).unwrap()).unwrap();
        assert_same_look(&d, &d2);
        assert!(!d2.els.iter().any(|e| matches!(e, El::Code(Code::TblOpt(_)))));
        // a plain table is written as before and comes back without codes
        let d = table_doc();
        let xml = part(&write_odt(&d).unwrap(), "content.xml");
        assert!(xml.contains("<style:table-cell-properties fo:padding=\"0.04in\" fo:border=\"0.5pt solid #000000\"/>") && !xml.contains("fo:border-left") && !xml.contains("header-rows"), "{xml}");
    }

    #[test]
    fn notes_roundtrip() {
        let mut d = Document::from_text("Text");
        d.els.push(code(Code::Note { kind: NoteKind::Foot, els: chars("Fußnote") }));
        d.els.extend(chars(" mehr"));
        d.els.push(code(Code::Note { kind: NoteKind::End, els: chars("Endnote") }));
        let bytes = write_odt(&d).unwrap();
        let c = part(&bytes, "content.xml");
        assert!(c.contains("text:note-class=\"footnote\"") && c.contains("text:note-class=\"endnote\"") && c.contains("<text:note-citation>1</text:note-citation>"));
        assert_eq!(read_odt(&bytes).unwrap().els, d.els);
    }

    #[test]
    fn header_footer_roundtrip() {
        let mut d = Document::from_text("Inhalt");
        d.els.insert(0, code(Code::HeadFoot { which: 2, occ: Occurrence::Every, els: chars("Fuß") }));
        let mut hd = vec![code(Code::AttrOn(Attr::Bold))];
        hd.extend(chars("Kopf"));
        hd.push(code(Code::AttrOff(Attr::Bold)));
        d.els.insert(0, code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: hd }));
        let bytes = write_odt(&d).unwrap();
        let st = part(&bytes, "styles.xml");
        assert!(st.contains("<style:header>") && st.contains("<style:footer>") && st.contains("style:name=\"MT1\""), "{st}");
        let d2 = read_odt(&bytes).unwrap();
        assert_eq!(d2.els, d.els);
        // even pages header → header-left
        let mut e = Document::from_text("x");
        e.els.insert(0, code(Code::HeadFoot { which: 1, occ: Occurrence::Even, els: chars("Gerade") }));
        let b = write_odt(&e).unwrap();
        assert!(part(&b, "styles.xml").contains("<style:header-left>"));
        let e2 = read_odt(&b).unwrap();
        assert_eq!(e2.els.len(), 2, "{:?}", e2.els);
        assert!(matches!(&e2.els[0], El::Code(Code::HeadFoot { which: 1, occ: Occurrence::Even, els }) if *els == chars("Gerade")));
    }

    fn rev(del: bool) -> El {
        code(Code::RevOn { del, author: "Maria".into(), date: "2026-11-11T10:00:00Z".into() })
    }

    #[test]
    fn tracked_changes_roundtrip() {
        let mut d = Document::from_text("ab");
        d.track = true;
        d.els.insert(1, rev(false));
        d.els.insert(2, El::Ch('X'));
        d.els.insert(3, code(Code::RevOff { del: false }));
        d.els.push(rev(true));
        d.els.push(code(Code::AttrOn(Attr::Bold)));
        d.els.extend(chars("Zz"));
        d.els.push(code(Code::AttrOff(Attr::Bold)));
        d.els.push(code(Code::RevOff { del: true }));
        d.els.extend(chars("c"));
        let bytes = write_odt(&d).unwrap();
        let c = part(&bytes, "content.xml");
        assert!(c.contains("<text:tracked-changes text:track-changes=\"true\">") && c.contains("<text:deletion>") && c.contains("<text:change text:change-id="), "{c}");
        let d2 = read_odt(&bytes).unwrap();
        assert!(d2.track);
        assert_eq!(d2.els, d.els);
        // an insertion spanning paragraphs stays one insertion
        let mut m = Document::from_text("a");
        m.els.push(rev(false));
        m.els.extend(chars("eins"));
        m.els.push(code(Code::HRt));
        m.els.extend(chars("zwei"));
        m.els.push(code(Code::RevOff { del: false }));
        m.els.extend(chars("b"));
        assert_eq!(rt(&m).els, m.els);
    }

    #[test]
    fn comment_roundtrip() {
        let mut d = Document::from_text("vor nach");
        d.els.insert(4, code(Code::Comment("Bitte prüfen\nzweite Zeile".into())));
        let bytes = write_odt(&d).unwrap();
        assert!(part(&bytes, "content.xml").contains("<office:annotation>"));
        assert_eq!(read_odt(&bytes).unwrap().els, d.els);
    }

    #[test]
    fn page_break_roundtrip() {
        let d = Document::from_text("eins\u{c}zwei\ndrei\u{c}");
        let bytes = write_odt(&d).unwrap();
        assert!(part(&bytes, "content.xml").contains("fo:break-before=\"page\""));
        assert_eq!(read_odt(&bytes).unwrap().els, d.els);
    }

    #[test]
    fn package_layout_and_detection() {
        let bytes = write_odt(&sample()).unwrap();
        assert_eq!(&bytes[30..38], b"mimetype");
        assert_eq!(&bytes[38..38 + MIME.len()], MIME.as_bytes());
        assert!(is_odt(&bytes) && !is_ott(&bytes) && !is_fodt(&bytes));
        let ott = write_ott(&sample()).unwrap();
        assert!(is_odt(&ott) && is_ott(&ott));
        assert_eq!(read_odt(&ott).unwrap().els, sample().els);
        assert!(!is_odt(&crate::docx::write_docx(&sample()).unwrap()));
        assert!(!is_odt(b"PK\x03\x04garbage"));
        assert!(!is_odt(b""));
    }

    #[test]
    fn xml_is_well_formed() {
        let mut d = table_doc();
        d.els.push(code(Code::Note { kind: NoteKind::Foot, els: chars("n <&> \"q\"") }));
        d.els.insert(0, code(Code::HeadFoot { which: 0, occ: Occurrence::Odd, els: chars("K&K") }));
        d.els.push(code(Code::Comment("a<b".into())));
        d.els.push(rev(true));
        d.els.extend(chars("weg"));
        d.els.push(code(Code::RevOff { del: true }));
        d.summary.author = "A & B".into();
        let bytes = write_odt(&d).unwrap();
        for name in ["content.xml", "styles.xml", "meta.xml", "META-INF/manifest.xml"] {
            let x = part(&bytes, name);
            let mut r = Reader::from_str(&x);
            let mut depth = 0i32;
            let mut root = None;
            loop {
                match r.read_event() {
                    Ok(Event::Start(e)) => {
                        if root.is_none() {
                            root = Some(String::from_utf8_lossy(&e.to_vec()).into_owned());
                        }
                        depth += 1;
                    }
                    Ok(Event::End(_)) => depth -= 1,
                    Ok(Event::Eof) => break,
                    Ok(_) => {}
                    Err(e) => panic!("{name}: {e}\n{x}"),
                }
            }
            assert_eq!(depth, 0, "{name}");
            let root = root.unwrap();
            if name != "META-INF/manifest.xml" {
                assert!(root.contains("office:version=\"1.3\""), "{root}");
                // every prefix used must be declared on the root
                for (p, u) in NS {
                    if x.contains(&format!("<{p}:")) || x.contains(&format!(" {p}:")) {
                        assert!(root.contains(&format!("xmlns:{p}=\"{u}\"")), "{name}: {p}");
                    }
                }
            }
        }
    }

    #[test]
    fn flat_fodt_roundtrip() {
        let mut d = sample();
        d.els.extend([code(Code::HRt)]);
        d.els.extend(table_doc().els);
        d.els.insert(0, code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: chars("Kopf") }));
        d.els.push(code(Code::Note { kind: NoteKind::Foot, els: chars("Fuß") }));
        let x = write_fodt(&d);
        assert!(is_fodt(x.as_bytes()) && !is_odt(x.as_bytes()));
        assert!(!is_fodt(b"<?xml version=\"1.0\"?><office:document-content/>"));
        let d2 = read_fodt(x.as_bytes()).unwrap();
        assert_eq!(d2.els, d.els);
        assert!(read_fodt(b"<html/>").is_err());
    }

    const LO_STYLES: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document-styles xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" office:version="1.2">
 <office:font-face-decls><style:font-face style:name="Liberation Serif" svg:font-family="'Liberation Serif'" style:font-family-generic="roman"/><style:font-face style:name="Arial1" svg:font-family="Arial"/></office:font-face-decls>
 <office:styles>
  <style:default-style style:family="paragraph"><style:paragraph-properties style:tab-stop-distance="1.251cm"/><style:text-properties style:font-name="Liberation Serif" fo:font-size="12pt"/></style:default-style>
  <style:style style:name="Standard" style:family="paragraph" style:class="text"/>
  <style:style style:name="Text_20_body" style:display-name="Text body" style:family="paragraph" style:parent-style-name="Standard"><style:paragraph-properties fo:margin-top="0cm" fo:margin-bottom="0.247cm" fo:line-height="115%"/></style:style>
  <style:style style:name="Wichtig" style:family="paragraph" style:parent-style-name="Text_20_body"><style:text-properties fo:font-weight="bold"/></style:style>
  <style:style style:name="Emphasis" style:family="text"><style:text-properties fo:font-style="italic"/></style:style>
 </office:styles>
 <office:automatic-styles><style:page-layout style:name="pm1"><style:page-layout-properties fo:page-width="21.001cm" fo:page-height="29.7cm" fo:margin-top="2cm" fo:margin-bottom="20mm" fo:margin-left="2.5cm" fo:margin-right="1in"/></style:page-layout>
  <style:style style:name="MP1" style:family="paragraph" style:parent-style-name="Standard"><style:paragraph-properties fo:text-align="center"/></style:style></office:automatic-styles>
 <office:master-styles><style:master-page style:name="Standard" style:page-layout-name="pm1"><style:header><text:p text:style-name="MP1">Kopfzeile <text:span text:style-name="Emphasis">kursiv</text:span></text:p></style:header><style:footer style:display="false"><text:p>versteckt</text:p></style:footer></style:master-page></office:master-styles>
</office:document-styles>"#;

    const LO_CONTENT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document-content xmlns:o="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:t="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" o:version="1.2">
 <o:automatic-styles>
  <style:style style:name="P1" style:family="paragraph" style:parent-style-name="Wichtig"><style:paragraph-properties fo:text-align="justify"/></style:style>
  <style:style style:name="P2" style:family="paragraph" style:parent-style-name="Text_20_body"><style:paragraph-properties fo:break-before="page"/><style:text-properties style:font-name="Arial1" fo:font-size="14pt"/></style:style>
  <style:style style:name="T1" style:family="text"><style:text-properties fo:font-weight="normal" style:text-underline-style="solid"/></style:style>
  <style:style style:name="co1" style:family="table-column"><style:table-column-properties style:column-width="2in"/></style:style>
  <text:list-style xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" style:name="L1"><text:list-level-style-number text:level="1" style:num-suffix="." style:num-format="1"/></text:list-style>
 </o:automatic-styles>
 <o:body><o:text>
  <t:sequence-decls><t:sequence-decl t:name="Table"/></t:sequence-decls>
  <t:p t:style-name="P1">Fett  <t:span t:style-name="T1">nicht   fett</t:span><t:s t:c="2"/>ende<t:soft-page-break/></t:p>
  <t:h t:outline-level="1">Überschrift<t:line-break/>zweite<draw:frame><draw:image/></draw:frame></t:h>
  <t:list t:style-name="L1"><t:list-item><t:p>eins</t:p></t:list-item><t:list-item><t:p>zwei</t:p></t:list-item></t:list>
  <t:p t:style-name="P2">Arial</t:p>
  <table:table><table:table-column table:style-name="co1" table:number-columns-repeated="2"/>
   <table:table-row><table:table-cell table:number-columns-spanned="2"><t:p>breit</t:p></table:table-cell><table:covered-table-cell/></table:table-row>
   <table:table-row><table:table-cell><t:p>a</t:p></table:table-cell><table:table-cell><t:p>b</t:p></table:table-cell></table:table-row>
  </table:table>
 </o:text></o:body>
</office:document-content>"#;

    fn zip_of(files: &[(&str, &str)]) -> Vec<u8> {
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

    #[test]
    fn reads_libreoffice_style_document() {
        let bytes = zip_of(&[("mimetype", MIME), ("content.xml", LO_CONTENT), ("styles.xml", LO_STYLES)]);
        assert!(is_odt(&bytes));
        let d = read_odt(&bytes).unwrap();
        let i = &d.init;
        assert_eq!((i.page_width, i.page_height), (9922, 14031));
        assert_eq!((i.left, i.right, i.top, i.bottom), (1181, 1200, 945, 945));
        assert_eq!(i.font, FontSpec { name: "Liberation Serif".into(), size_cpt: 1200 });
        assert_eq!(i.justify, Justify::Full);
        // header with centered text and italic span; hidden footer ignored
        match &d.els[0] {
            El::Code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els }) => {
                assert!(els.contains(&code(Code::Just(Justify::Center))));
                assert_eq!(attr_text(els, Attr::Italic), "kursiv");
            }
            e => panic!("{e:?}"),
        }
        assert!(!d.els.iter().any(|e| matches!(e, El::Code(Code::HeadFoot { which: 2, .. }))));
        let t = text(&d);
        // (the list: paragraph numbers, [Par Num:Auto] behind its definition, an indent behind each)
        assert!(t.starts_with("Fett nicht fett  ende\nÜberschrift\nzweite\n\teins\n\tzwei\u{c}Arial\n"), "{t:?}");
        let list: Vec<&El> = d.els.iter().filter(|e| matches!(e, El::Code(Code::ParNumDef(_) | Code::ParNum(_)))).collect();
        assert!(matches!(list[..], [El::Code(Code::ParNumDef(def)), El::Code(Code::ParNum(None)), El::Code(Code::ParNum(None))] if def.levels[0].text == "%1." && def.levels[0].fmt == NumFmt::Decimal), "{list:?}");
        // inherited bold (Wichtig → P1), switched off by span T1 which underlines
        assert_eq!(attr_text(&d.els, Attr::Bold), "Fett   ende");
        assert_eq!(attr_text(&d.els, Attr::Underline), "nicht fett");
        assert!(d.els.contains(&code(Code::LineSpacing(115))));
        assert!(d.els.contains(&code(Code::Font(FontSpec { name: "Arial".into(), size_cpt: 1400 }))));
        let tp = d.els.iter().position(|e| matches!(e, El::Code(Code::TblDef { .. }))).unwrap();
        let tb = crate::tables::parse(&d.els, tp).unwrap();
        assert_eq!(tb.cols, vec![2400, 2400]);
        assert_eq!(tb.rows.iter().map(|r| r.len()).collect::<Vec<_>>(), vec![2, 2]);
        assert_eq!(tb.slots(&d.els)[0], vec![crate::tables::Slot::Anchor { cols: 2, rows: 1 }, crate::tables::Slot::Covered { r: 0, c: 0 }]);
        assert_eq!(crate::rtf::tests::table_text(&d.els), "breit|/a|b");
        balanced(&d.els);
    }

    #[test]
    fn never_panics_on_garbage() {
        let mut seed = 12345u64;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let good = write_odt(&sample()).unwrap();
        for n in 0..200 {
            let mut b = good.clone();
            for _ in 0..(1 + n % 8) {
                let k = (rnd() as usize) % b.len();
                b[k] = rnd() as u8;
            }
            if n % 3 == 0 {
                b.truncate((rnd() as usize) % b.len());
            }
            let _ = is_odt(&b);
            let _ = read_odt(&b);
            let _ = is_fodt(&b);
            let _ = read_fodt(&b);
        }
        let x = write_fodt(&sample());
        for n in 0..200 {
            let mut b = x.clone().into_bytes();
            for _ in 0..(1 + n % 8) {
                let k = (rnd() as usize) % b.len();
                b[k] = b"<>/&\"' :x"[(rnd() % 9) as usize];
            }
            let _ = read_fodt(&b);
        }
        // pathological XML: deep nesting, bad entities, self-referencing deletion
        let deep = format!("{}{}", "<text:span>".repeat(5000), "x");
        let c = LO_CONTENT.replace("Fett  ", &deep);
        let _ = read_odt(&zip_of(&[("content.xml", &c)]));
        let _ = read_odt(&zip_of(&[("content.xml", "<office:document-content>&bogus;<<</")]));
        let selfref = r#"<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"><office:body><office:text><text:tracked-changes><text:changed-region text:id="c"><text:deletion><text:p>a<text:change text:change-id="c"/></text:p></text:deletion></text:changed-region></text:tracked-changes><text:p>x<text:change text:change-id="c"/><text:change-end text:change-id="zz"/></text:p></office:text></office:body></office:document-content>"#;
        let d = read_odt(&zip_of(&[("content.xml", selfref)])).unwrap();
        assert_eq!(text(&d), "xa");
        assert!(read_odt(b"not a zip").is_err());
        assert!(read_odt(&zip_of(&[("x", "y")])).is_err());
    }

    /// Writes bsw51_odt_check/sample.{odt,ott,fodt} in the temp folder
    /// (never in the project: a test there would see it) for checking with
    /// LibreOffice; when LibreOffice re-saved versions exist (`soffice
    /// --headless --convert-to odt --outdir lo sample.odt`, and `--outdir lof
    /// sample.fodt`) they must read back to the same code stream.
    #[test]
    fn libreoffice_check_files() {
        let mut d = Document::from_text("Größe äöü Привет été\tTab  zwei\n");
        d.els.insert(0, code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: chars("Kopf") }));
        d.els.insert(1, code(Code::HeadFoot { which: 2, occ: Occurrence::Every, els: chars("Fuß") }));
        d.els.push(code(Code::AttrOn(Attr::Bold)));
        d.els.extend(chars("FETT"));
        d.els.push(code(Code::AttrOff(Attr::Bold)));
        d.els.push(code(Code::Note { kind: NoteKind::Foot, els: chars("Fußnote") }));
        d.els.push(code(Code::Note { kind: NoteKind::End, els: chars("Endnote") }));
        d.els.push(code(Code::Comment("Kommentar".into())));
        d.els.push(rev(false));
        d.els.extend(chars("EINGEFUEGT"));
        d.els.push(code(Code::RevOff { del: false }));
        d.els.push(rev(true));
        d.els.extend(chars("GELOESCHT"));
        d.els.push(code(Code::RevOff { del: true }));
        d.els.push(code(Code::HRt));
        d.els.push(code(Code::TabSet(TabSet { stops: vec![TabStop { pos: 3000, kind: TabKind::Decimal, dot_leader: true }], relative: true })));
        d.els.extend(chars("x"));
        d.els.push(code(Code::Tab));
        d.els.extend(chars("1.5"));
        d.els.push(code(Code::HPg));
        d.els.push(code(Code::AttrOn(Attr::Large)));
        d.els.extend(chars("Seite zwei"));
        d.els.push(code(Code::AttrOff(Attr::Large)));
        d.els.push(code(Code::HRt));
        d.els.extend(table_doc().els);
        let dir = std::env::temp_dir().join("bsw51_odt_check");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("sample.odt"), write_odt(&d).unwrap()).unwrap();
        std::fs::write(dir.join("sample.ott"), write_ott(&d).unwrap()).unwrap();
        std::fs::write(dir.join("sample.fodt"), write_fodt(&d)).unwrap();
        for f in [dir.join("lo/sample.odt"), dir.join("lof/sample.odt")] {
            if let Ok(b) = std::fs::read(&f) {
                let l = read_odt(&b).unwrap();
                assert_eq!(text(&l), text(&d));
                balanced(&l.els);
                let strip = |v: &[El]| -> Vec<El> {
                    v.iter()
                        .map(|e| match e {
                            El::Code(Code::RevOn { del, author, .. }) => El::Code(Code::RevOn { del: *del, author: author.clone(), date: String::new() }),
                            e => e.clone(),
                        })
                        .collect()
                };
                assert_eq!(strip(&l.els), strip(&d.els), "{}", f.display());
            }
        }
    }

    // ---- print colour, note numbering, borders, drop caps

    fn fmt(f: Fmt) -> El {
        El::Code(Code::Fmt(f))
    }

    /// The `Fmt` codes of `els`, as Reveal Codes shows them.
    fn fmts(els: &[El]) -> String {
        els.iter().filter_map(|e| if let El::Code(Code::Fmt(f)) = e { Some(f.reveal()) } else { None }).collect()
    }

    /// A flat ODF file as another program writes it.
    fn foreign(styles: &str, auto: &str, body: &str) -> Document {
        let x = format!("<?xml version=\"1.0\"?><office:document{} office:mimetype=\"{MIME}\"><office:styles>{styles}</office:styles><office:automatic-styles>{auto}</office:automatic-styles><office:master-styles><style:master-page style:name=\"Standard\" style:page-layout-name=\"pm1\"/></office:master-styles><office:body><office:text>{body}</office:text></office:body></office:document>", ns_decls());
        read_fodt(x.as_bytes()).unwrap()
    }

    #[test]
    fn print_colour_roundtrip() {
        let mut d = Document::new();
        d.els = chars("a");
        d.els.push(fmt(Fmt::Color(67, 0, 0)));
        d.els.extend(chars("red"));
        d.els.push(code(Code::Note { kind: NoteKind::Foot, els: chars("note") }));
        d.els.push(code(Code::HRt));
        d.els.push(code(Code::AttrOn(Attr::Bold)));
        d.els.extend(chars("still"));
        d.els.push(fmt(Fmt::Color(10, 20, 30)));
        d.els.push(code(Code::AttrOff(Attr::Bold)));
        d.els.extend(chars("mix"));
        d.els.push(fmt(Fmt::Color(0, 0, 0)));
        d.els.extend(chars("black"));
        let x = write_fodt(&d);
        assert_eq!(x.matches("<style:text-properties fo:color=\"#ab0000\"/>").count(), 1, "{x}");
        assert!(x.contains(" fo:font-weight=\"bold\" style:font-weight-complex=\"bold\" fo:color=\"#ab0000\"") && x.contains(" fo:color=\"#1a334d\""), "{x}");
        // the note starts black, the text behind it is red again
        assert!(x.contains("<text:note-body><text:p text:style-name=\"P1\">note</text:p></text:note-body></text:note></text:p>"), "{x}");
        for r in [rt(&d), read_fodt(x.as_bytes()).unwrap()] {
            assert_eq!(r.els, d.els);
        }
        // a colour in the document's initial codes
        let mut i = Document::from_text("all blue");
        i.initial_codes.push(fmt(Fmt::Color(0, 0, 67)));
        assert_eq!(fmts(&rt(&i).els), "[Color:Blue]");
        // redlined text is written in its red and is no print colour
        let mut r = Document::new();
        r.els = vec![code(Code::AttrOn(Attr::Redline))];
        r.els.extend(chars("new"));
        r.els.push(code(Code::AttrOff(Attr::Redline)));
        assert!(write_fodt(&r).contains("fo:color=\"#c00000\""));
        assert_eq!(fmts(&rt(&r).els), "");
    }

    #[test]
    fn foreign_colours() {
        let auto = "<style:style style:name=\"P1\" style:family=\"paragraph\"><style:text-properties fo:color=\"#008000\"/></style:style>\
            <style:style style:name=\"T1\" style:family=\"text\"><style:text-properties fo:color=\"#ff0000\" loext:opacity=\"100%\"/></style:style>\
            <style:style style:name=\"T2\" style:family=\"text\"><style:text-properties style:use-window-font-color=\"true\"/></style:style>\
            <style:style style:name=\"T3\" style:family=\"text\"><style:text-properties fo:color=\"#c00000\"/></style:style>";
        let styles = "<style:default-style style:family=\"paragraph\"><style:text-properties fo:color=\"#000000\" style:use-window-font-color=\"true\"/></style:default-style>\
            <style:style style:name=\"Internet_20_link\" style:family=\"text\"><style:text-properties fo:color=\"#000080\"/></style:style>";
        let body = "<text:p>plain <text:span text:style-name=\"T1\">red</text:span> plain \
            <text:a xlink:href=\"http://example.org/\" text:style-name=\"Internet_20_link\"><text:span text:style-name=\"Internet_20_link\">link</text:span></text:a> \
            <text:span text:style-name=\"T3\">dark</text:span></text:p>\
            <text:p text:style-name=\"P1\">green <text:span text:style-name=\"T2\">auto</text:span></text:p>";
        let d = foreign(styles, auto, body);
        assert_eq!(text(&d), "plain red plain link dark\ngreen auto");
        let mut want = chars("plain ");
        want.push(fmt(Fmt::Color(100, 0, 0)));
        want.extend(chars("red"));
        want.push(fmt(Fmt::Color(0, 0, 0)));
        want.extend(chars(" plain link "));
        // (another program's dark red is a colour like any other)
        want.push(fmt(Fmt::Color(75, 0, 0)));
        want.extend(chars("dark"));
        want.push(code(Code::HRt));
        want.push(fmt(Fmt::Color(0, 50, 0)));
        want.extend(chars("green "));
        want.push(fmt(Fmt::Color(0, 0, 0)));
        want.extend(chars("auto"));
        assert_eq!(d.els, want);
    }

    #[test]
    fn note_numbering_roundtrip() {
        let mut d = Document::new();
        let fo = NoteOpts { method: 1, per_page: true, ..NoteOpts::new(false) };
        let eo = NoteOpts { method: 2, ..NoteOpts::new(true) };
        d.els = vec![fmt(Fmt::NoteOpt(Box::new(fo.clone()))), fmt(Fmt::NoteNum { end: false, n: 3 }), fmt(Fmt::NoteOpt(Box::new(eo.clone()))), fmt(Fmt::NoteNum { end: true, n: 2 })];
        d.els.extend(chars("a"));
        d.els.push(code(Code::Note { kind: NoteKind::Foot, els: chars("foot") }));
        d.els.push(code(Code::Note { kind: NoteKind::End, els: chars("end") }));
        d.els.push(code(Code::Note { kind: NoteKind::Foot, els: chars("more") }));
        let x = write_fodt(&d);
        assert!(x.contains("<text:notes-configuration text:note-class=\"footnote\" style:num-format=\"a\" text:start-value=\"2\" text:footnotes-position=\"page\" text:start-numbering-at=\"page\"/><text:notes-configuration text:note-class=\"endnote\" style:num-format=\"*, †, ‡, §, **, ††, ...\" text:start-value=\"1\"/></office:styles>"), "{x}");
        assert!(x.contains("<text:note-citation>c</text:note-citation>") && x.contains("<text:note-citation>**</text:note-citation>") && x.contains("<text:note-citation>d</text:note-citation>"), "{x}");
        for r in [rt(&d), read_fodt(x.as_bytes()).unwrap()] {
            assert_eq!(r.els, d.els);
        }
        // nothing special: numbers from 1, and no codes when read
        let mut p = Document::from_text("a");
        p.els.push(code(Code::Note { kind: NoteKind::End, els: chars("end") }));
        let x = write_fodt(&p);
        assert!(x.contains("text:note-class=\"footnote\" style:num-format=\"1\" text:start-value=\"0\" text:footnotes-position=\"page\" text:start-numbering-at=\"document\"/>") && x.contains("text:note-class=\"endnote\" style:num-format=\"1\" text:start-value=\"0\"/>"), "{x}");
        assert!(x.contains("<text:note-citation>1</text:note-citation>"));
        assert_eq!(fmts(&rt(&p).els), "");
    }

    #[test]
    fn foreign_note_numbering() {
        // what LibreOffice writes by default (roman endnotes stay numbers)
        let lo = "<text:notes-configuration text:note-class=\"footnote\" style:num-format=\"1\" text:start-value=\"0\" text:footnotes-position=\"page\" text:start-numbering-at=\"document\"/><text:notes-configuration text:note-class=\"endnote\" style:num-format=\"i\" text:start-value=\"0\"/>";
        assert_eq!(fmts(&foreign(lo, "", "<text:p>a</text:p>").els), "");
        let lo = "<text:notes-configuration text:note-class=\"footnote\" text:citation-style-name=\"Footnote_20_Symbol\" style:num-format=\"*, †, ‡, §, **, ††, ...\" text:start-value=\"2\" text:footnotes-position=\"page\" text:start-numbering-at=\"page\"/><text:notes-configuration text:note-class=\"endnote\" text:master-page-name=\"Endnote\" style:num-format=\"A\" style:num-letter-sync=\"true\" text:start-value=\"1\"/>";
        let d = foreign(lo, "", "<text:p>a</text:p>");
        let want = vec![
            fmt(Fmt::NoteOpt(Box::new(NoteOpts { method: 2, per_page: true, ..NoteOpts::new(false) }))),
            fmt(Fmt::NoteNum { end: false, n: 3 }),
            fmt(Fmt::NoteOpt(Box::new(NoteOpts { method: 1, ..NoteOpts::new(true) }))),
            fmt(Fmt::NoteNum { end: true, n: 2 }),
            El::Ch('a'),
        ];
        assert_eq!(d.els, want);
    }

    #[test]
    fn paragraph_and_page_border_roundtrip() {
        let bd = |line, fill| Some(Border { line, fill, deco: None });
        let mut d = Document::from_text("one\ntwo\nthree\nfour");
        d.els.insert(14, fmt(Fmt::ParaBorder(bd(LineStyle::None, 20))));
        d.els.insert(8, fmt(Fmt::ParaBorder(None)));
        d.els.insert(4, fmt(Fmt::ParaBorder(bd(LineStyle::Double, 10))));
        d.els.insert(0, fmt(Fmt::PageBorder(bd(LineStyle::Thick, 0))));
        let x = write_fodt(&d);
        // the border stands inside the margins: 1" less 12 pt and 1.5 pt
        assert!(x.contains(" fo:margin-top=\"0.8125in\" fo:margin-bottom=\"0.8125in\" fo:margin-left=\"0.8125in\" fo:margin-right=\"0.8125in\" fo:border=\"1.5pt solid #000000\" fo:padding=\"0.1667in\" style:writing-mode"), "{x}");
        for r in [rt(&d), read_fodt(x.as_bytes()).unwrap()] {
            assert_eq!(r.els, d.els);
            assert_eq!((r.init.top, r.init.bottom, r.init.left, r.init.right), (d.init.top, d.init.bottom, d.init.left, d.init.right));
        }
        // a double line with a fill; a fill alone leaves the margins
        let mut p = Document::from_text("x");
        p.els.insert(0, fmt(Fmt::PageBorder(bd(LineStyle::Double, 10))));
        let x = write_fodt(&p);
        assert!(x.contains(" fo:border=\"1.5pt double #000000\" style:border-line-width=\"0.5pt 0.5pt 0.5pt\" fo:padding=\"0.1667in\" fo:background-color=\"#e5e5e5\""), "{x}");
        assert_eq!((rt(&p).els, rt(&p).init.left), (p.els.clone(), p.init.left));
        let mut f = Document::from_text("x");
        f.els.insert(0, fmt(Fmt::PageBorder(bd(LineStyle::None, 30))));
        let x = write_fodt(&f);
        assert!(x.contains(" fo:margin-left=\"1.0000in\"") && !x.contains("fo:padding=\"0.1667in\""), "{x}");
        assert_eq!(rt(&f).els, f.els);
        // no border: nothing in the page layout, no code
        let n = Document::from_text("x");
        assert!(!write_fodt(&n).contains("fo:border"));
        assert_eq!(fmts(&rt(&n).els), "");
    }

    #[test]
    fn foreign_borders() {
        // as LibreOffice writes them: one fo:border, the page border
        // inside smaller margins, a bottom line alone (a border with that one side)
        let auto = "<style:page-layout style:name=\"pm1\"><style:page-layout-properties fo:page-width=\"8.5in\" fo:page-height=\"11in\" fo:margin-top=\"0.8126in\" fo:margin-bottom=\"0.8126in\" fo:margin-left=\"0.8126in\" fo:margin-right=\"0.8126in\" fo:border=\"1.5pt double #000000\" style:border-line-width=\"0.0071in 0.0071in 0.0071in\" fo:padding=\"0.1665in\" fo:background-color=\"transparent\"/></style:page-layout>\
            <style:style style:name=\"P2\" style:family=\"paragraph\" style:parent-style-name=\"Standard\"><style:paragraph-properties fo:padding=\"0.028in\" fo:border=\"0.51pt solid #000000\" fo:background-color=\"#cccccc\" style:shadow=\"none\"/></style:style>\
            <style:style style:name=\"P3\" style:family=\"paragraph\"><style:paragraph-properties fo:border-left=\"none\" fo:border-right=\"none\" fo:border-top=\"none\" fo:border-bottom=\"0.06pt solid #000000\"/></style:style>\
            <style:style style:name=\"P4\" style:family=\"paragraph\"><style:paragraph-properties fo:background-color=\"transparent\" fo:border=\"none\"/></style:style>";
        let body = "<text:p text:style-name=\"P2\">box</text:p><text:p text:style-name=\"P2\">box</text:p><text:p text:style-name=\"P3\">rule</text:p><text:p text:style-name=\"P4\">none</text:p>\
            <table:table><table:table-row><table:table-cell><text:p text:style-name=\"P2\">cell</text:p></table:table-cell></table:table-row></table:table>";
        let d = foreign("", auto, body);
        assert_eq!(fmts(&d.els), "[Page Border:Double][Para Border:Single;Fill 20%][Para Border:L None,R None,T None,B Single][Para Border:Off]");
        assert!(matches!(d.els[0], El::Code(Code::Fmt(Fmt::PageBorder(_)))) && matches!(d.els[1], El::Code(Code::Fmt(Fmt::ParaBorder(_)))));
        let off = d.els.iter().position(|e| *e == fmt(Fmt::ParaBorder(None))).unwrap();
        assert_eq!(d.plain_text(off, off + 5), "none");
        assert_eq!((d.init.top, d.init.left, d.init.right, d.init.bottom), (1200, 1200, 1200, 1200));
    }

    #[test]
    fn drop_cap_roundtrip() {
        let mut d = Document::from_text("Once upon a time\nnext");
        d.els.insert(0, fmt(Fmt::DropCap { lines: 4, margin: false }));
        let x = write_fodt(&d);
        assert_eq!(x.matches("<style:drop-cap style:lines=\"4\" style:length=\"1\" style:distance=\"0.03in\"/></style:paragraph-properties>").count(), 1, "{x}");
        for r in [rt(&d), read_fodt(x.as_bytes()).unwrap()] {
            assert_eq!(r.els, d.els);
        }
        // with tab stops in the same paragraph; a cap in the margin comes back in the text
        let mut m = Document::from_text("Once");
        m.els.insert(0, fmt(Fmt::DropCap { lines: 2, margin: true }));
        m.els.insert(0, code(Code::TabSet(TabSet { stops: vec![TabStop { pos: 3000, kind: TabKind::Left, dot_leader: false }], relative: true })));
        let x = write_fodt(&m);
        assert!(x.contains("<style:drop-cap style:lines=\"2\" style:length=\"1\" style:distance=\"0.03in\"/><style:tab-stops>"), "{x}");
        assert_eq!(fmts(&rt(&m).els), "[Drop Cap:2]");
        // as LibreOffice writes it; one line is no drop cap
        let auto = "<style:style style:name=\"P1\" style:family=\"paragraph\"><style:paragraph-properties><style:drop-cap style:lines=\"3\" style:length=\"word\"/></style:paragraph-properties></style:style>\
            <style:style style:name=\"P2\" style:family=\"paragraph\"><style:paragraph-properties><style:drop-cap style:lines=\"1\"/></style:paragraph-properties></style:style>";
        let f = foreign("", auto, "<text:p text:style-name=\"P1\">Big</text:p><text:p text:style-name=\"P2\">small</text:p>");
        assert_eq!(f.els[1], fmt(Fmt::DropCap { lines: 3, margin: false }));
        assert_eq!(fmts(&f.els), "[Drop Cap Def:First Word][Drop Cap:3]");
        // what LibreOffice makes of a Word drop cap: a frame with the
        // letter; other frames (and one in the middle of the text) are left out
        let auto = "<style:style style:name=\"P3\" style:family=\"paragraph\"><style:paragraph-properties fo:line-height=\"0.6665in\"/></style:style>";
        let frame = |t: &str| format!("<draw:frame draw:name=\"Frame1\" text:anchor-type=\"paragraph\"><draw:text-box><text:p text:style-name=\"P3\"><text:span>{t}</text:span></text:p></draw:text-box></draw:frame>");
        let f = foreign("", auto, &format!("<text:p>{}rop</text:p><text:p>{}box</text:p><text:p>a{}b</text:p>", frame("D"), frame("More text"), frame("X")));
        let mut want = vec![fmt(Fmt::DropCap { lines: 4, margin: false })];
        want.extend(chars("Drop"));
        want.push(code(Code::HRt));
        want.extend(chars("box"));
        want.push(code(Code::HRt));
        want.extend(chars("ab"));
        assert_eq!(f.els, want);
    }

    /// Sample files for a look in LibreOffice (test-out/v51o/), and what
    /// our readers make of LibreOffice's own conversions of them
    /// (test-out/v51o/lo/) when those are there.
    #[test]
    #[ignore]
    fn v51_check_files() {
        let bd = |line, fill| Some(Border { line, fill, deco: None });
        let mut d = Document::new();
        d.init.font = FontSpec { name: "Times New Roman".into(), size_cpt: 1200 };
        d.init.justify = Justify::Left;
        d.els = vec![
            fmt(Fmt::PageBorder(bd(LineStyle::Double, 0))),
            fmt(Fmt::NoteOpt(Box::new(NoteOpts { method: 1, ..NoteOpts::new(false) }))),
            fmt(Fmt::NoteNum { end: false, n: 3 }),
            fmt(Fmt::NoteOpt(Box::new(NoteOpts { method: 2, ..NoteOpts::new(true) }))),
        ];
        d.els.extend(chars("Plain "));
        d.els.push(fmt(Fmt::Color(67, 0, 0)));
        d.els.extend(chars("red text"));
        d.els.push(fmt(Fmt::Color(0, 0, 0)));
        d.els.extend(chars(" plain again"));
        d.els.push(code(Code::Note { kind: NoteKind::Foot, els: chars("Footnote c.") }));
        d.els.extend(chars(" and"));
        d.els.push(code(Code::Note { kind: NoteKind::End, els: chars("Endnote star.") }));
        d.els.extend(chars(" more"));
        d.els.push(code(Code::Note { kind: NoteKind::Foot, els: chars("Footnote d.") }));
        d.els.push(code(Code::HRt));
        d.els.push(fmt(Fmt::ParaBorder(bd(LineStyle::Single, 10))));
        d.els.extend(chars("Bordered paragraph with a fill"));
        d.els.push(code(Code::HRt));
        d.els.extend(chars("second paragraph in the same box"));
        d.els.push(code(Code::HRt));
        d.els.push(fmt(Fmt::ParaBorder(None)));
        d.els.push(fmt(Fmt::DropCap { lines: 3, margin: false }));
        d.els.extend(chars(&"Drop cap paragraph with enough text to wrap over several lines so that the cap can be seen. ".repeat(4)));
        d.els.push(code(Code::HRt));
        d.els.push(fmt(Fmt::Color(0, 0, 67)));
        d.els.push(code(Code::AttrOn(Attr::Bold)));
        d.els.extend(chars("Blue and bold"));
        d.els.push(code(Code::AttrOff(Attr::Bold)));
        d.els.extend(chars(" blue "));
        d.els.push(fmt(Fmt::Color(0, 0, 0)));
        d.els.extend(chars("black"));
        std::fs::create_dir_all("test-out/v51o").unwrap();
        std::fs::write("test-out/v51o/v51.odt", write_odt(&d).unwrap()).unwrap();
        std::fs::write("test-out/v51o/v51r.rtf", crate::export::to_rtf(&d)).unwrap();
        let show = |name: &str, l: &Document| {
            let t: String = l.els.iter().map(|e| match e {
                El::Ch(c) => c.to_string(),
                El::Code(Code::HRt) => "[HRt]\n".into(),
                El::Code(c) => crate::reveal::code_text(c),
            }).collect();
            println!("{name}: margins {} {} {} {}\n{t}\n", l.init.left, l.init.right, l.init.top, l.init.bottom);
        };
        show("own odt", &read_odt(&write_odt(&d).unwrap()).unwrap());
        show("own rtf", &crate::rtf::read(crate::export::to_rtf(&d).as_bytes()).unwrap());
        for f in ["v51.odt", "v51r.odt", "v51.rtf", "v51r.rtf"] {
            let Ok(b) = std::fs::read(format!("test-out/v51o/lo/{f}")) else { continue };
            let l = if f.ends_with(".odt") { read_odt(&b).unwrap() } else { crate::rtf::read(&b).unwrap() };
            show(&format!("LibreOffice {f}"), &l);
        }
    }
}
