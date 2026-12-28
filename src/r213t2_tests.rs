//! Round 2.0.13 (T2, issue 56): the text of table cells on screen and in
//! print as real 5.1 places it (measured with a PostScript printer), and
//! tables, margins, page numbering, Suppress and Center Page in DOCX, ODT
//! and RTF.  The exports are judged by the rules of their formats (the
//! XML is taken apart here), not by this program's readers.

use crate::doc::{Attr, Code, Document, El, Justify, Occurrence, TblOpt, TblPos};

fn c(code: Code) -> El {
    El::Code(code)
}

fn t(s: &str) -> Vec<El> {
    s.chars().map(El::Ch).collect()
}

fn printed(d: &Document) -> Vec<crate::page::Page> {
    let m = crate::layout::MonoMetrics;
    let l = crate::layout::layout(d, &m);
    match crate::page::print_document(d, &l) {
        Some(pd) => crate::page::build_pages(&pd, &crate::layout::layout(&pd, &m), &m),
        None => crate::page::build_pages(d, &l, &m),
    }
}

/// Where the run that starts with `s` is printed (x from the left edge).
fn x_of(pages: &[crate::page::Page], s: &str) -> i32 {
    let runs: Vec<(i32, String)> = pages.iter().flat_map(|p| p.runs.iter()).map(|r| (r.x, r.text.iter().collect::<String>())).collect();
    runs.iter().find(|r| r.1.trim_start().starts_with(s)).map(|r| r.0 + 120 * (r.1.len() - r.1.trim_start().len()) as i32).unwrap_or_else(|| panic!("{s:?} is not printed: {runs:?}"))
}

/// The table of the measurement: three columns of 2.167" on a page of
/// 8.5" with margins of 1", Courier 10 cpi; column A centred, B right,
/// C centred; the last cell holds two lines.
fn measured_table() -> Document {
    let mut d = Document::new();
    let mut e = vec![c(Code::TblDef { cols: vec![2600, 2600, 2600] })];
    let cells: [[(Justify, &str); 3]; 3] = [
        [(Justify::Center, "q"), (Justify::Right, "rst"), (Justify::Center, "uvwx")],
        [(Justify::Center, "abcde"), (Justify::Right, "fghijk"), (Justify::Center, "z")],
        [(Justify::Center, "m n"), (Justify::Right, "y  "), (Justify::Center, "1234567890123456789EFGH")],
    ];
    for row in cells {
        e.push(c(Code::Row));
        for (j, s) in row {
            e.extend([c(Code::Cell), c(Code::Just(j))]);
            e.extend(t(s));
        }
    }
    e.extend([c(Code::TblOff), c(Code::Just(Justify::Left))]);
    e.extend(t("after"));
    d.els = e;
    d
}

/// Real 5.1 centres the text of a cell between the left spacing and the
/// right one by its printed width, puts right-aligned text against the
/// right spacing, counts spaces at the end of the line, and in the last
/// column takes the width of the table's right line off (measured: the
/// x of each text on the PostScript page, 1200 to the inch).
#[test]
fn t2_cell_text_is_printed_where_51_prints_it() {
    let p = printed(&measured_table());
    let got: Vec<(&str, i32)> = ["q", "abcde", "m n", "rst", "fghijk", "y", "uvwx", "z", "1234567890123456789", "EFGH"].into_iter().map(|s| (s, x_of(&p, s))).collect();
    let real = [("q", 2464), ("abcde", 2224), ("m n", 2344), ("rst", 5940), ("fghijk", 5580), ("y", 5940), ("uvwx", 7444), ("z", 7624), ("1234567890123456789", 6544), ("EFGH", 7444)];
    assert_eq!(got, real);
}

/// On the screen of real 5.1: centred text stands in the middle of the
/// columns between the lines (the odd column on its left), right-aligned
/// text ends one column before the line.  (In the last column the real
/// screen has the table's right line one column further left than this
/// program, which leaves 20 columns there and not 21: its four letters
/// stand at 52, here at 53.  The line was left where it is.)
#[test]
fn t2_cell_text_is_shown_where_51_shows_it() {
    let d = measured_table();
    let l = crate::layout::layout(&d, &crate::layout::MonoMetrics);
    let col = |s: &str| -> i32 {
        let first = s.chars().next().unwrap();
        l.lines.iter().flat_map(|ln| ln.cells.iter()).find(|x| x.ch == first && matches!(d.els.get(x.el), Some(El::Ch(_)))).map(|x| x.col).unwrap_or_else(|| panic!("{s:?} is not shown"))
    };
    // (the left line of the table is column 0 on the real screen)
    let border = l.lines.iter().flat_map(|ln| ln.cells.iter()).filter(|x| x.ch == '║' || x.ch == '╔').map(|x| x.col).min().unwrap_or_else(|| col("q") - 11);
    let got: Vec<(&str, i32)> = ["q", "abcde", "m n", "rst", "fghijk", "y", "uvwx", "z", "1234567890123456789", "EFGH"].into_iter().map(|s| (s, col(s) - border)).collect();
    let real = [("q", 11), ("abcde", 9), ("m n", 10), ("rst", 39), ("fghijk", 36), ("y", 39), ("uvwx", 53), ("z", 54), ("1234567890123456789", 45), ("EFGH", 53)];
    assert_eq!(got, real);
}

/// Text that is not in a table is centred and flushed as before.
#[test]
fn t2_outside_tables_nothing_moves() {
    let mut d = Document::new();
    d.els = [c(Code::Just(Justify::Center))].into_iter().chain(t("abc")).chain([c(Code::HRt), c(Code::Just(Justify::Right))]).chain(t("abcd")).collect();
    let p = printed(&d);
    assert_eq!((x_of(&p, "abc"), x_of(&p, "abcd")), (4920, 8520));
}

/// `[HRt][SMALL][Tbl Def]` in a 5.1 file: the table starts on the line
/// after the text (real 5.1 prints no empty line between them).
#[test]
fn t2_no_empty_line_before_a_table_behind_an_attribute() {
    let mut d = Document::new();
    d.els = t("Title").into_iter().chain([c(Code::HRt), c(Code::AttrOn(Attr::Small)), c(Code::TblDef { cols: vec![3000, 3000] }), c(Code::Row), c(Code::Cell)]).chain(t("a")).chain([c(Code::Cell)]).chain(t("b")).chain([c(Code::TblOff), c(Code::AttrOff(Attr::Small))]).collect();
    let back = crate::wp5::read(&crate::wp5w::write(&d)).unwrap();
    let def = back.els.iter().position(|e| matches!(e, El::Code(Code::TblDef { .. }))).expect("the table");
    let hrts = back.els[..def].iter().filter(|e| matches!(e, El::Code(Code::HRt))).count();
    assert_eq!(hrts, 1, "{:?}", &back.els[..def]);
    assert!(back.els[..def].iter().any(|e| matches!(e, El::Code(Code::AttrOn(Attr::Small)))), "{:?}", &back.els[..def]);
}

// ---------------------------------------------------------------- XML

#[derive(Debug, Default)]
struct Node {
    name: String,
    attrs: String,
    kids: Vec<Node>,
    text: String,
}

impl Node {
    fn attr(&self, name: &str) -> Option<&str> {
        let a = self.attrs.find(&format!(" {name}=\""))? + name.len() + 3;
        Some(&self.attrs[a..a + self.attrs[a..].find('"')?])
    }
    fn kid(&self, name: &str) -> Option<&Node> {
        self.kids.iter().find(|k| k.name == name)
    }
    /// Every element called `name` below this one, in document order.
    fn all<'a>(&'a self, name: &str, out: &mut Vec<&'a Node>) {
        for k in &self.kids {
            if k.name == name {
                out.push(k);
            }
            k.all(name, out);
        }
    }
    fn find(&self, name: &str) -> Vec<&Node> {
        let mut v = vec![];
        self.all(name, &mut v);
        v
    }
    fn full_text(&self) -> String {
        self.text.clone() + &self.kids.iter().map(|k| k.full_text()).collect::<String>()
    }
}

/// The tree of a well-formed XML text (it panics on one that is not).
fn xml(x: &str) -> Node {
    let mut stack = vec![Node::default()];
    let mut i = 0;
    while let Some(p) = x[i..].find('<') {
        let a = i + p;
        stack.last_mut().unwrap().text.push_str(&x[i..a]);
        let b = a + x[a..].find('>').expect("a tag ends");
        let tag = &x[a + 1..b];
        i = b + 1;
        if tag.starts_with('?') || tag.starts_with('!') {
            continue;
        }
        if let Some(n) = tag.strip_prefix('/') {
            let node = stack.pop().unwrap();
            assert_eq!(node.name, n.trim(), "closed in the wrong place");
            stack.last_mut().expect("an element to close").kids.push(node);
            continue;
        }
        let closed = tag.ends_with('/');
        let tag = tag.trim_end_matches('/');
        let (name, attrs) = tag.split_once(' ').unwrap_or((tag, ""));
        assert!(attrs.matches('"').count() % 2 == 0, "attributes of <{tag}>");
        let node = Node { name: name.trim().to_string(), attrs: format!(" {attrs}"), ..Default::default() };
        if closed {
            stack.last_mut().unwrap().kids.push(node);
        } else {
            stack.push(node);
        }
    }
    assert!(x[i..].trim().is_empty() && stack.len() == 1, "elements left open: {:?}", stack.iter().map(|n| &n.name).collect::<Vec<_>>());
    stack.pop().unwrap()
}

/// The order the schema of WordprocessingML (ECMA-376, wml.xsd) gives
/// the children of these elements: Word rejects or ignores what stands
/// elsewhere.
fn schema_order(name: &str) -> Option<&'static [&'static str]> {
    Some(match name {
        "w:sectPr" => &["w:headerReference", "w:footnotePr", "w:endnotePr", "w:type", "w:pgSz", "w:pgMar", "w:paperSrc", "w:pgBorders", "w:lnNumType", "w:pgNumType", "w:cols", "w:formProt", "w:vAlign", "w:noEndnote", "w:titlePg", "w:textDirection", "w:bidi", "w:rtlGutter", "w:docGrid", "w:printerSettings"],
        "w:tblPr" => &["w:tblStyle", "w:tblpPr", "w:tblOverlap", "w:bidiVisual", "w:tblStyleRowBandSize", "w:tblStyleColBandSize", "w:tblW", "w:jc", "w:tblCellSpacing", "w:tblInd", "w:tblBorders", "w:shd", "w:tblLayout", "w:tblCellMar", "w:tblLook", "w:tblCaption", "w:tblDescription"],
        "w:tcPr" => &["w:cnfStyle", "w:tcW", "w:gridSpan", "w:hMerge", "w:vMerge", "w:tcBorders", "w:shd", "w:noWrap", "w:tcMar", "w:textDirection", "w:tcFitText", "w:vAlign", "w:hideMark"],
        "w:trPr" => &["w:cnfStyle", "w:divId", "w:gridBefore", "w:gridAfter", "w:wBefore", "w:wAfter", "w:cantSplit", "w:trHeight", "w:tblHeader", "w:tblCellSpacing", "w:jc", "w:hidden"],
        "w:pPr" => &[
            "w:pStyle", "w:keepNext", "w:keepLines", "w:pageBreakBefore", "w:framePr", "w:widowControl", "w:numPr", "w:suppressLineNumbers", "w:pBdr", "w:shd", "w:tabs", "w:suppressAutoHyphens", "w:kinsoku", "w:wordWrap", "w:overflowPunct", "w:topLinePunct", "w:autoSpaceDE", "w:autoSpaceDN", "w:bidi", "w:adjustRightInd", "w:snapToGrid", "w:spacing", "w:ind", "w:contextualSpacing", "w:mirrorIndents", "w:suppressOverlap", "w:jc", "w:textDirection",
            "w:textAlignment", "w:textboxTightWrap", "w:outlineLvl", "w:divId", "w:cnfStyle", "w:rPr", "w:sectPr", "w:pPrChange",
        ],
        "w:tblBorders" => &["w:top", "w:left", "w:start", "w:bottom", "w:right", "w:end", "w:insideH", "w:insideV"],
        "w:tcBorders" => &["w:top", "w:left", "w:start", "w:bottom", "w:right", "w:end", "w:insideH", "w:insideV", "w:tl2br", "w:tr2bl"],
        "w:tblCellMar" | "w:tcMar" => &["w:top", "w:left", "w:start", "w:bottom", "w:right", "w:end"],
        "w:tbl" => &["w:tblPr", "w:tblGrid", "w:tr"],
        "w:tr" => &["w:tblPrEx", "w:trPr", "w:tc"],
        _ => return None,
    })
}

/// What is wrong in a part of a DOCX by the rules of the format (not all
/// of them: the ones a table, a paragraph and a section must keep).
fn faults(n: &Node, out: &mut Vec<String>) {
    if let Some(order) = schema_order(&n.name) {
        let mut last = None;
        for k in &n.kids {
            let name = if k.name == "w:footerReference" { "w:headerReference" } else { k.name.as_str() };
            let many = matches!(name, "w:headerReference" | "w:tr" | "w:tc");
            match order.iter().position(|x| *x == name) {
                None => out.push(format!("<{}> does not belong in <{}>", k.name, n.name)),
                Some(ix) => {
                    if last.is_some_and(|l| ix < l || (ix == l && !many)) {
                        out.push(format!("<{}> stands in the wrong place in <{}>: {:?}", k.name, n.name, n.kids.iter().map(|k| k.name.as_str()).collect::<Vec<_>>()));
                    }
                    last = Some(ix);
                }
            }
        }
    }
    match n.name.as_str() {
        "w:tbl" => {
            let grid = n.kid("w:tblGrid").map_or(0, |g| g.kids.iter().filter(|k| k.name == "w:gridCol").count());
            if n.kid("w:tblPr").is_none() || grid == 0 {
                out.push("a table without <w:tblPr> or <w:tblGrid>".into());
            }
            // the columns a row is merged down into from the row above
            let mut open: Vec<bool> = vec![false; grid];
            for (r, row) in n.kids.iter().filter(|k| k.name == "w:tr").enumerate() {
                let mut at = 0;
                let mut now = vec![false; grid];
                for tc in row.kids.iter().filter(|k| k.name == "w:tc") {
                    let pr = tc.kid("w:tcPr");
                    let span = pr.and_then(|p| p.kid("w:gridSpan")).and_then(|g| g.attr("w:val")).map_or(1, |v| v.parse::<usize>().unwrap_or(0));
                    if span == 0 {
                        out.push(format!("row {r}: a gridSpan that is no number"));
                    }
                    if let Some(vm) = pr.and_then(|p| p.kid("w:vMerge")) {
                        match vm.attr("w:val") {
                            Some("restart") => {}
                            None | Some("continue") => {
                                if !open.get(at).copied().unwrap_or(false) {
                                    out.push(format!("row {r}: a cell goes on a merge that no cell above began"));
                                }
                            }
                            Some(v) => out.push(format!("row {r}: vMerge {v:?}")),
                        }
                        for k in at..(at + span).min(grid) {
                            now[k] = true;
                        }
                    }
                    if pr.and_then(|p| p.kid("w:tcW")).is_none() {
                        out.push(format!("row {r}: a cell without <w:tcW>"));
                    }
                    if tc.kids.last().map(|k| k.name.as_str()) != Some("w:p") {
                        out.push(format!("row {r}: a cell that does not end with a paragraph"));
                    }
                    if tc.kids.iter().position(|k| k.name == "w:tcPr").is_some_and(|p| p != 0) {
                        out.push(format!("row {r}: <w:tcPr> is not the first in its cell"));
                    }
                    at += span;
                }
                if at != grid {
                    out.push(format!("row {r} fills {at} of the {grid} columns of <w:tblGrid>"));
                }
                open = now;
            }
        }
        "w:p" | "w:r" => {
            let pr = if n.name == "w:p" { "w:pPr" } else { "w:rPr" };
            if n.kids.iter().position(|k| k.name == pr).is_some_and(|p| p != 0) || n.kids.iter().filter(|k| k.name == pr).count() > 1 {
                out.push(format!("<{pr}> is not the first in its <{}>", n.name));
            }
        }
        "w:jc" => {
            if !matches!(n.attr("w:val"), Some("left" | "center" | "right" | "both" | "distribute" | "start" | "end")) {
                out.push(format!("jc {:?}", n.attr("w:val")));
            }
        }
        "w:vAlign" => {
            if !matches!(n.attr("w:val"), Some("top" | "center" | "both" | "bottom")) {
                out.push(format!("vAlign {:?}", n.attr("w:val")));
            }
        }
        "w:tblW" | "w:tcW" | "w:tblInd" => {
            if !matches!(n.attr("w:type"), Some("dxa" | "pct" | "auto" | "nil")) || n.attr("w:w").is_none_or(|w| w.parse::<i32>().is_err()) {
                out.push(format!("<{}{}>", n.name, n.attrs));
            }
        }
        "w:body" => {
            if n.kids.last().map(|k| k.name.as_str()) != Some("w:sectPr") || n.kids.iter().filter(|k| k.name == "w:sectPr").count() != 1 {
                out.push("<w:body> must end with its one <w:sectPr>".into());
            }
        }
        _ => {}
    }
    if n.text.chars().any(|ch| (ch as u32) < 0x20 && !matches!(ch, '\n' | '\r' | '\t')) {
        out.push(format!("a control character in the text of <{}>", n.name));
    }
    for k in &n.kids {
        faults(k, out);
    }
}

/// The files of a zip package as text.
fn unzip(bytes: &[u8]) -> Vec<(String, String)> {
    use std::io::Read;
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    (0..z.len())
        .map(|i| {
            let mut f = z.by_index(i).unwrap();
            let mut s = String::new();
            let _ = f.read_to_string(&mut s);
            (f.name().to_string(), s)
        })
        .collect()
}

/// A DOCX taken apart: its files, and what the rules above find in them.
struct Docx {
    files: Vec<(String, String)>,
}

impl Docx {
    fn of(d: &Document) -> Docx {
        let x = Docx { files: unzip(&crate::docx::write_docx(d).unwrap()) };
        let mut bad = vec![];
        for (name, text) in x.files.iter().filter(|f| f.0.ends_with(".xml") || f.0.ends_with(".rels")) {
            let mut f = vec![];
            faults(&xml(text), &mut f);
            bad.extend(f.into_iter().map(|m| format!("{name}: {m}")));
        }
        // every header and footer is a part with its type, and every
        // reference in the text names one
        let (types, rels) = (x.file("[Content_Types].xml"), x.file("word/_rels/document.xml.rels"));
        for (name, _) in x.files.iter().filter(|f| f.0.starts_with("word/header") || f.0.starts_with("word/footer")) {
            let kind = if name.contains("header") { "header" } else { "footer" };
            if !types.contains(&format!("<Override PartName=\"/{name}\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.{kind}+xml\"/>")) {
                bad.push(format!("{name} has no content type"));
            }
            if !rels.contains(&format!("Target=\"{}\"", name.trim_start_matches("word/"))) {
                bad.push(format!("{name} has no relationship"));
            }
        }
        let body = xml(x.file("word/document.xml"));
        for tag in ["w:headerReference", "w:footerReference"] {
            for r in body.find(tag) {
                let part = x.part(r.attr("r:id").unwrap_or(""));
                let root = if tag == "w:headerReference" { "<w:hdr " } else { "<w:ftr " };
                if !part.is_some_and(|p| p.contains(root)) {
                    bad.push(format!("<{tag}{}> names no part of its kind", r.attrs));
                }
                if !matches!(r.attr("w:type"), Some("default" | "even" | "first")) {
                    bad.push(format!("<{tag}{}>", r.attrs));
                }
            }
        }
        for s in body.find("w:sectPr") {
            for ty in ["default", "even", "first"] {
                for tag in ["w:headerReference", "w:footerReference"] {
                    if s.kids.iter().filter(|k| k.name == tag && k.attr("w:type") == Some(ty)).count() > 1 {
                        bad.push(format!("a section with two {ty} <{tag}>"));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
        x
    }
    fn file(&self, name: &str) -> &str {
        self.files.iter().find(|f| f.0 == name).map(|f| f.1.as_str()).unwrap_or_else(|| panic!("no {name} in {:?}", self.files.iter().map(|f| &f.0).collect::<Vec<_>>()))
    }
    /// The part a relationship of the main text names.
    fn part(&self, rid: &str) -> Option<&str> {
        let rels = xml(self.file("word/_rels/document.xml.rels"));
        let target = rels.find("Relationship").into_iter().find(|r| r.attr("Id") == Some(rid))?.attr("Target")?.to_string();
        self.files.iter().find(|f| f.0 == format!("word/{target}")).map(|f| f.1.as_str())
    }
    fn body(&self) -> Node {
        xml(self.file("word/document.xml"))
    }
    /// The header or footer (`tag`) of type `ty` of a section.
    fn hf(&self, sect: &Node, tag: &str, ty: &str) -> Option<Node> {
        let r = sect.kids.iter().find(|k| k.name == tag && k.attr("w:type") == Some(ty))?;
        Some(xml(self.part(r.attr("r:id")?)?))
    }
}

/// The paragraphs of a part that hold a PAGE field: (alignment, text
/// around the field).
fn page_fields(part: &Node) -> Vec<(String, String)> {
    part.find("w:p")
        .into_iter()
        .filter(|p| p.find("w:instrText").iter().any(|i| i.text.trim() == "PAGE"))
        .map(|p| {
            // a field is begin, instruction, separate, result, end
            let kinds: Vec<&str> = p.find("w:fldChar").iter().filter_map(|f| f.attr("w:fldCharType")).collect();
            assert_eq!(kinds, ["begin", "separate", "end"], "the field's parts");
            let jc = p.kid("w:pPr").and_then(|pr| pr.kid("w:jc")).and_then(|j| j.attr("w:val")).unwrap_or("left").to_string();
            let text: String = p.find("w:t").iter().map(|t| t.text.clone()).collect();
            (jc, text)
        })
        .collect()
}

fn text_doc(lead: Vec<El>, text: &str) -> Document {
    let mut d = Document::new();
    d.els = lead.into_iter().chain(t(text)).collect();
    d
}

fn table_els(pos: TblPos) -> Vec<El> {
    // three columns; A1 covers two columns, A2 two rows
    let mut e = vec![c(Code::TblDef { cols: vec![2000, 2000, 2000] }), c(Code::TblOpt(TblOpt { pos, ..Default::default() }))];
    e.extend([c(Code::Row), c(Code::Cell), c(Code::Join { cols: 2, rows: 1 }), c(Code::Just(Justify::Center))]);
    e.extend(t("wide"));
    e.push(c(Code::Cell));
    e.push(c(Code::Cell));
    e.extend(t("c1"));
    e.extend([c(Code::Row), c(Code::Cell), c(Code::Join { cols: 1, rows: 2 }), c(Code::Just(Justify::Left))]);
    e.extend(t("tall"));
    e.extend([c(Code::Cell), c(Code::Just(Justify::Right))]);
    e.extend(t("b2"));
    e.push(c(Code::Cell));
    e.extend(t("c2"));
    e.extend([c(Code::Row), c(Code::Cell), c(Code::Cell)]);
    e.extend(t("b3"));
    e.extend([c(Code::Cell), c(Code::Just(Justify::Center))]);
    e.extend(t("c3"));
    e.extend([c(Code::TblOff), c(Code::Just(Justify::Full))]);
    e
}

/// A document like the one of the issue: margins, numbering at the bottom
/// right from 161, a header with ^B, a centred title page without header
/// and number, a second page without its header, then text and a table
/// behind `[SMALL]`.
fn report() -> Document {
    let mut d = Document::new();
    let mut e = vec![c(Code::LRMargin { left: 2040, right: 1800 }), c(Code::TBMargin { top: 1800, bottom: 1800 }), c(Code::PageNumberPos(7)), c(Code::PageNumber(161))];
    e.push(c(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: [c(Code::Center)].into_iter().chain(t("Head ")).chain([El::Ch('\u{2}')]).collect() }));
    e.extend([c(Code::CenterPage), c(Code::Suppress(0x3D)), c(Code::Just(Justify::Center))]);
    e.extend(t("Title"));
    e.extend([c(Code::HPg), c(Code::Suppress(4)), c(Code::Just(Justify::Full))]);
    e.extend(t("Second page."));
    e.push(c(Code::HPg));
    e.extend(t("Third page."));
    e.extend([c(Code::HRt), c(Code::AttrOn(Attr::Small))]);
    e.extend(table_els(TblPos::Full));
    e.extend(t("After."));
    d.els = e;
    d
}

/// Tables in a DOCX keep the rules of the format: the order of what
/// stands in tblPr, tcPr, pPr and sectPr, every row as wide as tblGrid,
/// merges begun before they go on, every cell ending with a paragraph.
#[test]
fn t2_docx_keeps_the_rules_of_the_format() {
    for pos in [TblPos::Left, TblPos::Right, TblPos::Center, TblPos::Full] {
        let mut d = Document::new();
        d.els = t("Before").into_iter().chain([c(Code::HRt)]).chain(table_els(pos)).chain(t("After")).collect();
        let x = Docx::of(&d);
        let body = x.body();
        let tbl = body.find("w:tbl");
        assert_eq!(tbl.len(), 1);
        let rows: Vec<Vec<&Node>> = tbl[0].kids.iter().filter(|k| k.name == "w:tr").map(|r| r.kids.iter().filter(|k| k.name == "w:tc").collect()).collect();
        // the wide cell is one cell over two columns, the tall one begins
        // a merge that the cell below goes on with
        assert_eq!(rows.iter().map(|r| r.len()).collect::<Vec<_>>(), [2, 3, 3], "{pos:?}");
        let pr = |r: usize, k: usize, name: &str| rows[r][k].kid("w:tcPr").and_then(|p| p.kid(name)).map(|n| n.attr("w:val").unwrap_or("").to_string());
        assert_eq!(pr(0, 0, "w:gridSpan").as_deref(), Some("2"), "{pos:?}");
        assert_eq!(pr(1, 0, "w:vMerge").as_deref(), Some("restart"), "{pos:?}");
        assert!(matches!(pr(2, 0, "w:vMerge").as_deref(), Some("" | "continue")), "{pos:?}");
    }
    Docx::of(&report());
}

/// The alignment of a cell holds in the cells behind it until another is
/// set (as on screen): every cell says its own in the DOCX.
#[test]
fn t2_docx_cells_keep_the_alignment_in_force() {
    let mut d = Document::new();
    d.els = t("Before").into_iter().chain([c(Code::HRt)]).chain(table_els(TblPos::Left)).chain(t("After")).collect();
    let body = Docx::of(&d).body();
    let got: Vec<(String, String)> = body.find("w:tc").iter().map(|tc| (tc.full_text(), tc.find("w:jc").first().and_then(|j| j.attr("w:val")).unwrap_or("-").to_string())).collect();
    let want = [("wide", "center"), ("c1", "center"), ("tall", "left"), ("b2", "right"), ("c2", "right"), ("", "-"), ("b3", "right"), ("c3", "center")];
    assert_eq!(got.iter().map(|x| (x.0.as_str(), x.1.as_str())).collect::<Vec<_>>(), want);
    // and the text behind the table is justified again
    let after = body.find("w:p").into_iter().find(|p| p.full_text() == "After").unwrap();
    assert_eq!(after.find("w:jc")[0].attr("w:val"), Some("both"));
}

/// Margins set by codes at the top of the document are the margins of
/// the page in Word, not indents of every paragraph; a table from margin
/// to margin then stands between them.
#[test]
fn t2_docx_margins_at_the_top_are_page_margins() {
    let x = Docx::of(&report());
    let body = x.body();
    for s in body.find("w:sectPr") {
        let m = s.kid("w:pgMar").expect("pgMar");
        assert_eq!((m.attr("w:left"), m.attr("w:right"), m.attr("w:top"), m.attr("w:bottom")), (Some("2448"), Some("2160"), Some("2160"), Some("2160")));
    }
    assert!(body.find("w:ind").iter().all(|i| i.attr("w:left").is_none_or(|v| v == "0") && i.attr("w:right").is_none_or(|v| v == "0")), "an indent is left");
    let tbl = body.find("w:tbl");
    let w = tbl[0].kid("w:tblPr").unwrap().kid("w:tblW").unwrap();
    assert_eq!((w.attr("w:w"), w.attr("w:type")), (Some("5000"), Some("pct")));
    // the columns fill the width between the margins: 8.5" less 1.7" and 1.5"
    let grid: i32 = tbl[0].kid("w:tblGrid").unwrap().kids.iter().map(|g| g.attr("w:w").unwrap().parse::<i32>().unwrap()).sum();
    assert!((grid - (10200 - 2040 - 1800) * 6 / 5).abs() <= 3, "{grid}");
    // margins changed further down stay what they were: indents
    let mut d = text_doc(vec![], "One");
    d.els.extend([c(Code::HRt), c(Code::LRMargin { left: 2400, right: 1200 })]);
    d.els.extend(t("Two"));
    let body = Docx::of(&d).body();
    assert_eq!(body.find("w:pgMar")[0].attr("w:left"), Some("1440"));
    let two = body.find("w:p").into_iter().find(|p| p.full_text() == "Two").unwrap();
    assert_eq!(two.find("w:ind")[0].attr("w:left"), Some("1440"));
}

/// `[HRt][SMALL][Tbl Def]`: no empty paragraph in front of the table, and
/// the attribute holds in its cells.
#[test]
fn t2_docx_no_empty_paragraph_before_a_table() {
    let body = Docx::of(&report()).body();
    let b = body.find("w:body")[0];
    let at = b.kids.iter().position(|k| k.name == "w:tbl").unwrap();
    assert_eq!(b.kids[at - 1].full_text(), "Third page.", "what stands in front of the table");
    let tc = &b.kids[at].find("w:tc")[0].find("w:r")[0];
    // (small: a size below the 12 points of the text)
    let sz = tc.find("w:sz").first().and_then(|s| s.attr("w:val")).map(|v| v.parse::<i32>().unwrap());
    assert!(sz.is_some_and(|s| s < 24), "{sz:?}");
    // two tables in a row keep a paragraph between them (Word joins them otherwise)
    let mut d = Document::new();
    d.els = table_els(TblPos::Left).into_iter().chain(table_els(TblPos::Left)).collect();
    let body = Docx::of(&d).body();
    let kinds: Vec<&str> = body.find("w:body")[0].kids.iter().map(|k| k.name.as_str()).collect();
    let first = kinds.iter().position(|k| *k == "w:tbl").unwrap();
    assert_eq!(kinds[first + 1], "w:p", "{kinds:?}");
}

/// `[Pg Numbering]`: a PAGE field in the header or the footer, on the
/// side of the position; alternating positions: one for odd and one for
/// even pages.
#[test]
fn t2_docx_page_numbering_is_a_page_field() {
    for pos in 1..=8u8 {
        let x = Docx::of(&text_doc(vec![c(Code::PageNumberPos(pos))], "Text"));
        let body = x.body();
        let sect = body.find("w:sectPr")[0];
        let (mine, other) = if pos <= 4 { ("w:headerReference", "w:footerReference") } else { ("w:footerReference", "w:headerReference") };
        assert!(sect.kid(other).is_none(), "position {pos}");
        let side = |ty: &str| -> Vec<(String, String)> { x.hf(sect, mine, ty).map(|p| page_fields(&p)).unwrap_or_default() };
        let jc = [["left"], ["center"], ["right"], ["right"]][((pos - 1) % 4) as usize][0];
        assert_eq!(side("default"), [(jc.to_string(), "1".to_string())], "position {pos}");
        let alternating = pos % 4 == 0;
        assert_eq!(side("even"), if alternating { vec![("left".to_string(), "1".to_string())] } else { vec![] }, "position {pos}");
        assert_eq!(x.file("word/settings.xml").contains("<w:evenAndOddHeaders/>"), alternating, "position {pos}");
        // an empty line between the number and the text of the page
        let part = x.hf(sect, mine, "default").unwrap();
        let paras = part.find("w:p");
        assert_eq!(paras.len(), 2, "position {pos}");
        assert!(paras[if pos <= 4 { 1 } else { 0 }].full_text().is_empty(), "position {pos}");
    }
    // none without the code
    let x = Docx::of(&text_doc(vec![], "Text"));
    assert!(!x.files.iter().any(|f| f.1.contains("PAGE")));
    // with a footer: the number below it; `[Pg Num Style]` around the field
    let foot = c(Code::HeadFoot { which: 2, occ: Occurrence::Every, els: t("Foot") });
    let x = Docx::of(&text_doc(vec![c(Code::Fmt(crate::fmt::Fmt::PgNumStyle("Page ^B.".into()))), c(Code::PageNumberPos(6)), foot], "Text"));
    let part = x.hf(x.body().find("w:sectPr")[0], "w:footerReference", "default").unwrap();
    let texts: Vec<String> = part.find("w:p").iter().map(|p| p.full_text()).collect();
    assert_eq!(texts, ["Foot", "Page  PAGE 1."]);
    assert_eq!(page_fields(&part), [("center".to_string(), "Page 1.".to_string())]);
}

/// ^B in a header or footer is the number of the page: a PAGE field.
#[test]
fn t2_docx_ctrl_b_is_a_page_field() {
    let head = c(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: [c(Code::FlushRight)].into_iter().chain(t("Page ")).chain([El::Ch('\u{2}')]).collect() });
    let x = Docx::of(&text_doc(vec![head], "Text"));
    let part = x.hf(x.body().find("w:sectPr")[0], "w:headerReference", "default").unwrap();
    assert_eq!(page_fields(&part), [("right".to_string(), "Page 1".to_string())]);
}

/// `[Suppress]` on the first page, and on a page behind a `[HPg]`: the
/// section has a first page of its own (`w:titlePg`) whose header and
/// footer hold what is not suppressed; `[Center Pg]`: `w:vAlign` for the
/// section of that page alone; the new page number once.
#[test]
fn t2_docx_suppress_and_center_page() {
    let x = Docx::of(&report());
    let body = x.body();
    let sects = body.find("w:sectPr");
    assert_eq!(sects.len(), 2, "one section for the title page, one for the rest");
    // the title page: centred top to bottom, nothing in header and footer
    let s = sects[0];
    assert_eq!(s.kid("w:vAlign").and_then(|v| v.attr("w:val")), Some("center"));
    assert!(s.kid("w:titlePg").is_some());
    assert_eq!(s.kid("w:pgNumType").and_then(|v| v.attr("w:start")), Some("161"));
    for tag in ["w:headerReference", "w:footerReference"] {
        let first = x.hf(s, tag, "first").unwrap_or_else(|| panic!("{tag} of the first page"));
        assert_eq!(first.full_text().trim(), "", "{tag}");
        assert!(page_fields(&first).is_empty());
    }
    // it ends where the page ends: the section behind it starts a page
    assert!(s.kid("w:type").is_none() && sects[1].kid("w:type").is_none());
    // the rest: its first page without the header, but with the number
    let s = sects[1];
    assert!(s.kid("w:vAlign").is_none() && s.kid("w:titlePg").is_some());
    assert!(s.kid("w:pgNumType").is_none_or(|p| p.attr("w:start").is_none()), "numbering starts once");
    assert_eq!(x.hf(s, "w:headerReference", "first").unwrap().full_text().trim(), "");
    assert_eq!(page_fields(&x.hf(s, "w:footerReference", "first").unwrap()), [("right".to_string(), "1".to_string())]);
    // the other pages: the header with its number, the number at the bottom right
    let head = x.hf(s, "w:headerReference", "default").unwrap();
    assert_eq!(page_fields(&head), [("center".to_string(), "Head 1".to_string())]);
    assert_eq!(page_fields(&x.hf(s, "w:footerReference", "default").unwrap()), [("right".to_string(), "1".to_string())]);
    // 5.1 leaves a line between the header and the text
    assert!(head.find("w:p").last().unwrap().full_text().is_empty());
    // the second [HPg] is a page break in the text
    assert_eq!(body.find("w:br").iter().filter(|b| b.attr("w:type") == Some("page")).count(), 1);
    // the pages stay in order
    let texts: Vec<String> = body.find("w:p").iter().map(|p| p.full_text()).filter(|s| !s.is_empty()).collect();
    assert_eq!(&texts[..3], ["Title", "Second page.", "Third page."]);

    // only the number suppressed on page one (the plain case)
    let x = Docx::of(&text_doc(vec![c(Code::PageNumberPos(6)), c(Code::Suppress(crate::fmt::SUP_PGNUM))], "Text"));
    let body = x.body();
    let s = body.find("w:sectPr")[0];
    assert!(s.kid("w:titlePg").is_some());
    assert!(page_fields(&x.hf(s, "w:footerReference", "first").unwrap()).is_empty());
    assert_eq!(page_fields(&x.hf(s, "w:footerReference", "default").unwrap()).len(), 1);
    // "print the number at the bottom centre" of that page
    let x = Docx::of(&text_doc(vec![c(Code::PageNumberPos(3)), c(Code::Suppress(crate::fmt::SUP_PG_BC))], "Text"));
    let body = x.body();
    let s = body.find("w:sectPr")[0];
    assert!(page_fields(&x.hf(s, "w:headerReference", "first").unwrap()).is_empty());
    assert_eq!(page_fields(&x.hf(s, "w:footerReference", "first").unwrap()), [("center".to_string(), "1".to_string())]);
    // a document without these codes has one plain section
    let x = Docx::of(&text_doc(vec![], "Text"));
    let body = x.body();
    let s = body.find("w:sectPr");
    assert!(s.len() == 1 && s[0].kid("w:titlePg").is_none() && s[0].kid("w:vAlign").is_none());
}

/// What Word reads is what was written: the document comes back.
#[test]
fn t2_docx_comes_back() {
    let d = report();
    let back = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
    assert_eq!(back.els, d.els);
}

/// ODT and RTF: the margins at the top are the page's, the table has no
/// empty paragraph in front of it and its cells no indents.
#[test]
fn t2_odt_and_rtf_margins_and_tables() {
    let d = report();
    let files = unzip(&crate::odt::write_odt(&d).unwrap());
    let get = |n: &str| files.iter().find(|f| f.0 == n).map(|f| f.1.clone()).unwrap();
    let (styles, content) = (xml(&get("styles.xml")), xml(&get("content.xml")));
    let page = styles.find("style:page-layout-properties");
    assert_eq!((page[0].attr("fo:margin-left"), page[0].attr("fo:margin-right"), page[0].attr("fo:margin-top"), page[0].attr("fo:margin-bottom")), (Some("1.7000in"), Some("1.5000in"), Some("1.5000in"), Some("1.5000in")));
    for p in content.find("style:paragraph-properties") {
        assert_eq!((p.attr("fo:margin-left"), p.attr("fo:margin-right")), (Some("0.0000in"), Some("0.0000in")), "{}", p.attrs);
    }
    let text = content.find("office:text");
    let at = text[0].kids.iter().position(|k| k.name == "table:table").unwrap();
    assert_eq!(text[0].kids[at - 1].full_text(), "Third page.");
    // every row holds the three cells of its columns (covered ones too)
    let tbl = &text[0].kids[at];
    assert_eq!(tbl.kids.iter().filter(|k| k.name == "table:table-column").count(), 3);
    for row in tbl.kids.iter().filter(|k| k.name == "table:table-row") {
        assert_eq!(row.kids.iter().filter(|k| k.name == "table:table-cell" || k.name == "table:covered-table-cell").count(), 3);
        for cell in row.kids.iter().filter(|k| k.name == "table:table-cell") {
            assert!(cell.kid("text:p").is_some());
        }
    }

    let rtf = crate::export::to_rtf(&d);
    assert!(rtf.contains("\\margl2448") && rtf.contains("\\margr2160") && rtf.contains("\\margt2160") && rtf.contains("\\margb2160"), "{}", &rtf[..rtf.len().min(900)]);
    // (no paragraph of the text or of a cell is indented)
    for (k, _) in rtf.match_indices("\\li") {
        let n: String = rtf[k + 3..].chars().take_while(|ch| ch.is_ascii_digit() || *ch == '-').collect();
        if !n.is_empty() && !rtf[k..].starts_with("\\line") && !rtf[k..].starts_with("\\lin") {
            assert_eq!(n, "0", "{}", &rtf[k.saturating_sub(40)..(k + 40).min(rtf.len())]);
        }
    }
    // rows and cells pair up
    let rows = rtf.match_indices("\\row").filter(|(k, _)| !rtf[k + 4..].starts_with(|ch: char| ch.is_ascii_alphabetic())).count();
    assert_eq!((rtf.matches("\\trowd").count() % 3, rows), (0, 3));
}
