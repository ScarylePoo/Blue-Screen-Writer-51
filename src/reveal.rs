//! Reveal Codes text for every code — what WP 5.1 shows between brackets.

use crate::doc::*;

pub fn tabs_text(t: &TabSet) -> String {
    let mut s = String::from(if t.relative { "Rel; " } else { "Abs; " });
    if t.stops.is_empty() {
        return format!("{s}No Tabs");
    }
    // evenly spaced left tabs → "Rel; -1", every 0.5""
    if t.stops.len() >= 3 && t.stops.iter().all(|x| x.kind == TabKind::Left && !x.dot_leader) {
        let step = t.stops[1].pos - t.stops[0].pos;
        if step > 0 && t.stops.windows(2).all(|w| w[1].pos - w[0].pos == step) {
            return format!("{s}{}, every {}", fmt_inches(t.stops[0].pos), fmt_inches(step));
        }
    }
    let parts: Vec<String> = t
        .stops
        .iter()
        .take(8)
        .map(|st| {
            let mut p = fmt_inches(st.pos).trim_end_matches('"').to_string();
            match st.kind {
                TabKind::Left => {}
                TabKind::Center => p.push('C'),
                TabKind::Right => p.push('R'),
                TabKind::Decimal => p.push('D'),
            }
            if st.dot_leader {
                p.push('.');
            }
            p
        })
        .collect();
    s.push_str(&parts.join(","));
    if t.stops.len() > 8 {
        s.push_str("...");
    }
    s
}

/// `code_text` with what the document knows: the style codes of a
/// paragraph or a character style (6.x) say what kind of style it is; a
/// paired style of 5.1 keeps `[Style On]`.
pub fn doc_code_text(doc: &Document, c: &Code) -> String {
    // (a line style of the document by its name, not its number)
    let (Code::StyleOn(n) | Code::StyleOff(n)) = c else { return if doc.line_defs.is_empty() { code_text(c) } else { crate::linefill::with_line_names(&doc.line_defs, || code_text(c)) } };
    let on = matches!(c, Code::StyleOn(_));
    match doc.styles.iter().find(|s| s.name == *n).map(|s| s.kind) {
        Some(StyleKind::Paragraph) if on => format!("[Para Style:{n}]"),
        Some(StyleKind::Paragraph) => format!("[Para Style End:{n}]"),
        Some(StyleKind::Character) => format!("[Char Style {}:{n}]", if on { "On" } else { "Off" }),
        _ => code_text(c),
    }
}

/// The bracketed Reveal Codes token for a code, e.g. `[BOLD]`.
pub fn code_text(c: &Code) -> String {
    match c {
        Code::HRt => "[HRt]".into(),
        Code::HPg => "[HPg]".into(),
        Code::Tab => "[Tab]".into(),
        // (the Reveal Codes window shows [Cntr Tab]/[Rgt Tab]/[Dec Tab]
        // according to the stop the tab lands on — see tab_text)
        Code::Indent => "[\u{2192}Indent]".into(),
        Code::DblIndent => "[\u{2192}Indent\u{2190}]".into(),
        Code::MarRel => "[\u{2190}Mar Rel]".into(),
        Code::Center => "[Center]".into(),
        Code::FlushRight => "[Flsh Rgt]".into(),
        Code::HardSpace => "[ ]".into(),
        Code::HardHyphen => "-".into(),
        Code::SoftHyphen => "-".into(),
        Code::AttrOn(a) => format!("[{}]", a.mnemonic()),
        Code::AttrOff(a) => format!("[{}]", a.mnemonic().to_lowercase()),
        Code::Font(f) => {
            let pts = f.size_cpt as f64 / 100.0;
            let pts = if (pts - pts.round()).abs() < 0.001 { format!("{}", pts as i64) } else { format!("{pts}") };
            format!("[Font:{} {}pt]", f.name, pts)
        }
        Code::LRMargin { left, right } => format!("[L/R Mar:{},{}]", fmt_inches(*left), fmt_inches(*right)),
        Code::TBMargin { top, bottom } => format!("[T/B Mar:{},{}]", fmt_inches(*top), fmt_inches(*bottom)),
        Code::LineSpacing(s) => {
            let v = *s as f64 / 100.0;
            if s % 100 == 0 { format!("[Ln Spacing:{}]", s / 100) } else { format!("[Ln Spacing:{v}]") }
        }
        Code::Just(j) => format!("[Just:{}]", j.name()),
        Code::TabSet(t) => format!("[Tab Set:{}]", tabs_text(t)),
        Code::CenterPage => "[Center Pg]".into(),
        Code::Comment(_) => "[Comment]".into(),
        Code::DateCode(f) => format!("[Date:{f}]"),
        Code::Hyphenation(on) => if *on { "[Hyph On]".into() } else { "[Hyph Off]".into() },
        Code::WidowOrphan(on) => if *on { "[W/O On]".into() } else { "[W/O Off]".into() },
        Code::PageNumber(n) => format!("[Pg Num:{n}]"),
        Code::PageNumberPos(p) => format!("[Pg Numbering:{}]", page_num_pos_name(*p)),
        Code::Suppress(b) => crate::fmt::suppress_text(*b),
        Code::Note { kind, els } => {
            let label = if *kind == NoteKind::Foot { "Footnote" } else { "Endnote" };
            format!("[{label}:#;[Note Num]{}]", preview(els))
        }
        Code::HeadFoot { which, occ, els } => {
            let name = hf_name(*which);
            if *occ == Occurrence::Discontinue {
                format!("[{name}:Discontinue]")
            } else {
                format!("[{name}:{};{}]", occ.name(), preview(els))
            }
        }
        Code::TblDef { cols } => {
            let ws: Vec<String> = cols.iter().map(|w| fmt_inches(*w)).collect();
            format!("[Tbl Def:I;{},{}]", cols.len(), ws.join(","))
        }
        Code::Row => "[Row]".into(),
        Code::Join { cols, rows } => format!("[Join:{cols}x{rows}]"),
        Code::TblOpt(o) => {
            // only what differs from the defaults
            let d = TblOpt::default();
            let mut parts: Vec<String> = vec![];
            if o.header_rows != 0 {
                parts.push(format!("Hdr {}", o.header_rows));
            }
            if o.pad != d.pad {
                parts.push(format!("Spacing {}", o.pad.iter().map(|p| crate::doc::fmt_inches_fine(*p)).collect::<Vec<_>>().join(",")));
            }
            if o.neg_paren {
                parts.push("Neg ()".into());
            }
            match o.pos {
                TblPos::Left => {}
                TblPos::Right => parts.push("Pos Right".into()),
                TblPos::Center => parts.push("Pos Center".into()),
                TblPos::Full => parts.push("Pos Full".into()),
                TblPos::Set(x) => parts.push(format!("Pos {}", fmt_inches(x))),
            }
            if o.gray != d.gray {
                parts.push(format!("Gray {}%", o.gray));
            }
            if o.no_auto_row {
                parts.push("No Auto Row".into());
            }
            format!("[Tbl Opt:{}]", parts.join(";"))
        }
        Code::CellFmt(f) => {
            let mut parts: Vec<String> = vec![];
            for (k, side) in CellFmt::SIDES.iter().enumerate() {
                if let Some(s) = f.lines[k] {
                    parts.push(format!("{side} {}", s.name()));
                }
            }
            if f.shade {
                parts.push("Shade On".into());
            }
            format!("[Cell Lines:{}]", parts.join(";"))
        }
        Code::NumType { scope, fmt } => {
            let pre = match scope {
                NumScope::Cell => "",
                NumScope::Column => "Col ",
                NumScope::Table => "Tbl ",
            };
            format!("[{pre}Num Type:{}]", crate::math::num_fmt_text(fmt))
        }
        Code::CellOpt(o) => {
            let mut parts: Vec<&str> = vec![];
            if o.lock {
                parts.push("Lock");
            }
            if o.ignore {
                parts.push("Ignore");
            }
            match o.valign {
                VAlign::Top => {}
                VAlign::Center => parts.push("Center"),
                VAlign::Bottom => parts.push("Bottom"),
            }
            format!("[Cell Opt:{}]", parts.join(";"))
        }
        Code::TblX(x) => crate::tables::tblx::reveal(x),
        Code::NumVal { val, .. } => format!("[Value:{val}]"),
        Code::Cell => "[Cell]".into(),
        Code::TblOff => "[Tbl Off]".into(),
        Code::ColDef { kind, cols } => crate::columns::reveal_text(*kind, cols),
        Code::ColOn => "[Col On]".into(),
        Code::ColOff => "[Col Off]".into(),
        Code::RevOn { del, author, date } => {
            let d = crate::track::local_date(date);
            if *del { format!("[DEL:{author} {d}]") } else { format!("[INS:{author} {d}]") }
        }
        Code::RevOff { del } => if *del { "[del]".into() } else { "[ins]".into() },
        Code::Merge(n) => format!("[Mrg:{n}]"),
        Code::MathDef(_) => "[Math Def]".into(),
        Code::Math(on) => if *on { "[Math On]".into() } else { "[Math Off]".into() },
        Code::MathOp(c) => c.to_string(),
        Code::Formula(f) => format!("[Formula:{f}]"),
        Code::TblName { name, cols, rows } => match (cols, rows) {
            (1, 1) => format!("[Name:{name}]"),
            (0, 0) => format!("[Name:{name};Table]"),
            (1, 0) => format!("[Name:{name};Column]"),
            (0, 1) => format!("[Name:{name};Row]"),
            _ => format!("[Name:{name};Block {cols}x{rows}]"),
        },
        Code::FltCell(f) => format!("[Flt Cell Begin:{f}]"),
        Code::FltCellEnd => "[Flt Cell End]".into(),
        Code::SsLink { file, range, .. } => {
            let name = std::path::Path::new(file).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| file.clone());
            if range.is_empty() { format!("[Link:{name}]") } else { format!("[Link:{name};{range}]") }
        }
        Code::SsLinkEnd => "[Link End]".into(),
        Code::Link(url) => format!("[Link:{url}]"),
        Code::LinkEnd => "[Link End]".into(),
        Code::Bookmark(name) => format!("[Bookmark:{name}]"),
        Code::StyleOn(n) => format!("[Style On:{n}]"),
        Code::StyleOff(n) => format!("[Style Off:{n}]"),
        Code::OpenStyle(n) => format!("[Open Style:{n}]"),
        Code::ParNum(None) => "[Par Num:Auto]".into(),
        Code::ParNum(Some(l)) => format!("[Par Num:{l}]"),
        Code::ParNumDef(_) => "[Par Num Def]".into(),
        Code::Outline(on) => if *on { "[Outline On]".into() } else { "[Outline Off]".into() },
        Code::Fmt(f) => f.reveal(),
        Code::GBox(_) | Code::BoxOpt(_) | Code::BoxNewNum(..) | Code::BoxNum | Code::GLine(_) => crate::gfx::reveal(c).unwrap_or_default(),
        Code::Unknown { name, .. } => format!("[{name}]"),
        Code::Mark(m) => mark_text(m),
        Code::FlushRightDot => "[Dot Flsh Rgt]".into(),
        Code::CenterDot => "[Dot Center]".into(),
    }
}

/// Reveal Codes text of a Mark Text code.
pub fn mark_text(m: &Mark) -> String {
    let lk = |list: bool| if list { "List" } else { "ToC" };
    match m {
        Mark::Begin { list, n } => format!("[Mark:{},{n}]", lk(*list)),
        Mark::End { list, n } => format!("[End Mark:{},{n}]", lk(*list)),
        Mark::Index { heading, sub } => {
            if sub.is_empty() { format!("[Index:{heading}]") } else { format!("[Index:{heading};{sub}]") }
        }
        Mark::ToA { section, short, full } => {
            if *section == 0 { format!("[ToA:;{short};]") } else { format!("[ToA:{section};{short};{}]", preview_str(full)) }
        }
        Mark::DefToc { levels, styles, .. } => {
            let s: Vec<String> = styles.iter().take(*levels as usize).map(|x| (x + 1).to_string()).collect();
            format!("[Def Mark:ToC,{levels}:{}]", s.join(","))
        }
        Mark::DefList { n, style } => format!("[Def Mark:List,{n}:{}]", style + 1),
        Mark::DefIndex { style, concordance } => {
            if concordance.is_empty() { format!("[Def Mark:Index,{}]", style + 1) } else { format!("[Def Mark:Index,{};{concordance}]", style + 1) }
        }
        Mark::DefToA { section, .. } => format!("[Def Mark:ToA,{section}]"),
        Mark::EndDef => "[End Def]".into(),
        Mark::Ref { name, kind, text } => format!("[Ref({name}):{} {}]", Mark::ref_kind_name(*kind), if text.is_empty() { "?" } else { text }),
        Mark::Target { name } => format!("[Target({name})]"),
        Mark::Subdoc(f) => format!("[Subdoc:{f}]"),
        Mark::SubdocStart(f) => format!("[Subdoc Start:{f}]"),
        Mark::SubdocEnd(f) => format!("[Subdoc End:{f}]"),
    }
}

fn preview_str(s: &str) -> String {
    // (the full form of an authority holds its codes as signs of their own)
    let one: String = crate::marktext::full_plain(s).chars().map(|c| if c == '\n' { ' ' } else { c }).collect();
    if one.chars().count() > 30 { one.chars().take(30).collect::<String>() + "…" } else { one }
}

pub fn page_num_pos_name(p: u8) -> &'static str {
    match p {
        1 => "Top Left",
        2 => "Top Center",
        3 => "Top Right",
        4 => "Alternating Top",
        5 => "Bottom Left",
        6 => "Bottom Center",
        7 => "Bottom Right",
        8 => "Alternating Bottom",
        _ => "None",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names() {
        assert_eq!(code_text(&Code::AttrOn(Attr::Bold)), "[BOLD]");
        assert_eq!(code_text(&Code::AttrOff(Attr::Bold)), "[bold]");
        assert_eq!(code_text(&Code::LRMargin { left: 1200, right: 1800 }), "[L/R Mar:1\",1.5\"]");
        assert_eq!(code_text(&Code::Font(FontSpec { name: "Times New Roman".into(), size_cpt: 1200 })), "[Font:Times New Roman 12pt]");
    }
}

/// Abbreviated text of nested elements, as Reveal Codes shows it.
pub fn preview(els: &[El]) -> String {
    let mut s = String::new();
    for e in els {
        match e {
            El::Ch('\u{2}') => s.push_str("^B"),
            El::Ch(c) => s.push(*c),
            El::Code(Code::HRt) => s.push_str("[HRt]"),
            El::Code(Code::Tab) => s.push_str("[Tab]"),
            _ => {}
        }
        if s.chars().count() > 50 {
            let t: String = s.chars().take(50).collect();
            return t + "…";
        }
    }
    s
}

/// What Reveal Codes shows for a character under its cursor: `[Ā:1,92]`
/// (the character and its WordPerfect character set number), or
/// `[Ḥ:U,1E24]` for a character the sets lack.  Plain ASCII shows as
/// itself (None).  A combining mark stands on a dotted circle.
pub fn char_text(c: char) -> Option<String> {
    if (' '..='~').contains(&c) || c.is_control() {
        return None;
    }
    let glyph = if crate::chargrid::is_mark(c as u32) { format!("\u{25CC}{c}") } else { c.to_string() };
    Some(match crate::wpchars::unicode_to_wp(c) {
        Some((set, idx)) if set > 0 => format!("[{glyph}:{set},{idx}]"),
        _ => format!("[{glyph}:U,{:04X}]", c as u32),
    })
}

/// `[Tab]`, `[Cntr Tab]`, `[Rgt Tab]`, `[Dec Tab]`.
pub fn tab_text(k: TabKind) -> &'static str {
    match k {
        TabKind::Left => "[Tab]",
        TabKind::Center => "[Cntr Tab]",
        TabKind::Right => "[Rgt Tab]",
        TabKind::Decimal => "[Dec Tab]",
    }
}

/// The number of the character under the cursor in Reveal Codes (issue #15).
#[cfg(test)]
mod char_number_tests {
    use crate::doc::*;
    use crate::ui::Wp;

    #[test]
    fn numbers_of_characters() {
        assert_eq!(super::char_text('A'), None);
        assert_eq!(super::char_text('~'), None);
        assert_eq!(super::char_text('Ā').as_deref(), Some("[Ā:1,92]"));
        assert_eq!(super::char_text('ä').as_deref(), Some("[ä:1,31]"));
        assert_eq!(super::char_text('€').as_deref(), Some("[€:4,72]"));
        assert_eq!(super::char_text('Ḥ').as_deref(), Some("[Ḥ:U,1E24]"));
        // more than four digits, and a combining mark on its dotted circle
        assert_eq!(super::char_text('\u{1F600}').as_deref(), Some("[\u{1F600}:U,1F600]"));
        assert!(super::char_text('\u{5B4}').unwrap().starts_with("[\u{25CC}\u{5B4}:"));
    }

    fn row_with(wp: &Wp, what: &str) -> Option<String> {
        let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>()).find(|l| l.contains(what))
    }

    fn reveal(text: &str, cursor: usize) -> Wp {
        let mut wp = Wp::new(80, 25);
        wp.ed().doc.els = text.chars().map(El::Ch).collect();
        wp.ed().cursor = cursor;
        wp.ed().reveal = true;
        wp.ed().relayout();
        wp
    }

    #[test]
    fn the_character_under_the_cursor_shows_its_number() {
        for boxes in [false, true] {
            crate::dlg::set(boxes);
            // on the character: expanded in the cursor colour
            let wp = reveal("xĀyḤz", 1);
            let row = row_with(&wp, "[Ā:1,92]").expect("expanded");
            assert!(row.contains("x[Ā:1,92]yḤz"), "{row}");
            let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
            wp.draw(&mut g);
            let line = |r: usize| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>();
            let r = (0..25).find(|r| line(*r).contains("[Ā:1,92]")).unwrap();
            let c = line(r).chars().position(|c| c == '[').unwrap();
            let cur = wp.theme.normal.reverse();
            for k in c..c + 8 {
                let cell = g.get(k, r).unwrap();
                assert_eq!((cell.fg, cell.bg), (cur.fg, cur.bg), "column {k}");
            }
            let after = g.get(c + 8, r).unwrap();
            assert_ne!((after.fg, after.bg), (cur.fg, cur.bg));
            // a character without a number in the sets
            assert!(row_with(&reveal("xĀyḤz", 3), "xĀy[Ḥ:U,1E24]z").is_some());
            // next to it, nothing is expanded
            assert!(row_with(&reveal("xĀyḤz", 2), "xĀyḤz").is_some());
            assert!(row_with(&reveal("xĀyḤz", 0), "xĀyḤz").is_some());
            // right-to-left letters and lone combining marks do not upset it
            assert!(row_with(&reveal("aשׁb", 1), "[ש:").is_some());
            assert!(row_with(&reveal("a\u{301}b", 1), "[\u{25CC}\u{301}:").is_some());
        }
        crate::dlg::set(false);
    }

    #[test]
    fn a_long_line_wraps_with_the_expansion() {
        // the expansion is wider than the character: the row wraps before it
        // (codes make the Reveal Codes line wider than the text line: 3 × 12 + 40 = 76)
        let mut wp = reveal("", 0);
        let mut els = Vec::new();
        for _ in 0..3 {
            els.push(El::Code(Code::AttrOn(Attr::Bold)));
            els.push(El::Code(Code::AttrOff(Attr::Bold)));
        }
        els.extend("a".repeat(40).chars().map(El::Ch));
        els.extend("Ābc".chars().map(El::Ch));
        wp.ed().doc.els = els;
        wp.ed().cursor = 46;
        wp.ed().relayout();
        let row = row_with(&wp, "[Ā:1,92]bc").expect("expanded");
        assert!(row.starts_with("[Ā:1,92]bc"), "{row}");
        let first = row_with(&wp, "[BOLD][bold]").expect("codes");
        assert!(first.contains(&"a".repeat(40)) && !first.contains('Ā'), "{first}");
    }

    #[test]
    fn notes_have_it_too() {
        let mut wp = Wp::new(80, 25);
        let els: Vec<El> = "nĀ".chars().map(El::Ch).collect();
        crate::subedit::open(&mut wp, "Footnote", els, true, |_, _| {});
        wp.ed().cursor = 1;
        wp.ed().relayout();
        assert!(row_with(&wp, "n[Ā:1,92]").is_some());
    }
}

/// A double-click on a code in Reveal Codes (`Wp::edit_code_at`).
#[cfg(test)]
mod edit_code_tests {
    use crate::doc::*;
    use crate::fmt::{Adv, Border, Fmt, LineNum, Paper, Spacing};
    use crate::gfx::{BoxKind, BoxOpts, GBox, GLine};
    use crate::keys::{Func, Input};
    use crate::ui::{ScreenKind, Wp};

    /// What a double-click on a code leads to.
    #[derive(Debug, PartialEq)]
    enum Want {
        /// A screen that shows this text: the name of the setting.
        Shows(&'static str),
        /// The editing screen of the text or codes inside the code.
        Editor,
        /// The message that the code has no screen.
        Message,
    }
    use Want::*;

    /// Every code and what sets it (no wildcard: a new code needs a line).
    fn want(c: &Code, boxes: bool) -> Want {
        match c {
            Code::Note { .. } | Code::HeadFoot { .. } => Editor,
            Code::Comment(_) => Shows("Comment"),
            Code::AttrOn(_) | Code::AttrOff(_) | Code::Font(_) => Shows("Appearance"),
            Code::LRMargin { .. } => Shows("Margins"),
            Code::LineSpacing(_) => Shows("Line Spacing"),
            Code::Just(_) => Shows("Justification"),
            Code::TabSet(_) => Shows("Tab Set"),
            Code::Hyphenation(_) => Shows("Hyphenation"),
            Code::WidowOrphan(_) => Shows("Widow/Orphan Protect"),
            Code::TBMargin { .. } => Shows("Margins"),
            Code::CenterPage => Shows("Center Page"),
            Code::PageNumber(_) | Code::PageNumberPos(_) => Shows("Page Numbering"),
            Code::Suppress(_) => Shows("Suppress"),
            Code::Fmt(f) => match f {
                Fmt::HZone { .. } => Shows("Hyphenation Zone"),
                Fmt::LnHeight(_) => Shows("Line Height"),
                Fmt::LnNum(_) => Shows("Line Numbering"),
                Fmt::Force { .. } => Shows("Force"),
                Fmt::PgNumRoman(_) | Fmt::PgNumStyle(_) | Fmt::InsertPgNum(_) => Shows("Page Numbering"),
                Fmt::Paper(_) => Shows("Paper Size"),
                Fmt::Subdivide(_) => Shows("Subdivide Page"),
                Fmt::PgNum { .. } => Shows("Page Numbering"),
                Fmt::CenterPages(_) => Shows("Center Page"),
                Fmt::HfSep { .. } => Shows("Space Below Header"),
                Fmt::Duplex(_) => Shows("Double-sided Printing"),
                Fmt::CndlEop(_) => Shows("Conditional End of Page"),
                Fmt::DecAlign { .. } => Shows("Decimal/Align Character"),
                Fmt::Lang(_) => Shows("Language"),
                // (Edit Overstrike for this one: the prompt of 5.1, the box of 6.x)
                Fmt::Ovrstk(_) => Shows(if boxes { "Edit Overstrike" } else { "[Ovrstk] a`" }),
                Fmt::Undrln { .. } => Shows("Underline"),
                Fmt::Adv(..) => Shows("Advance"),
                Fmt::Kern(_) => Shows("Kerning"),
                Fmt::NumForm { .. } => Shows("Number Form"),
                Fmt::PtrCmnd(_) => Shows("Printer Command"),
                Fmt::WrdLtr { .. } => Shows("Word Spacing"),
                Fmt::JustLim { .. } => Shows("Justification Limits"),
                Fmt::LeadingAdj { .. } => Shows("Leading Adjustment"),
                Fmt::Bline(_) => Shows("Baseline Placement"),
                Fmt::BrdrOpt(_) => Shows("Border Options"),
                Fmt::ParaBorder(_) => Shows("Paragraph Border"),
                Fmt::PageBorder(_) => Shows("Page Border"),
                Fmt::ColBorder(_) => Shows("Column Border"),
                Fmt::DropCap { .. } | Fmt::DropCapOpt(_) => Shows("Drop Cap"),
                Fmt::ParaLeft(_) | Fmt::ParaRight(_) | Fmt::FirstIndent(_) | Fmt::ParaSpacing(_) => Shows("First Line Indent"),
                Fmt::EndCenter => Shows("End Centering/Alignment"),
                Fmt::DotLeader { .. } => Shows("Leader Character"),
                Fmt::Color(..) => Shows("Print Color"),
                Fmt::Binding(_) => Shows("Binding Offset"),
                Fmt::NoteNum { end: false, .. } => Shows("Footnote"),
                Fmt::NoteNum { end: true, .. } => Shows("Endnote"),
                Fmt::NoteOpt(o) => Shows(if o.end { "Endnote Options" } else { "Footnote Options" }),
                Fmt::EndPlace => Shows("Restart endnote numbering?"),
                Fmt::BarCode(_) => Shows("POSTNET Bar Code"),
                Fmt::Counter { .. } => Shows("Counters"),
                Fmt::FileName { .. } => Shows("Insert Filename"),
                Fmt::Delay(..) => Editor,
                Fmt::CancelHyph | Fmt::BlockPro(_) | Fmt::HardTab(_) | Fmt::DecTab | Fmt::ISRt | Fmt::Nop => Message,
            },
            Code::TblDef { .. }
            | Code::Row
            | Code::Cell
            | Code::Join { .. }
            | Code::TblOpt(_)
            | Code::CellFmt(_)
            | Code::NumType { .. }
            | Code::CellOpt(_) | Code::TblX(_)
            | Code::NumVal { .. }
            | Code::Formula(_)
            | Code::TblName { .. }
            | Code::TblOff => Shows(if boxes { "Table Edit" } else { "Ctrl-Arrows Column Widths" }),
            Code::FltCell(_) | Code::FltCellEnd => Shows("Floating cell formula"),
            Code::HRt
            | Code::HPg
            | Code::Tab
            | Code::Indent
            | Code::DblIndent
            | Code::MarRel
            | Code::Center
            | Code::CenterDot
            | Code::FlushRight
            | Code::FlushRightDot
            | Code::HardSpace
            | Code::HardHyphen
            | Code::SoftHyphen
            | Code::DateCode(_)
            | Code::ColDef { .. }
            | Code::ColOn
            | Code::ColOff
            | Code::RevOn { .. }
            | Code::RevOff { .. }
            | Code::Merge(_)
            | Code::MathDef(_)
            | Code::Math(_)
            | Code::MathOp(_)
            | Code::SsLink { .. }
            | Code::SsLinkEnd
            | Code::Link(_)
            | Code::LinkEnd
            | Code::Bookmark(_)
            | Code::StyleOn(_)
            | Code::StyleOff(_)
            | Code::OpenStyle(_)
            | Code::ParNum(_)
            | Code::ParNumDef(_)
            | Code::Outline(_)
            | Code::GBox(_)
            | Code::BoxOpt(_)
            | Code::BoxNewNum(..)
            | Code::BoxNum
            | Code::GLine(_)
            | Code::Unknown { .. }
            | Code::Mark(_) => Message,
        }
    }

    fn samples() -> Vec<Code> {
        let s = String::new;
        let mut v = vec![
            Code::HRt,
            Code::HPg,
            Code::Tab,
            Code::Indent,
            Code::DblIndent,
            Code::MarRel,
            Code::Center,
            Code::CenterDot,
            Code::FlushRight,
            Code::FlushRightDot,
            Code::HardSpace,
            Code::HardHyphen,
            Code::SoftHyphen,
            Code::AttrOn(Attr::Bold),
            Code::AttrOff(Attr::Bold),
            Code::Font(FontSpec::default_font()),
            Code::LRMargin { left: 1200, right: 1200 },
            Code::TBMargin { top: 1200, bottom: 1200 },
            Code::LineSpacing(200),
            Code::Just(Justify::Center),
            Code::TabSet(TabSet::default_tabs()),
            Code::CenterPage,
            Code::Comment("c".into()),
            Code::DateCode("3 1, 4".into()),
            Code::Hyphenation(true),
            Code::WidowOrphan(true),
            Code::PageNumber(3),
            Code::PageNumberPos(1),
            Code::Suppress(1),
            Code::Note { kind: NoteKind::Foot, els: vec![] },
            Code::Note { kind: NoteKind::End, els: vec![] },
            Code::HeadFoot { which: 0, occ: Occurrence::Every, els: vec![] },
            Code::HeadFoot { which: 2, occ: Occurrence::Every, els: vec![] },
            Code::HeadFoot { which: 4, occ: Occurrence::Every, els: vec![] },
            Code::TblDef { cols: vec![] },
            Code::Row,
            Code::Cell,
            Code::Join { cols: 1, rows: 1 },
            Code::TblOpt(TblOpt::default()),
            Code::CellFmt(CellFmt::default()),
            Code::NumType { scope: NumScope::Cell, fmt: CellNum::default() },
            Code::CellOpt(CellOpt::default()),
            Code::TblX(crate::tables::tblx::TblX::Row(Default::default())),
            Code::NumVal { val: "1".into(), shown: "1".into() },
            Code::TblOff,
            Code::ColDef { kind: ColKind::Newspaper, cols: vec![] },
            Code::ColOn,
            Code::ColOff,
            Code::RevOn { del: false, author: s(), date: s() },
            Code::RevOff { del: false },
            Code::Merge("{END RECORD}".into()),
            Code::MathDef(vec![]),
            Code::Math(true),
            Code::MathOp('+'),
            Code::Formula("1+1".into()),
            Code::TblName { name: "n".into(), cols: 1, rows: 1 },
            Code::FltCell("1+1".into()),
            Code::FltCellEnd,
            Code::SsLink { file: s(), range: s(), table: false },
            Code::SsLinkEnd,
            Code::Link("https://example.org".into()),
            Code::LinkEnd,
            Code::Bookmark("b".into()),
            Code::StyleOn("s".into()),
            Code::StyleOff("s".into()),
            Code::OpenStyle("s".into()),
            Code::ParNum(None),
            Code::ParNumDef(ParNumDef { levels: vec![], enter_inserts: false, auto_adjust: false, outline_style: s() }),
            Code::Outline(true),
            Code::GBox(Box::new(GBox::new(BoxKind::Figure))),
            Code::BoxOpt(Box::new(BoxOpts::default_for(BoxKind::Figure))),
            Code::BoxNewNum(BoxKind::Figure, 1),
            Code::BoxNum,
            Code::GLine(GLine::new(false, 1200)),
            Code::Unknown { name: "x".into(), data: vec![] },
            Code::Mark(Mark::EndDef),
        ];
        let fmts = vec![
            Fmt::HZone { left: 10, right: 4 },
            Fmt::CancelHyph,
            Fmt::LnHeight(None),
            Fmt::LnNum(Some(LineNum::default())),
            Fmt::JustLim { compress: 60, expand: 400 },
            Fmt::Force { odd: true },
            Fmt::PgNumRoman(1),
            Fmt::PgNumStyle("Page ^B".into()),
            Fmt::InsertPgNum("^B".into()),
            Fmt::Paper(Paper { w: 10200, h: 13200, ty: "Standard".into(), labels: None }),
            Fmt::BlockPro(true),
            Fmt::CndlEop(3),
            Fmt::Adv(Adv::Up, 600),
            Fmt::DecAlign { dec: ',', thou: '.' },
            Fmt::Lang("DE".into()),
            Fmt::Ovrstk("a`".into()),
            Fmt::Kern(true),
            Fmt::NumForm { figures: 2, width: 0 },
            Fmt::PtrCmnd("x".into()),
            Fmt::WrdLtr { word: Spacing::Normal, letter: Spacing::Normal },
            Fmt::Bline(true),
            Fmt::LeadingAdj { primary: 0, secondary: 0 },
            Fmt::Undrln { spaces: true, tabs: true },
            Fmt::BrdrOpt(vec![]),
            Fmt::ParaBorder(Some(Border::default())),
            Fmt::PageBorder(Some(Border::default())),
            Fmt::ColBorder(Some(Default::default())),
            Fmt::HardTab(TabKind::Left),
            Fmt::DecTab,
            Fmt::ISRt,
            Fmt::DropCap { lines: 3, margin: false },
            Fmt::Subdivide(Some((2, 1))),
            Fmt::Delay(1, vec![El::Code(Code::LineSpacing(200))]),
            Fmt::Duplex(1),
            Fmt::Binding(600),
            Fmt::Color(255, 0, 0),
            Fmt::NoteNum { end: false, n: 3 },
            Fmt::NoteNum { end: true, n: 3 },
            Fmt::NoteOpt(Box::new(crate::notes::NoteOpts::new(false))),
            Fmt::NoteOpt(Box::new(crate::notes::NoteOpts::new(true))),
            Fmt::EndPlace,
            Fmt::ParaLeft(600),
            Fmt::ParaRight(300),
            Fmt::FirstIndent(360),
            Fmt::ParaSpacing(150),
            Fmt::EndCenter,
            Fmt::DotLeader { ch: '-', spaces: 1 },
            Fmt::BarCode("12345".into()),
            Fmt::Counter { name: "Figure Box".into(), level: 1, op: crate::counters::CountOp::Inc },
            Fmt::FileName { path: true },
            Fmt::Nop,
        ];
        v.extend(fmts.into_iter().map(Code::Fmt));
        v
    }

    /// The other forms of the codes that have several names: every
    /// attribute, justification, header and footer, kind of box, page
    /// number and counter code, tab and advance.
    fn more() -> Vec<Code> {
        use crate::counters::CountOp;
        use crate::fmt::{NumMethod, NumOp};
        let mut v: Vec<Code> = Attr::ALL.iter().flat_map(|a| [Code::AttrOn(*a), Code::AttrOff(*a)]).collect();
        v.extend([Justify::Left, Justify::Center, Justify::Right, Justify::Full, Justify::FullAll].map(Code::Just));
        v.extend((0..6).map(|which| Code::HeadFoot { which, occ: Occurrence::Odd, els: vec![] }));
        v.push(Code::HeadFoot { which: 0, occ: Occurrence::Even, els: vec![] });
        v.push(Code::HeadFoot { which: 0, occ: Occurrence::Discontinue, els: vec![] });
        v.extend([Code::Hyphenation(false), Code::WidowOrphan(false), Code::Math(false), Code::Outline(false)]);
        v.extend([BoxKind::Figure, BoxKind::Table, BoxKind::Text, BoxKind::User, BoxKind::Equation].map(|k| Code::GBox(Box::new(GBox::new(k)))));
        v.push(Code::GLine(GLine::new(true, 1200)));
        let mut f = vec![];
        for which in 0..4 {
            f.extend([NumOp::Set(2), NumOp::Method(NumMethod::UpperRoman), NumOp::Inc, NumOp::Dec, NumOp::Disp].map(|op| Fmt::PgNum { which, op }));
        }
        f.extend([CountOp::Set(2), CountOp::Inc, CountOp::Dec, CountOp::Disp, CountOp::Method(1)].map(|op| Fmt::Counter { name: "Figure Box".into(), level: 1, op }));
        f.extend([TabKind::Left, TabKind::Center, TabKind::Right, TabKind::Decimal].map(Fmt::HardTab));
        f.extend([Adv::Up, Adv::Down, Adv::ToLine, Adv::Left, Adv::Right, Adv::ToPos].map(|a| Fmt::Adv(a, 600)));
        f.extend([Fmt::CenterPages(true), Fmt::CenterPages(false), Fmt::HfSep { footer: false, dist: 300 }, Fmt::HfSep { footer: true, dist: 300 }, Fmt::DropCapOpt(Default::default()), Fmt::FileName { path: false }]);
        f.extend([Fmt::Kern(false), Fmt::Bline(false), Fmt::BlockPro(false), Fmt::ParaBorder(None), Fmt::PageBorder(None), Fmt::ColBorder(None), Fmt::Subdivide(None), Fmt::Duplex(0)]);
        // an overstrike with attribute codes inside, as 5.1 writes it
        f.push(Fmt::Ovrstk(crate::ovrstk::parse("[SUBSCPT][BOLD].[bold][subscpt]H")));
        v.extend(f.into_iter().map(Code::Fmt));
        v
    }

    /// The Reveal Codes name of one sample of every code, as frozen in
    /// `reveal_names.txt` (a renamed code is noticed: `BSW_DUMP_NAMES=1`
    /// writes the names as they are now to test-out/fu/names.txt).
    #[test]
    fn every_code_has_its_frozen_name() {
        let got: Vec<String> = samples().iter().chain(&more()).map(super::code_text).collect();
        if std::env::var("BSW_DUMP_NAMES").is_ok() {
            std::fs::write("test-out/fu/names.txt", got.join("\n") + "\n").unwrap();
        }
        let frozen: Vec<&str> = include_str!("reveal_names.txt").lines().collect();
        let bad: Vec<String> = got.iter().zip(&frozen).filter(|(g, f)| g != f).map(|(g, f)| format!("{g}  (frozen: {f})")).collect();
        assert!(bad.is_empty(), "{}", bad.join("\n"));
        assert_eq!(got.len(), frozen.len(), "a code was added or taken away");
    }

    /// The manual's page lists every one of those names (up to its value).
    #[test]
    fn the_manual_lists_every_code_name() {
        let page = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/manual/Reveal-Codes.md");
        let Ok(page) = std::fs::read_to_string(page) else { return };
        let page = page.replace("\\[", "[").replace("\\]", "]").replace("\\|", "|");
        let mut missing = Vec::new();
        for name in include_str!("reveal_names.txt").lines() {
            // `[Ln Spacing:2]` is known by `[Ln Spacing`, `[HRt]` by `[HRt]`
            let key: String = match name.find([':', ';']) {
                Some(k) => name[..k].to_string(),
                None => name.to_string(),
            };
            // (`[x]` is the sample of a code of another program: it shows the name it came with)
            if key != "[x]" && !page.contains(&key) && !missing.contains(&key) {
                missing.push(key);
            }
        }
        assert!(missing.is_empty(), "Reveal-Codes.md does not name:\n{}", missing.join("\n"));
    }

    fn screen(wp: &Wp) -> String {
        let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim_end().to_string() + "\n").collect()
    }

    /// A document with the code in it, and where it is.
    fn doc_with(code: &Code) -> (Wp, usize) {
        let mut wp = Wp::new(80, 25);
        let table = want(code, true) == Shows("Table Edit");
        if table {
            // Alt-F7, 2 Tables, 1 Create: 3 columns, 1 row
            wp.input(Input::Func(Func::ColumnsTable));
            for c in ['2', '1'] {
                wp.input(Input::Char(c));
            }
            wp.input(Input::Func(Func::Enter));
            wp.input(Input::Func(Func::Enter));
            while wp.has_screens() {
                wp.input(Input::Func(Func::Exit));
            }
            let els = &mut wp.ed().doc.els;
            let own = els.iter().position(|e| matches!(e, El::Code(c) if std::mem::discriminant(c) == std::mem::discriminant(code)));
            let i = match own {
                Some(i) if matches!(code, Code::TblDef { .. } | Code::Row | Code::Cell | Code::TblOff) => i,
                _ => {
                    let cell = els.iter().position(|e| matches!(e, El::Code(Code::Cell))).expect("a table");
                    els.insert(cell + 1, El::Code(code.clone()));
                    cell + 1
                }
            };
            wp.ed().relayout();
            return (wp, i);
        }
        let els = match code {
            Code::FltCell(_) => vec![El::Code(code.clone()), El::Ch('2'), El::Code(Code::FltCellEnd)],
            Code::FltCellEnd => vec![El::Code(Code::FltCell("1+1".into())), El::Ch('2'), El::Code(code.clone())],
            _ => vec![El::Code(code.clone()), El::Ch('x')],
        };
        let i = usize::from(matches!(code, Code::FltCellEnd)) * 2;
        wp.ed().doc.els = els;
        wp.ed().relayout();
        (wp, i)
    }

    #[test]
    fn a_double_click_on_a_code_opens_the_screen_that_sets_it() {
        let mut bad = Vec::new();
        for boxes in [false, true] {
            crate::dlg::set(boxes);
            for code in samples() {
                let (mut wp, i) = doc_with(&code);
                wp.message = None;
                wp.edit_code_at(i);
                let name = super::code_text(&code);
                let s = screen(&wp);
                let top = wp.screens.last().map(|x| x.kind());
                let ok = match want(&code, boxes) {
                    Shows(t) => wp.has_screens() && s.contains(t),
                    Editor => top == Some(ScreenKind::SubEdit) && s.contains(if boxes { "Press F7 when done" } else { "Press Exit when done" }),
                    Message => !wp.has_screens() && wp.message.as_deref().is_some_and(|m| m.starts_with("This code has no dialog")),
                };
                if !ok {
                    bad.push(format!("{name} ({}): wanted {:?}, message {:?}\n{s}", if boxes { "6.2" } else { "5.1" }, want(&code, boxes), wp.message));
                }
            }
        }
        crate::dlg::set(false);
        assert!(bad.is_empty(), "{} wrong:\n{}", bad.len(), bad.join("\n"));
    }

    /// The codes that wait in a [Delay] are edited in place.
    #[test]
    fn delay_codes_are_edited_in_the_code() {
        let (mut wp, i) = doc_with(&Code::Fmt(Fmt::Delay(2, vec![El::Code(Code::LineSpacing(200))])));
        wp.edit_code_at(i);
        assert_eq!(wp.ed_ref().doc.els, vec![El::Code(Code::LineSpacing(200))]);
        wp.ed().insert_code(Code::Just(Justify::Center));
        wp.ed().insert_char('x');
        wp.input(Input::Func(Func::Exit));
        assert!(!wp.has_screens());
        let want = Fmt::Delay(2, vec![El::Code(Code::LineSpacing(200)), El::Code(Code::Just(Justify::Center))]);
        assert_eq!(wp.ed_ref().doc.els[i], El::Code(Code::Fmt(want)));
    }
}
