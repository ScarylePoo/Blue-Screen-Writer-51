//! Lossless text serialisation of a document's code stream.
//!
//! Stored inside our .docx files (as a private part) so that reopening a
//! file we saved gives back *exactly* the same codes, while Word and other
//! programs read the normal document.xml.  Also used for backups.

use crate::doc::*;

pub(crate) fn esc(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '|' => o.push_str("\\p"),
            c => o.push(c),
        }
    }
    o
}

pub(crate) fn unesc(s: &str) -> String {
    let mut o = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => o.push('\n'),
                Some('p') => o.push('|'),
                Some(x) => o.push(x),
                None => {}
            }
        } else {
            o.push(c);
        }
    }
    o
}

fn attr_idx(a: Attr) -> usize {
    a as usize
}

fn kind_code(k: TabKind) -> char {
    match k {
        TabKind::Left => 'L',
        TabKind::Center => 'C',
        TabKind::Right => 'R',
        TabKind::Decimal => 'D',
    }
}

fn just_code(j: Justify) -> &'static str {
    match j {
        Justify::Left => "L",
        Justify::Center => "C",
        Justify::Right => "R",
        Justify::Full => "F",
        Justify::FullAll => "A",
    }
}

fn parse_just(s: &str) -> Justify {
    match s {
        "L" => Justify::Left,
        "C" => Justify::Center,
        "R" => Justify::Right,
        "A" => Justify::FullAll,
        _ => Justify::Full,
    }
}

fn tabs_str(t: &TabSet) -> String {
    let mut s = String::from(if t.relative { "r" } else { "a" });
    for st in &t.stops {
        s.push_str(&format!(",{}{}{}", st.pos, kind_code(st.kind), if st.dot_leader { "." } else { "" }));
    }
    s
}

fn parse_tabs(s: &str) -> TabSet {
    let mut parts = s.split(',');
    let relative = parts.next() == Some("r");
    let mut stops = Vec::new();
    for p in parts {
        let dot = p.ends_with('.');
        let p = p.trim_end_matches('.');
        if p.is_empty() {
            continue;
        }
        let (num, k) = p.split_at(p.char_indices().next_back().map_or(0, |(at, _)| at));
        let kind = match k {
            "C" => TabKind::Center,
            "R" => TabKind::Right,
            "D" => TabKind::Decimal,
            _ => TabKind::Left,
        };
        if let Ok(pos) = num.parse() {
            stops.push(TabStop { pos, kind, dot_leader: dot });
        }
    }
    TabSet { stops, relative }
}

pub fn code_to_str(c: &Code) -> String {
    match c {
        Code::HRt => "HRt".into(),
        Code::HPg => "HPg".into(),
        Code::Tab => "Tab".into(),
        Code::Indent => "Ind".into(),
        Code::DblIndent => "DInd".into(),
        Code::MarRel => "MRel".into(),
        Code::Center => "Ctr".into(),
        // (an earlier version reads it as [Center])
        Code::CenterDot => "Ctr|D".into(),
        Code::FlushRight => "FlR".into(),
        Code::HardSpace => "HSp".into(),
        Code::HardHyphen => "HHy".into(),
        Code::SoftHyphen => "SHy".into(),
        Code::AttrOn(a) => format!("A+{}", attr_idx(*a)),
        Code::AttrOff(a) => format!("A-{}", attr_idx(*a)),
        Code::Font(f) => format!("Font|{}|{}", esc(&f.name), f.size_cpt),
        Code::LRMargin { left, right } => format!("LR|{left}|{right}"),
        Code::TBMargin { top, bottom } => format!("TB|{top}|{bottom}"),
        Code::LineSpacing(s) => format!("LS|{s}"),
        Code::Just(j) => format!("J|{}", just_code(*j)),
        Code::TabSet(t) => format!("TS|{}", tabs_str(t)),
        Code::CenterPage => "CPg".into(),
        // (bold and the like behind the plain text, which 2.0.13 and older read)
        Code::Comment(s) => match crate::comments::plain(s) {
            t if t == *s => format!("Cmt|{}", esc(s)),
            t => format!("Cmt|{}|{}", esc(&t), esc(s)),
        },
        Code::DateCode(s) => format!("Date|{}", esc(s)),
        Code::Hyphenation(b) => format!("Hyph|{}", *b as u8),
        Code::WidowOrphan(b) => format!("WO|{}", *b as u8),
        Code::PageNumber(n) => format!("PgN|{n}"),
        Code::PageNumberPos(p) => format!("PgP|{p}"),
        Code::Suppress(p) => format!("Sup|{p}"),
        Code::Note { kind, els } => {
            format!("Note|{}|{}", if *kind == NoteKind::Foot { "F" } else { "E" }, esc(&els_to_string(els)))
        }
        Code::HeadFoot { which, occ, els } => {
            let o = match occ {
                Occurrence::Discontinue => 0,
                Occurrence::Every => 1,
                Occurrence::Odd => 2,
                Occurrence::Even => 3,
            };
            format!("HF|{which}|{o}|{}", esc(&els_to_string(els)))
        }
        Code::TblDef { cols } => format!("Tbl|{}", cols.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(",")),
        Code::Row => "Row".into(),
        Code::Join { cols, rows } => format!("Join|{cols}|{rows}"),
        // TblOpt|header rows|left|right|top|bottom|neg ()|position|offset|gray
        Code::TblOpt(o) => {
            let (pos, x) = match o.pos {
                TblPos::Left => ('L', 0),
                TblPos::Right => ('R', 0),
                TblPos::Center => ('C', 0),
                TblPos::Full => ('F', 0),
                TblPos::Set(x) => ('S', x),
            };
            // (the spacing in the scale of the earlier versions, `pad_to_old`)
            let pad = pad_to_old(o.pad);
            format!("TblOpt|{}|{}|{}|{}|{}|{}|{pos}|{x}|{}|{}", o.header_rows, pad[0], pad[1], pad[2], pad[3], o.neg_paren as u8, o.gray, o.no_auto_row as u8)
        }
        // CellFmt|left|right|top|bottom|shade — a line is `-` (not set)
        // or 0 None … 6 Extra Thick
        Code::CellFmt(f) => {
            let side = |k: usize| f.lines[k].map(|s| (s as u8).to_string()).unwrap_or_else(|| "-".into());
            format!("CellFmt|{}|{}|{}|{}|{}", side(0), side(1), side(2), side(3), f.shade as u8)
        }
        // NumT|scope|type|digits|commas|round|negative|symbol on|symbol at
        // the left|which symbol|which date format
        Code::NumType { scope, fmt: f } => {
            format!("NumT|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}", *scope as u8, f.kind as u8, f.digits, f.commas as u8, f.round as u8, f.neg as u8, f.cur_on as u8, f.cur_align as u8, f.currency, f.date)
        }
        Code::CellOpt(o) => format!("CellOpt|{}|{}|{}", o.lock as u8, o.ignore as u8, o.valign as u8),
        Code::TblX(crate::tables::tblx::TblX::Row(r)) => crate::tables::tblx::to_stream(&crate::tables::tblx::TblX::Row(row_to_old(*r))),
        Code::TblX(x) => crate::tables::tblx::to_stream(x),
        Code::NumVal { val, shown } => format!("NumV|{}|{}", esc(val), esc(shown)),
        Code::RevOn { del, author, date } => format!("Rev|{}|{}|{}", *del as u8, esc(author), esc(date)),
        Code::RevOff { del } => format!("RevOff|{}", *del as u8),
        Code::Cell => "Cell".into(),
        Code::TblOff => "TblOff".into(),
        Code::ColDef { kind, cols } => {
            let k = match kind {
                ColKind::Newspaper => "N",
                ColKind::Balanced => "E",
                ColKind::Parallel => "P",
                ColKind::ParallelProtect => "B",
            };
            format!("ColDef|{k}|{}", cols.iter().map(|(l, r)| format!("{l},{r}")).collect::<Vec<_>>().join(";"))
        }
        Code::ColOn => "ColOn".into(),
        Code::ColOff => "ColOff".into(),
        Code::Merge(n) => format!("Mrg|{}", esc(n)),
        Code::MathDef(cols) => {
            let v: Vec<String> = cols.iter().map(|c| format!("{}:{}:{}:{}", c.kind, c.paren as u8, c.digits, c.formula.replace('\\', "").replace(';', ""))).collect();
            format!("MDef|{}", esc(&v.join(";")))
        }
        Code::Math(on) => format!("Math|{}", *on as u8),
        Code::MathOp(c) => format!("MOp|{}", esc(&c.to_string())),
        Code::Formula(f) => format!("Fml|{}", esc(f)),
        Code::TblName { name, cols, rows } => format!("TblNm|{}|{cols}|{rows}", esc(name)),
        Code::FltCell(f) => format!("Flt|{}", esc(f)),
        Code::FltCellEnd => "FltE".into(),
        Code::SsLink { file, range, table } => format!("Link|{}|{}|{}", esc(file), esc(range), *table as u8),
        Code::SsLinkEnd => "LinkEnd".into(),
        Code::Link(u) => format!("Lnk|{}", esc(u)),
        Code::LinkEnd => "LnkE".into(),
        Code::Bookmark(n) => format!("Bmk|{}", esc(n)),
        Code::StyleOn(n) => format!("StOn|{}", esc(n)),
        Code::StyleOff(n) => format!("StOff|{}", esc(n)),
        Code::OpenStyle(n) => format!("StOpen|{}", esc(n)),
        Code::ParNum(l) => format!("PN|{}", l.unwrap_or(0)),
        Code::ParNumDef(d) => format!("PND|{}", esc(&crate::styles::def_to_str(d))),
        Code::Outline(on) => format!("Outl|{}", *on as u8),
        Code::Fmt(f) => format!("F|{}", f.to_stream()),
        Code::GBox(_) | Code::BoxOpt(_) | Code::BoxNewNum(..) | Code::BoxNum | Code::GLine(_) => crate::gfx::to_stream(c).unwrap_or_default(),
        Code::Unknown { name, data } => {
            let hex: String = data.iter().map(|b| format!("{b:02x}")).collect();
            format!("Unk|{}|{}", esc(name), hex)
        }
        Code::FlushRightDot => "FlRD".into(),
        Code::Mark(m) => mark_to_str(m),
    }
}

fn mark_to_str(m: &Mark) -> String {
    let b = |x: bool| x as u8;
    match m {
        Mark::Begin { list, n } => format!("MkB|{}|{n}", b(*list)),
        Mark::End { list, n } => format!("MkE|{}|{n}", b(*list)),
        Mark::Index { heading, sub } => format!("MkIx|{}|{}", esc(heading), esc(sub)),
        Mark::ToA { section, short, full } => format!("MkToA|{section}|{}|{}", esc(short), esc(full)),
        Mark::DefToc { levels, wrap_last, styles } => {
            format!("MkDT|{levels}|{}|{}", b(*wrap_last), styles.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","))
        }
        Mark::DefList { n, style } => format!("MkDL|{n}|{style}"),
        Mark::DefIndex { style, concordance } => format!("MkDI|{style}|{}", esc(concordance)),
        Mark::DefToA { section, dots, underline, blank } => format!("MkDA|{section}|{}|{}|{}", b(*dots), b(*underline), b(*blank)),
        Mark::EndDef => "MkED".into(),
        Mark::Ref { name, kind, text } => format!("MkRef|{kind}|{}|{}", esc(name), esc(text)),
        Mark::Target { name } => format!("MkTgt|{}", esc(name)),
        Mark::Subdoc(f) => format!("MkSD|{}", esc(f)),
        Mark::SubdocStart(f) => format!("MkSDS|{}", esc(f)),
        Mark::SubdocEnd(f) => format!("MkSDE|{}", esc(f)),
    }
}


pub fn str_to_code(s: &str) -> Option<Code> {
    if let Some(rest) = s.strip_prefix("F|") {
        return crate::fmt::Fmt::from_stream(rest).map(Code::Fmt);
    }
    let parts: Vec<&str> = s.split('|').collect();
    let p = |i: usize| parts.get(i).copied().unwrap_or("");
    let num = |i: usize| p(i).parse::<i32>().unwrap_or(0);
    Some(match p(0) {
        "HRt" => Code::HRt,
        "HPg" => Code::HPg,
        "Tab" => Code::Tab,
        "Ind" => Code::Indent,
        "DInd" => Code::DblIndent,
        "MRel" => Code::MarRel,
        "Ctr" if p(1) == "D" => Code::CenterDot,
        "Ctr" => Code::Center,
        "FlR" => Code::FlushRight,
        "HSp" => Code::HardSpace,
        "HHy" => Code::HardHyphen,
        "SHy" => Code::SoftHyphen,
        "Font" => Code::Font(FontSpec { name: unesc(p(1)), size_cpt: p(2).parse().unwrap_or(1200) }),
        "LR" => Code::LRMargin { left: num(1), right: num(2) },
        "TB" => Code::TBMargin { top: num(1), bottom: num(2) },
        "LS" => Code::LineSpacing(p(1).parse().unwrap_or(100)),
        "J" => Code::Just(parse_just(p(1))),
        "TS" => Code::TabSet(parse_tabs(p(1))),
        "CPg" => Code::CenterPage,
        "Cmt" => Code::Comment(if p(2).is_empty() { crate::comments::plain(&unesc(p(1))) } else { crate::comments::tidy(&unesc(p(2))) }),
        "Date" => Code::DateCode(unesc(p(1))),
        "Hyph" => Code::Hyphenation(p(1) == "1"),
        "WO" => Code::WidowOrphan(p(1) == "1"),
        "PgN" => Code::PageNumber(p(1).parse().unwrap_or(1)),
        "PgP" => Code::PageNumberPos(p(1).parse().unwrap_or(0)),
        "Sup" => Code::Suppress(p(1).parse().unwrap_or(0)),
        "Note" => Code::Note {
            kind: if p(1) == "E" { NoteKind::End } else { NoteKind::Foot },
            els: string_to_els(&unesc(p(2))),
        },
        "HF" => Code::HeadFoot {
            which: p(1).parse().unwrap_or(0),
            occ: match p(2) {
                "0" => Occurrence::Discontinue,
                "2" => Occurrence::Odd,
                "3" => Occurrence::Even,
                _ => Occurrence::Every,
            },
            els: string_to_els(&unesc(p(3))),
        },
        "Tbl" => {
            // (a table has a column, also in a damaged file)
            let cols: Vec<i32> = p(1).split(',').filter_map(|x| x.parse().ok()).collect();
            Code::TblDef { cols: if cols.is_empty() { vec![7800] } else { cols } }
        }
        "Row" => Code::Row,
        "Join" => Code::Join { cols: p(1).parse().unwrap_or(1), rows: p(2).parse().unwrap_or(1) },
        "TblOpt" => {
            let d = TblOpt::default();
            // (in the scale of the earlier versions, `pad_from_old`; what
            // cannot be read is their default, as there)
            let pad = |k: usize| p(k + 2).parse::<i32>().unwrap_or(PAD_OLD[k]);
            Code::TblOpt(TblOpt {
                header_rows: p(1).parse().unwrap_or(0),
                pad: pad_from_old([pad(0), pad(1), pad(2), pad(3)]),
                neg_paren: p(6) == "1",
                pos: match p(7) {
                    "R" => TblPos::Right,
                    "C" => TblPos::Center,
                    "F" => TblPos::Full,
                    "S" => TblPos::Set(p(8).parse().unwrap_or(0)),
                    _ => TblPos::Left,
                },
                gray: p(9).parse::<u8>().map(|g| g.min(100)).unwrap_or(d.gray),
                no_auto_row: p(10) == "1",
            })
        }
        "CellFmt" => {
            let side = |k: usize| p(k + 1).parse::<usize>().ok().and_then(LineStyle::from_index);
            Code::CellFmt(CellFmt { lines: [side(0), side(1), side(2), side(3)], shade: p(5) == "1" })
        }
        "NumT" => {
            let n = |k: usize| p(k).parse::<u8>().unwrap_or(0);
            Code::NumType {
                scope: [NumScope::Cell, NumScope::Column, NumScope::Table][(n(1) as usize).min(2)],
                fmt: CellNum {
                    kind: NumKind::ALL[(n(2) as usize).min(9)],
                    digits: n(3).min(15),
                    commas: n(4) == 1,
                    round: n(5) == 1,
                    neg: [NegStyle::Minus, NegStyle::Paren, NegStyle::CrDr][(n(6) as usize).min(2)],
                    cur_on: n(7) == 1,
                    cur_align: n(8) == 1,
                    currency: n(9),
                    date: n(10),
                },
            }
        }
        "CellOpt" => Code::CellOpt(CellOpt { lock: p(1) == "1", ignore: p(2) == "1", valign: [VAlign::Top, VAlign::Center, VAlign::Bottom][p(3).parse::<usize>().unwrap_or(0).min(2)] }),
        "TblX" => Code::TblX(match crate::tables::tblx::from_stream(&parts[1..])? {
            crate::tables::tblx::TblX::Row(r) => crate::tables::tblx::TblX::Row(row_from_old(r)),
            x => x,
        }),
        "NumV" => Code::NumVal { val: unesc(p(1)), shown: unesc(p(2)) },
        "Rev" => Code::RevOn { del: p(1) == "1", author: unesc(p(2)), date: unesc(p(3)) },
        "RevOff" => Code::RevOff { del: p(1) == "1" },
        "Cell" => Code::Cell,
        "TblOff" => Code::TblOff,
        "FlRD" => Code::FlushRightDot,
        "MkB" | "MkE" => {
            let (list, n) = (p(1) == "1", p(2).parse().unwrap_or(1));
            Code::Mark(if p(0) == "MkB" { Mark::Begin { list, n } } else { Mark::End { list, n } })
        }
        "MkIx" => Code::Mark(Mark::Index { heading: unesc(p(1)), sub: unesc(p(2)) }),
        "MkToA" => Code::Mark(Mark::ToA { section: p(1).parse().unwrap_or(0), short: unesc(p(2)), full: unesc(p(3)) }),
        "MkDT" => {
            let mut styles = [4u8; 5];
            for (k, v) in p(3).split(',').enumerate().take(5) {
                styles[k] = v.parse().unwrap_or(4);
            }
            Code::Mark(Mark::DefToc { levels: p(1).parse().unwrap_or(1), wrap_last: p(2) == "1", styles })
        }
        "MkDL" => Code::Mark(Mark::DefList { n: p(1).parse().unwrap_or(1), style: p(2).parse().unwrap_or(4) }),
        "MkDI" => Code::Mark(Mark::DefIndex { style: p(1).parse().unwrap_or(1), concordance: unesc(p(2)) }),
        "MkDA" => Code::Mark(Mark::DefToA { section: p(1).parse().unwrap_or(1), dots: p(2) == "1", underline: p(3) == "1", blank: p(4) == "1" }),
        "MkED" => Code::Mark(Mark::EndDef),
        "MkRef" => Code::Mark(Mark::Ref { kind: p(1).parse().unwrap_or(0), name: unesc(p(2)), text: unesc(p(3)) }),
        "MkTgt" => Code::Mark(Mark::Target { name: unesc(p(1)) }),
        "MkSD" => Code::Mark(Mark::Subdoc(unesc(p(1)))),
        "MkSDS" => Code::Mark(Mark::SubdocStart(unesc(p(1)))),
        "MkSDE" => Code::Mark(Mark::SubdocEnd(unesc(p(1)))),
        "ColDef" => Code::ColDef {
            kind: match p(1) {
                "P" => ColKind::Parallel,
                "B" => ColKind::ParallelProtect,
                "E" => ColKind::Balanced,
                _ => ColKind::Newspaper,
            },
            cols: p(2)
                .split(';')
                .filter_map(|x| {
                    let (a, b) = x.split_once(',')?;
                    Some((a.parse().ok()?, b.parse().ok()?))
                })
                .collect(),
        },
        "ColOn" => Code::ColOn,
        "ColOff" => Code::ColOff,
        "Mrg" => Code::Merge(unesc(p(1))),
        "MDef" => Code::MathDef(
            unesc(p(1))
                .split(';')
                .filter(|x| !x.is_empty())
                .map(|c| {
                    let f: Vec<&str> = c.splitn(4, ':').collect();
                    MathCol {
                        kind: f.first().and_then(|x| x.parse().ok()).unwrap_or(2),
                        paren: f.get(1) == Some(&"1"),
                        digits: f.get(2).and_then(|x| x.parse().ok()).unwrap_or(2),
                        formula: f.get(3).unwrap_or(&"").to_string(),
                    }
                })
                .collect(),
        ),
        "Math" => Code::Math(p(1) == "1"),
        "MOp" => Code::MathOp(unesc(p(1)).chars().next().unwrap_or('+')),
        "Fml" => Code::Formula(unesc(p(1))),
        "TblNm" => Code::TblName { name: unesc(p(1)), cols: p(2).parse().unwrap_or(1), rows: p(3).parse().unwrap_or(1) },
        "Flt" => Code::FltCell(unesc(p(1))),
        "FltE" => Code::FltCellEnd,
        "Link" => Code::SsLink { file: unesc(p(1)), range: unesc(p(2)), table: p(3) == "1" },
        "LinkEnd" => Code::SsLinkEnd,
        "Lnk" => Code::Link(unesc(p(1))),
        "LnkE" => Code::LinkEnd,
        "Bmk" => Code::Bookmark(unesc(p(1))),
        "StOn" => Code::StyleOn(unesc(p(1))),
        "StOff" => Code::StyleOff(unesc(p(1))),
        "StOpen" => Code::OpenStyle(unesc(p(1))),
        "PN" => Code::ParNum(p(1).parse::<u8>().ok().filter(|l| *l > 0)),
        "PND" => Code::ParNumDef(crate::styles::str_to_def(&unesc(p(1)))),
        "Outl" => Code::Outline(p(1) == "1"),
        "Unk" => {
            let hex = p(2);
            // (a damaged file may have anything here, `é` too)
            let data = (0..hex.len() / 2).filter_map(|i| u8::from_str_radix(hex.get(i * 2..i * 2 + 2)?, 16).ok()).collect();
            Code::Unknown { name: unesc(p(1)), data }
        }
        "GBox" | "BOpt" | "BNum" | "BoxNum" | "GLine" => crate::gfx::from_stream(&parts)?,
        x if x.starts_with("A+") || x.starts_with("A-") => {
            let i: usize = x[2..].parse().ok()?;
            let a = *Attr::ALL.get(i)?;
            if x.starts_with("A+") { Code::AttrOn(a) } else { Code::AttrOff(a) }
        }
        _ => return None,
    })
}

/// A style definition as one `#style|…` header line (without the prefix).
pub fn style_to_str(s: &StyleDef) -> String {
    let kind = match s.kind {
        StyleKind::Paired => "P",
        StyleKind::Open => "O",
        StyleKind::Outline => "L",
        StyleKind::Paragraph => "G",
        StyleKind::Character => "C",
    };
    let enter = match s.enter {
        EnterAction::HRt => "H",
        EnterAction::Off => "F",
        EnterAction::OffOn => "B",
    };
    let more = if s.based.is_empty() && s.link.is_empty() { String::new() } else { format!("|{}|{}", esc(&s.based), esc(&s.link)) };
    format!("{}|{kind}|{enter}|{}|{}|{}{more}", esc(&s.name), esc(&s.description), esc(&els_to_string(&s.on)), esc(&els_to_string(&s.off)))
}

pub fn str_to_style(line: &str) -> Option<StyleDef> {
    let p: Vec<&str> = line.split('|').collect();
    if p.len() < 6 {
        return None;
    }
    Some(StyleDef {
        name: unesc(p[0]),
        kind: match p[1] {
            "O" => StyleKind::Open,
            "L" => StyleKind::Outline,
            "G" => StyleKind::Paragraph,
            "C" => StyleKind::Character,
            _ => StyleKind::Paired,
        },
        enter: match p[2] {
            "F" => EnterAction::Off,
            "B" => EnterAction::OffOn,
            _ => EnterAction::HRt,
        },
        description: unesc(p[3]),
        on: string_to_els(&unesc(p[4])),
        off: string_to_els(&unesc(p[5])),
        based: p.get(6).map(|x| unesc(x)).unwrap_or_default(),
        link: p.get(7).map(|x| unesc(x)).unwrap_or_default(),
    })
}

/// Nested element lists (note/header text) as one escaped string:
/// the same `t…`/`k…` records joined with newlines.
pub(crate) fn els_to_string(els: &[El]) -> String {
    let mut d = Document::new();
    d.els = els.to_vec();
    let s = write(&d);
    s.lines().filter(|l| !l.starts_with('#')).collect::<Vec<_>>().join("\n")
}

/// (a text inside a code: read as it is; the document it belongs to is
/// made to fit its styles once, as a whole, `read`)
pub(crate) fn string_to_els(s: &str) -> Vec<El> {
    let full = format!("#WPSTREAM 1\n{s}");
    read_raw(&full).map(|d| d.0.els).unwrap_or_default()
}

/// Serialise: one record per line. `t<text>` for runs of characters,
/// `k<code>` for codes. Header lines start with `#`.
pub fn write(doc: &Document) -> String {
    let mut out = String::from("#WPSTREAM 1\n");
    let i = &doc.init;
    out.push_str(&format!(
        "#init|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}\n",
        i.page_width,
        i.page_height,
        i.left,
        i.right,
        i.top,
        i.bottom,
        esc(&i.font.name),
        i.font.size_cpt,
        tabs_str(&i.tabs),
        just_code(i.justify),
        i.line_spacing
    ));
    for e in &doc.initial_codes {
        if let El::Code(c) = e {
            out.push_str(&format!("#ic{}\n", code_to_str(c)));
        }
    }
    if !doc.id.is_empty() {
        out.push_str(&format!("#id|{}\n", doc.id));
    }
    if doc.track {
        out.push_str("#track\n");
    }
    for st in &doc.styles {
        out.push_str(&format!("#style|{}\n", style_to_str(st)));
    }
    // the document's own line styles (linefill.rs)
    for l in &doc.line_defs {
        out.push_str(&format!("#ldef|{}\n", crate::linefill::linedef_to_str(l)));
    }
    // the document's own graphics box styles (gbox.rs)
    for b in &doc.box_styles {
        out.push_str(&format!("#bstyle|{}\n", crate::gbox::style_to_str(b)));
    }
    // (each with its own name behind it: the mark of a file whose borders
    // name the style they use, `Deco::style`)
    for (n, d) in &doc.deco_defs {
        out.push_str(&format!("#bdef|{}|{}\n", esc(n), crate::linefill::deco_to_str(&crate::linefill::Deco { style: Some(crate::linefill::style_ref(n)), ..*d })));
    }
    for (n, f) in &doc.fill_defs {
        out.push_str(&format!("#fdef|{}|{}\n", esc(n), crate::linefill::fill_to_str(*f)));
    }
    if !doc.opts.is_default() {
        out.push_str(&doc.opts.to_line());
        out.push('\n');
    }
    out.push_str(&crate::suppdict::stream_lines(&doc.sup_words));
    let s = &doc.summary;
    out.push_str(&format!(
        "#sum|{}|{}|{}|{}|{}{}\n",
        esc(&s.descriptive_name),
        esc(&s.subject),
        esc(&s.author),
        esc(&s.typist),
        esc(&s.comments),
        // (type, account and keywords only when there are any)
        if [&s.doc_type, &s.account, &s.keywords].iter().all(|t| t.is_empty()) { String::new() } else { format!("|{}|{}|{}", esc(&s.doc_type), esc(&s.account), esc(&s.keywords)) }
    ));
    // (fixed row heights in the stream's scale, `fixed_heights`)
    let old_scale;
    let els: &[El] = if has_fixed_height(&doc.els) {
        let mut v = doc.els.clone();
        fixed_heights(&mut v, true);
        old_scale = v;
        &old_scale
    } else {
        &doc.els
    };
    let mut run = String::new();
    for e in els {
        match e {
            El::Ch(c) => run.push(*c),
            El::Code(c) => {
                if !run.is_empty() {
                    out.push('t');
                    out.push_str(&esc(&run));
                    out.push('\n');
                    run.clear();
                }
                out.push('k');
                out.push_str(&code_to_str(c));
                out.push('\n');
            }
        }
    }
    if !run.is_empty() {
        out.push('t');
        out.push_str(&esc(&run));
        out.push('\n');
    }
    out
}

/// The spacing of table cells and the margins and fixed heights of rows
/// are kept on disk, in every stream (documents, the stream in a .docx,
/// notes, headers and boxes inside it, initial codes, styles and style
/// libraries, Setup's Initial Codes, recovery and revision files), in the
/// scale of the versions before 2.0.9, which they read and write back
/// unchanged: so a file goes to and fro between this version and 2.0.8
/// without its tables changing.  That layout had no line widths and no top
/// spacing of its own: the text stood the left (right) spacing from the
/// column's boundary without the width of the line, and the line between
/// two rows was 0.05" high with 5.1's top spacing of 0.1" in it; its
/// default, `[120, 120, 0, 0]` (`doc::PAD_OLD`), is 5.1's `PAD_51`.  Each
/// code is converted by itself, when it is written (`pad_to_old`,
/// `row_to_old`) and read (`pad_from_old`, `row_from_old`), so a code is
/// converted exactly once wherever it is nested, and reading gives back
/// every value written; fixed row heights need the table around them and
/// are converted with the text they stand in (`fixed_heights`).
///
/// One loss is the earlier versions' alone: a top spacing below 0.1" is
/// negative there; they read it as 0 (this version's 0.1") and write that.
fn pad_to_old(p: [i32; 4]) -> [i32; 4] {
    if as_208() {
        return p;
    }
    [p[0] + 20, p[1] + 20, p[2] - 120, p[3]]
}

/// The spacing of a stream as 5.1's (see `pad_to_old`): left and right
/// 0.017" less, top 0.1" more.
fn pad_from_old(p: [i32; 4]) -> [i32; 4] {
    if as_208() {
        // (2.0.8 reads a negative value as 0)
        return p.map(|v| v.max(0));
    }
    [(p[0] - 20).max(0), (p[1] - 20).max(0), (p[2] + 120).max(0), p[3].max(0)]
}

// For the tests: read and write as 2.0.8 did (its values as they are;
// a negative spacing of the table read as 0, a row's numbers kept).
#[cfg(test)]
thread_local! {
    pub(crate) static AS_208: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
fn as_208() -> bool {
    AS_208.with(|c| c.get())
}

#[cfg(not(test))]
fn as_208() -> bool {
    false
}

/// A row's margins in the stream's scale (`pad_to_old`): the top one
/// 0.1" less.
fn row_to_old(mut r: crate::tables::tblx::RowX) -> crate::tables::tblx::RowX {
    if as_208() {
        return r;
    }
    if let Some(m) = r.mar.as_mut() {
        m[0] -= 120;
    }
    r
}

fn row_from_old(mut r: crate::tables::tblx::RowX) -> crate::tables::tblx::RowX {
    if as_208() {
        return r;
    }
    if let Some(m) = r.mar.as_mut() {
        *m = [(m[0] + 120).max(0), m[1].max(0)];
    }
    r
}

/// What a fixed row height of the stream (in the earlier versions the
/// height of the row's text) leaves out of the whole row's (5.1's, this
/// version's, `TableGeom::text_room`): the line above the row, the double
/// one of a new table above the first row and a single one above the
/// others; the spacing above and below the text, the row's own (Row
/// Format) or the table's (its `[Tbl Opt]`, else 5.1's default); below the
/// last row the table's bottom line, a double one.  The lines are fixed
/// constants, not the lines the table has, and everything else is in the
/// table's own codes, so writing and reading take the same amount off and
/// put it back: what is written is read back exactly.
fn row_extra(row: usize, rows: usize, pad: [i32; 4], mar: Option<[i32; 2]>) -> i32 {
    use crate::layout::line_w;
    let [top, bottom] = mar.unwrap_or([pad[2], pad[3]]);
    let line = line_w(if row <= 1 { LineStyle::Double } else { LineStyle::Single });
    let below = if row == rows { line_w(LineStyle::Double) } else { 0 };
    line + top + bottom + below
}

/// The fixed row heights of the tables of `els` (not those nested in
/// notes, headers or boxes: each of those is a stream of its own, written
/// and read by itself) into the stream's scale (`to_old`) or back.  The
/// margins of the rows and the table's spacing are this version's (codes
/// read are converted already, codes to write are converted later).
fn fixed_heights(els: &mut [El], to_old: bool) {
    use crate::tables::tblx::TblX;
    if as_208() {
        return;
    }
    let mut i = 0;
    while i < els.len() {
        if !matches!(els[i], El::Code(Code::TblDef { .. })) {
            i += 1;
            continue;
        }
        let end = els[i..].iter().position(|e| matches!(e, El::Code(Code::TblOff))).map_or(els.len(), |p| i + p);
        let rows = els[i..end].iter().filter(|e| matches!(e, El::Code(Code::Row))).count();
        let pad = els[i..end].iter().find_map(|e| if let El::Code(Code::TblOpt(o)) = e { Some(o.pad) } else { None }).unwrap_or(PAD_51);
        let mut row = 0;
        for e in &mut els[i..end] {
            match e {
                El::Code(Code::Row) => row += 1,
                El::Code(Code::TblX(TblX::Row(x))) => {
                    let extra = row_extra(row, rows, pad, x.mar);
                    if let Some(h) = x.height.as_mut() {
                        *h = if to_old { *h - extra } else { (*h + extra).max(0) };
                    }
                }
                _ => {}
            }
        }
        i = end + 1;
    }
}

/// Does `els` hold a fixed row height (`fixed_heights` has work to do)?
fn has_fixed_height(els: &[El]) -> bool {
    els.iter().any(|e| matches!(e, El::Code(Code::TblX(crate::tables::tblx::TblX::Row(x))) if x.height.is_some()))
}

/// A document of this program's own format, read: made to fit its own
/// styles once, as a whole (`linefill::after_load`).
pub fn read(s: &str) -> Option<Document> {
    let (mut d, named) = read_raw(s)?;
    crate::linefill::after_load(&mut d, !named);
    Some(d)
}

/// The same read exactly as written (recovery copies, history, texts
/// inside codes); with it, whether the file's border styles name
/// themselves (written by 2.0.10 or later).
pub fn read_raw(s: &str) -> Option<(Document, bool)> {
    let mut lines = s.lines();
    if lines.next()? != "#WPSTREAM 1" {
        return None;
    }
    let mut d = Document::new();
    // (the border styles name themselves: written by 2.0.10 or later)
    let mut named = false;
    for line in lines {
        if let Some(rest) = line.strip_prefix("#init|") {
            let p: Vec<&str> = rest.split('|').collect();
            if p.len() >= 11 {
                let n = |i: usize| p[i].parse::<i32>().unwrap_or(0);
                d.init = InitialFormat {
                    page_width: n(0),
                    page_height: n(1),
                    left: n(2),
                    right: n(3),
                    top: n(4),
                    bottom: n(5),
                    font: FontSpec { name: unesc(p[6]), size_cpt: p[7].parse().unwrap_or(1200) },
                    tabs: parse_tabs(p[8]),
                    justify: parse_just(p[9]),
                    line_spacing: p[10].parse().unwrap_or(100),
                };
            }
        } else if let Some(rest) = line.strip_prefix("#style|") {
            if let Some(st) = str_to_style(rest) {
                d.styles.push(st);
            }
        } else if let Some(rest) = line.strip_prefix("#bdef|") {
            if let Some((n, v)) = rest.split_once('|') {
                if let Some(x) = crate::linefill::deco_from_str(v) {
                    named |= x.style.is_some();
                    d.deco_defs.push((unesc(n), x.look()));
                }
            }
        } else if let Some(rest) = line.strip_prefix("#fdef|") {
            if let Some((n, v)) = rest.split_once('|') {
                d.fill_defs.extend(crate::linefill::fill_from_str(v).map(|x| (unesc(n), x)));
            }
        } else if let Some(rest) = line.strip_prefix("#ldef|") {
            d.line_defs.extend(crate::linefill::linedef_from_str(rest));
        } else if let Some(rest) = line.strip_prefix("#bstyle|") {
            d.box_styles.extend(crate::gbox::style_from_str(rest));
        } else if let Some(rest) = line.strip_prefix("#opts|") {
            d.opts = crate::fmt::DocOpts::from_line(rest);
        } else if let Some(rest) = line.strip_prefix("#sdw|") {
            d.sup_words.extend(crate::suppdict::stream_line(rest));
        } else if line == "#track" {
            d.track = true;
        } else if let Some(rest) = line.strip_prefix("#id|") {
            d.id = rest.trim().to_string();
        } else if let Some(rest) = line.strip_prefix("#ic") {
            if let Some(c) = str_to_code(rest) {
                d.initial_codes.push(El::Code(c));
            }
        } else if let Some(rest) = line.strip_prefix("#sum|") {
            let p: Vec<String> = rest.split('|').map(unesc).collect();
            let g = |i: usize| p.get(i).cloned().unwrap_or_default();
            d.summary = Summary { descriptive_name: g(0), subject: g(1), author: g(2), typist: g(3), comments: g(4), doc_type: g(5), account: g(6), keywords: g(7) };
        } else if let Some(t) = line.strip_prefix('t') {
            d.els.extend(unesc(t).chars().map(El::Ch));
        } else if let Some(k) = line.strip_prefix('k') {
            if let Some(c) = str_to_code(k) {
                d.els.push(El::Code(c));
            }
        }
    }
    if has_fixed_height(&d.els) {
        fixed_heights(&mut d.els, false);
    }
    Some((d, named))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let mut d = Document::from_text("Hallo Welt | \\ ok\nzweite Zeile\tTab");
        d.els.insert(0, El::Code(Code::AttrOn(Attr::Bold)));
        d.els.insert(3, El::Code(Code::AttrOff(Attr::Bold)));
        d.els.push(El::Code(Code::Font(FontSpec { name: "Times|New".into(), size_cpt: 1150 })));
        d.els.push(El::Code(Code::TabSet(TabSet::default_tabs())));
        d.els.push(El::Code(Code::Comment("a\nb|c".into())));
        let s = write(&d);
        let d2 = read(&s).unwrap();
        assert_eq!(d.els, d2.els);
        assert_eq!(d.init, d2.init);
    }

    #[test]
    fn table_settings_roundtrip() {
        let mut d = Document::new();
        d.els = crate::tables::new_table(2, 2, 4800);
        let opt = TblOpt { header_rows: 1, pad: [100, 0, 60, 30], neg_paren: true, pos: TblPos::Set(2040), gray: 45, no_auto_row: true };
        d.els.insert(1, El::Code(Code::TblOpt(opt)));
        for (k, style) in LineStyle::ALL.iter().enumerate() {
            let mut f = CellFmt { shade: k % 2 == 0, ..Default::default() };
            f.lines[k % 4] = Some(*style);
            f.lines[(k + 1) % 4] = Some(LineStyle::ALL[6 - k]);
            d.els.push(El::Code(Code::CellFmt(f)));
        }
        for pos in [TblPos::Left, TblPos::Right, TblPos::Center, TblPos::Full] {
            d.els.push(El::Code(Code::TblOpt(TblOpt { pos, ..Default::default() })));
        }
        let s = write(&d);
        // (on disk in the scale of 2.0.8: `pad_to_old`)
        assert!(s.contains("TblOpt|1|120|20|-60|30|1|S|2040|45"), "{s}");
        assert!(s.contains("CellFmt|0|6|-|-|1"), "{s}");
        assert_eq!(read(&s).unwrap().els, d.els);
    }

    /// 2.0.8 reading a stream and writing it back (`AS_208`).
    pub(crate) fn through_208(s: &str) -> String {
        AS_208.with(|c| c.set(true));
        let back = write(&read(s).unwrap());
        AS_208.with(|c| c.set(false));
        back
    }

    fn opt(pad: [i32; 4]) -> El {
        El::Code(Code::TblOpt(TblOpt { pad, header_rows: 1, ..Default::default() }))
    }

    fn row(height: Option<i32>, mar: Option<[i32; 2]>) -> El {
        use crate::tables::tblx::{RowX, TblX};
        El::Code(Code::TblX(TblX::Row(RowX { height, single: false, mar })))
    }

    /// A table with the spacing `pad` and a row of each kind: fixed
    /// heights down to below the line and spacing, row margins down to 0.
    fn table(pad: [i32; 4]) -> Vec<El> {
        let mut t = crate::tables::new_table(2, 5, 4800);
        t.insert(1, opt(pad));
        let rows: Vec<usize> = t.iter().enumerate().filter(|(_, e)| matches!(e, El::Code(Code::Row))).map(|(k, _)| k).collect();
        let kinds = [row(Some(600), None), row(Some(60), None), row(None, Some([0, 0])), row(Some(20), Some([0, 40])), row(Some(900), Some([300, 150]))];
        for (k, at) in rows.iter().enumerate().rev() {
            t.insert(at + 2, kinds[k].clone());
        }
        t
    }

    /// Everything a stream holds tables in: the text, a note, a header, a
    /// graphics box, a delayed code, initial codes, a style.
    fn sample(pad: [i32; 4]) -> Document {
        let mut d = Document::new();
        d.els = table(pad);
        d.els.push(El::Code(Code::Note { kind: NoteKind::Foot, els: table(pad) }));
        d.els.push(El::Code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: table(pad) }));
        d.els.push(El::Code(Code::Fmt(crate::fmt::Fmt::Delay(1, table(pad)))));
        let mut b = crate::gfx::GBox::new(crate::gfx::BoxKind::Text);
        b.text = table(pad);
        d.els.push(El::Code(Code::GBox(Box::new(b))));
        d.initial_codes = vec![opt(pad), row(Some(500), Some([10, 0]))];
        d.styles = vec![StyleDef { name: "T".into(), on: table(pad), ..Default::default() }];
        d
    }

    /// The on-disk scale is that of 2.0.8 and earlier, for every stream:
    /// a document of this version goes through 2.0.8 (read and written
    /// back) any number of times and comes back as it was; only a top
    /// spacing below 0.1" cannot be held there and comes back as 0.1".
    #[test]
    fn tables_survive_trips_through_2_0_8() {
        for pad in [PAD_51, [220, 160, 180, 36], [0, 10, 120, 0], [2400, 2400, 2400, 2400], [100, 100, 0, 30], [5, 19, 60, 0]] {
            let d = sample(pad);
            let s = write(&d);
            assert!(!s.contains("pad51"), "{s}");
            // read here as written
            assert_eq!(read(&s).unwrap().els, d.els, "{pad:?}");
            assert_eq!(read(&s).unwrap().initial_codes, d.initial_codes);
            assert_eq!(read(&s).unwrap().styles, d.styles);
            // what 2.0.8 cannot hold: a top below 0.1" (it comes back as
            // 0.1"; a row of fixed height with the table's spacing keeps
            // the room for its text and grows by as much)
            let mut want = sample([pad[0], pad[1], pad[2].max(120), pad[3]]);
            if pad[2] < 120 {
                let grow = |els: &mut Vec<El>| {
                    for e in els.iter_mut() {
                        if let El::Code(Code::TblX(crate::tables::tblx::TblX::Row(x))) = e {
                            if let (Some(h), None) = (x.height.as_mut(), x.mar) {
                                *h += 120 - pad[2];
                            }
                        }
                    }
                };
                grow(&mut want.els);
                for e in want.els.iter_mut() {
                    match e {
                        El::Code(Code::Note { els, .. } | Code::HeadFoot { els, .. } | Code::Fmt(crate::fmt::Fmt::Delay(_, els))) => grow(els),
                        El::Code(Code::GBox(b)) => grow(&mut b.text),
                        _ => {}
                    }
                }
                grow(&mut want.styles[0].on);
            }
            let mut s = s;
            for trip in 1..=3 {
                s = through_208(&s);
                let back = read(&s).unwrap();
                assert_eq!(back.els, want.els, "{pad:?} trip {trip}");
                assert_eq!(back.initial_codes, want.initial_codes, "{pad:?} trip {trip}");
                assert_eq!(back.styles, want.styles, "{pad:?} trip {trip}");
                // and written here again: the same text
                s = write(&back);
            }
        }
    }

    /// What 2.0.8 wrote, read here once: its default table is 5.1's, its
    /// values 0.017" less at the left and right and 0.1" more at the top;
    /// a row's top margin 0.1" more; a fixed height (its text's) gets the
    /// line and spacing.  A default table written here is 2.0.8's default.
    #[test]
    fn streams_of_2_0_8_are_read_in_5_1_s_scale() {
        let one = |line: &str| match read(&format!("#WPSTREAM 1\nk{line}\n")).unwrap().els.as_slice() {
            [El::Code(c)] => c.clone(),
            x => panic!("{x:?}"),
        };
        let pad = |c: Code| if let Code::TblOpt(o) = c { o.pad } else { panic!() };
        assert_eq!(pad(one("TblOpt|0|120|120|0|0|0|L|0|10|0")), PAD_51);
        assert!(matches!(one("TblOpt|0|120|120|0|0|0|L|0|10|0"), Code::TblOpt(o) if o.is_default()));
        // 0.2", 0.15", 0.05", 0.03" there
        assert_eq!(pad(one("TblOpt|0|240|180|60|36|0|L|0|10|0")), [220, 160, 180, 36]);
        // nonsense: as there
        assert_eq!(pad(one("TblOpt|0|x|10|-5|y|0|L|0|10|0")), [100, 0, 115, 0]);
        // rows: the first with the double line above, the last with the
        // bottom line, margins and spacing of the row or the table
        let rows = |opt: &str| {
            let s = format!("#WPSTREAM 1\nkTbl|2400\n{opt}kRow\nkCell\nkTblX|R|600|0|-|-\nkRow\nkCell\nkTblX|R|600|0|60|30\nkRow\nkCell\nkTblX|R|-|0|0|0\nkRow\nkCell\nkTblX|R|500|0|-|-\nkTblOff\n");
            let d = read(&s).unwrap();
            let v: Vec<_> = d.els.iter().filter_map(|e| if let El::Code(Code::TblX(crate::tables::tblx::TblX::Row(r))) = e { Some((r.height, r.mar)) } else { None }).collect();
            // (and written back as it was)
            assert!(write(&d).ends_with(&s["#WPSTREAM 1\n".len()..]), "{}", write(&d));
            v
        };
        assert_eq!(rows(""), vec![(Some(600 + 48 + 120), None), (Some(600 + 16 + 180 + 30), Some([180, 30])), (None, Some([120, 0])), (Some(500 + 16 + 120 + 48), None)]);
        // the table's spacing: 0.05" and 0.03" there are 0.15" and 0.03"
        assert_eq!(rows("kTblOpt|0|240|180|60|36|0|L|0|10|0\n")[3], (Some(500 + 16 + 180 + 36 + 48), None));
        // the default written here
        assert!(code_to_str(&Code::TblOpt(TblOpt::default())).starts_with("TblOpt|0|120|120|0|0|"));
        assert_eq!(code_to_str(&Code::TblOpt(TblOpt { pad: [220, 160, 180, 36], ..Default::default() })), "TblOpt|0|240|180|60|36|0|L|0|10|0");
    }

    /// Setup's Initial Codes and style libraries: the same scale as
    /// documents (what 2.0.8 stored reads the same every time).
    #[test]
    fn setup_initial_codes_and_style_libraries_keep_their_tables() {
        let mut s = crate::settings::Settings::default();
        s.set_initial_code_els(&[opt([240, 120, 60, 0]), row(Some(300), None)]);
        assert!(!s.initial_codes.contains("pad51"), "{}", s.initial_codes);
        assert!(s.initial_codes.contains("TblOpt|1|260|140|-60|0|"), "{}", s.initial_codes);
        for _ in 0..2 {
            assert_eq!(s.initial_code_els(), vec![opt([240, 120, 60, 0]), row(Some(300), None)]);
        }
        // (as 2.0.8 stored them)
        s.initial_codes = "kTblOpt|1|240|120|0|0|0|L|0|10|0\\nkTblX|R|300|0|-|-".into();
        for _ in 0..2 {
            // (a row's height outside a table: as it is)
            assert_eq!(s.initial_code_els(), vec![opt([220, 100, 120, 0]), row(Some(300), None)]);
        }
        s.set_initial_code_els(&[]);
        assert!(s.initial_codes.is_empty());
        // a style library
        let dir = std::env::temp_dir().join(format!("bsw_stylib_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("t.sty");
        let st = StyleDef { name: "T".into(), on: table([0, 10, 150, 30]), ..Default::default() };
        crate::styles::save_library(&p, std::slice::from_ref(&st)).unwrap();
        assert_eq!(crate::styles::load_library(&p).unwrap(), vec![st.clone()]);
        let text = std::fs::read_to_string(&p).unwrap();
        assert!(text.contains("TblOpt\\p1\\p20\\p30\\p30\\p30"), "{text}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
