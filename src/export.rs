//! Export: RTF (for any word processor), clean UTF-8 HTML (for e-mail) and
//! plain text in a chosen encoding (UTF-8, Windows-1252, DOS 850,
//! Windows-1251) for clients with old systems.

use crate::doc::*;

// ===================================================================== RTF

struct Rtf<'a> {
    doc: &'a Document,
    out: String,
    fonts: Vec<String>,
    authors: Vec<String>,
    attrs: AttrSet,
    font: FontSpec,
    just: Justify,
    left: i32,
    right: i32,
    spacing: u32,
    tabs: TabSet,
    /// paragraph margins: left and right adjustment, first line indent
    /// (WPU), paragraph spacing (hundredths of a line)
    par: (i32, i32, i32, u32),
    rev: Option<(bool, usize)>,
    /// colour table entries 2…: the grays of shaded table cells and
    /// filled paragraphs, the print colours (`0xRRGGBB`)
    colors: Vec<u32>,
    /// `[Para Border]` in effect in the main text
    border: Option<crate::fmt::Border>,
    /// print colour in effect (`[Color]`, 0 = black)
    color: u32,
    /// paragraph numbers (main text): the lists made from the `[Par Num
    /// Def]` codes so far, each with what follows the number of a level
    /// (true: a tab); the numbers as they count; the definitions and the
    /// number at the start of the paragraph being written (their places)
    lists: Vec<(ParNumDef, [bool; 8])>,
    num: crate::styles::ListNum,
    num_main: bool,
    pnd_done: Vec<usize>,
    lead_num: Option<usize>,
}

const PAGE_FIELD: &str = "{\\field{\\*\\fldinst{ PAGE }}{\\fldrslt{1}}}";

fn rtf_text(out: &mut String, s: &str) {
    for c in s.chars() {
        match c {
            '\\' | '{' | '}' => {
                out.push('\\');
                out.push(c);
            }
            '\n' => out.push_str("\\line "),
            '\t' => out.push_str("\\tab "),
            '\u{a0}' => out.push_str("\\~"),
            '\u{ad}' => out.push_str("\\-"),
            c if (c as u32) < 0x20 => {}
            c if (c as u32) < 0x80 => out.push(c),
            c => {
                let mut buf = [0u16; 2];
                for u in c.encode_utf16(&mut buf) {
                    out.push_str(&format!("\\u{}?", *u as i16));
                }
            }
        }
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

impl<'a> Rtf<'a> {
    fn font_idx(&mut self, name: &str) -> usize {
        match self.fonts.iter().position(|f| f == name) {
            Some(k) => k,
            None => {
                self.fonts.push(name.to_string());
                self.fonts.len() - 1
            }
        }
    }

    /// The colour table entry of a colour (0 = automatic, 1 = the red of
    /// redlined text, then what the document uses).
    fn color_idx(&mut self, rgb: u32) -> usize {
        if rgb == 0 {
            return 0;
        }
        match self.colors.iter().position(|c| *c == rgb) {
            Some(k) => k + 2,
            None => {
                self.colors.push(rgb);
                self.colors.len() + 1
            }
        }
    }

    fn gray_idx(&mut self, gray: u8) -> usize {
        let v = u32::from_str_radix(&crate::fmt_build::gray_hex(gray), 16).unwrap_or(0xE6E6E6);
        // (black is entry 0 only as a text colour)
        if v == 0 {
            self.colors.iter().position(|c| *c == 0).map_or_else(
                || {
                    self.colors.push(0);
                    self.colors.len() + 1
                },
                |k| k + 2,
            )
        } else {
            self.color_idx(v)
        }
    }

    /// Full character state after `\plain` (used after groups close).
    fn char_state(&mut self) -> String {
        let f = self.font_idx(&self.font.name.clone());
        let mut s = format!("\\plain\\f{f}\\fs{}", self.font.size_cpt * size_pct(self.attrs) / 5000);
        if self.color != 0 {
            s.push_str(&format!("\\cf{}", self.color_idx(self.color)));
        }
        for a in self.attrs.iter() {
            s.push_str(attr_on(a));
        }
        if let Some((del, au)) = self.rev {
            s.push_str(&if del { format!("\\deleted\\revauthdel{au}") } else { format!("\\revised\\revauth{au}") });
        }
        s.push(' ');
        s
    }

    /// A list for a definition (None: the one in force): what follows the
    /// number of each level up to the next definition, from `at`.
    fn new_list(&mut self, d: Option<&ParNumDef>, els: &[El], at: usize) {
        let mut tab = [None; 8];
        for (q, e) in els.iter().enumerate().skip(at + 1) {
            match e {
                El::Code(Code::ParNumDef(_)) => break,
                El::Code(Code::ParNum(Some(l))) => {
                    let t = &mut tab[((*l).clamp(1, 8) - 1) as usize];
                    *t = t.or(Some(matches!(els.get(q + 1), Some(El::Code(Code::Tab | Code::Indent | Code::DblIndent)))));
                }
                _ => {}
            }
        }
        if let Some(El::Code(Code::ParNum(Some(l)))) = els.get(at) {
            let t = &mut tab[((*l).clamp(1, 8) - 1) as usize];
            *t = Some(matches!(els.get(at + 1), Some(El::Code(Code::Tab | Code::Indent | Code::DblIndent))));
        }
        if let Some(d) = d {
            self.num.set_def(d);
        }
        self.lists.push((self.num.def.clone(), tab.map(|t| t.unwrap_or(true))));
    }

    fn para_start(&mut self, els: &[El], i: usize, intbl: bool) {
        // apply paragraph-level codes at the start of the paragraph
        let mut k = i;
        let mut just = None;
        let mut indent = 0;
        let mut dbl = false;
        while k < els.len() {
            match &els[k] {
                El::Code(Code::Just(j)) => self.just = *j,
                El::Code(Code::LRMargin { left, right }) => {
                    self.left = *left;
                    self.right = *right;
                }
                El::Code(Code::LineSpacing(s)) => self.spacing = *s,
                El::Code(Code::TabSet(t)) => self.tabs = t.clone(),
                El::Code(Code::Fmt(crate::fmt::Fmt::ParaLeft(v))) => self.par.0 = *v,
                El::Code(Code::Fmt(crate::fmt::Fmt::ParaRight(v))) => self.par.1 = *v,
                El::Code(Code::Fmt(crate::fmt::Fmt::FirstIndent(v))) => self.par.2 = *v,
                El::Code(Code::Fmt(crate::fmt::Fmt::ParaSpacing(v))) => self.par.3 = *v,
                El::Code(Code::Center | Code::CenterDot) => {
                    just = Some(Justify::Center);
                    break;
                }
                El::Code(Code::FlushRight) => {
                    just = Some(Justify::Right);
                    break;
                }
                El::Code(Code::Indent) => indent += 1,
                El::Code(Code::DblIndent) => {
                    indent += 1;
                    dbl = true
                }
                El::Code(Code::AttrOn(_) | Code::AttrOff(_) | Code::Font(_) | Code::Bookmark(_) | Code::Comment(_) | Code::HeadFoot { .. } | Code::Fmt(crate::fmt::Fmt::ParaBorder(_))) => {}
                _ => break,
            }
            k += 1;
        }
        let q = match just.unwrap_or(self.just) {
            Justify::Left => "\\ql",
            Justify::Center => "\\qc",
            Justify::Right => "\\qr",
            Justify::Full => "\\qj",
            Justify::FullAll => "\\qd",
        };
        // a paragraph number before the text (main text): the paragraph
        // is an item of the list of the definition in force, on the
        // number's level; the tabs before the number and the one behind
        // it are the list's
        let mut list = None;
        self.lead_num = None;
        if self.num_main {
            let end = els[i..].iter().position(|e| matches!(e, El::Ch(_) | El::Code(Code::HRt | Code::HPg | Code::TblDef { .. } | Code::Cell | Code::Row | Code::TblOff))).map_or(els.len(), |p| i + p);
            for (q, e) in els[i..end].iter().enumerate() {
                match e {
                    El::Code(Code::ParNumDef(d)) => {
                        self.new_list(Some(d), els, i + q);
                        self.pnd_done.push(e as *const El as usize);
                    }
                    El::Code(Code::ParNum(Some(l))) => {
                        if self.lists.is_empty() {
                            self.new_list(None, els, i + q);
                        }
                        let l = (*l).clamp(1, 8) as i32;
                        list = Some((l, self.lists.last().is_some_and(|x| x.1[(l - 1) as usize])));
                        self.lead_num = Some(e as *const El as usize);
                        break;
                    }
                    _ => {}
                }
            }
        }
        if list.is_some() {
            (indent, dbl) = (0, false);
        }
        // (margins changed further down in the text are indents of the
        // paragraphs, but not of those in the cells of a table)
        let (ml, mr) = if intbl { (0, 0) } else { (self.left - self.doc.init.left, self.right - self.doc.init.right) };
        let li = ml + indent * 600 + self.par.0 + list.map_or(0, |(l, tab)| if tab { l * 600 } else { (l - 1) * 600 });
        let ri = mr + if dbl { indent * 600 } else { 0 } + self.par.1;
        let tw = |w: i32| w as i64 * 1440 / 1200;
        let mut s = format!("\\pard{}{q}\\li{}\\ri{}\\sl{}\\slmult1", if intbl { "\\intbl" } else { "" }, tw(li), tw(ri), 240 * self.spacing / 100);
        if let Some((l, tab)) = list {
            s.push_str(&format!("\\ls{}\\ilvl{}", self.lists.len(), l - 1));
            if tab {
                s.push_str("\\fi-720");
            }
        }
        // (its line height is that of its text: a [Font] in front of the
        // first letter counts)
        let lead = els[i..].iter().take_while(|e| !matches!(e, El::Ch(_) | El::Code(Code::HRt | Code::HPg | Code::TblDef { .. } | Code::Cell | Code::Row | Code::TblOff)));
        let font = lead.filter_map(|e| if let El::Code(Code::Font(f)) = e { Some(f) } else { None }).last().unwrap_or(&self.font);
        // [First Ln Ind], and [Para Spacing] as room after the paragraph
        if self.par.2 != 0 && indent == 0 && !intbl && list.is_none() {
            s.push_str(&format!("\\fi{}", tw(self.par.2)));
        }
        if self.par.3 > 100 && !intbl {
            s.push_str(&format!("\\sa{}", crate::layout::room_of_spacing(crate::layout::para_line(font, self.spacing, None), self.par.3)));
        }
        // paragraph border and fill (main text only): the border in effect
        // at the end of the paragraph, as in borders.rs
        if std::ptr::eq(els.as_ptr(), self.doc.els.as_ptr()) {
            let end = els[i..].iter().position(|e| matches!(e, El::Code(Code::HRt | Code::HPg | Code::TblDef { .. }))).map_or(els.len(), |p| i + p);
            crate::borders::scan_para(&mut self.border, &els[i..end]);
            if let Some(d) = self.border.filter(|_| !intbl).and_then(|b| b.deco) {
                // (linefill.rs: each side its own line and colour, a
                // shadow, fills in colour and Word's patterns)
                let shadow = if d.shadow.dir != 0 && d.shadow.width > 0 { "\\brdrsh" } else { "" };
                for (side, k, space) in [("t", 2, 40), ("l", 0, 80), ("b", 3, 40), ("r", 1, 80)] {
                    let pen = d.sides[k];
                    if !pen.is_none() {
                        let cf = pen.color.map_or(String::new(), |c| format!("\\brdrcf{}", self.color_idx((c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32)));
                        s.push_str(&format!("\\brdr{side}{}{shadow}{cf}\\brsp{}", crate::linefill::rtf_pen(&self.doc.line_defs, pen), space + d.inside[k] * 6 / 5));
                    }
                }
                let fill = crate::linefill::rtf_fill(d.fill, false, &mut |c| if c == (0, 0, 0) { self.gray_idx(100) } else { self.color_idx((c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32) });
                s.push_str(&fill);
            } else if let Some(b) = self.border.filter(|_| !intbl) {
                if b.line != LineStyle::None {
                    for (side, space) in [("t", 40), ("l", 80), ("b", 40), ("r", 80)] {
                        s.push_str(&format!("\\brdr{side}{}\\brsp{space}", rtf_border(b.line)));
                    }
                }
                if b.fill > 0 {
                    s.push_str(&format!("\\cbpat{}", self.gray_idx(b.fill)));
                }
            }
        }
        let base = if self.tabs.relative { 0 } else { -self.left };
        for t in &self.tabs.stops {
            let pos = t.pos + base;
            if pos <= 0 {
                continue;
            }
            match t.kind {
                TabKind::Left => {}
                TabKind::Center => s.push_str("\\tqc"),
                TabKind::Right => s.push_str("\\tqr"),
                TabKind::Decimal => s.push_str("\\tqdec"),
            }
            if t.dot_leader {
                s.push_str("\\tldot");
            }
            s.push_str(&format!("\\tx{}", tw(pos)));
        }
        self.out.push_str(&s);
        self.out.push(' ');
    }

    fn els(&mut self, els: &[El], intbl: bool) {
        let mut i = 0;
        let mut para_start = true;
        let mut leading = true;
        // before the paragraph number of a list item
        let mut num_ahead = false;
        let mut link_depth = 0;
        // the letter that went into the drop cap paragraph
        let mut dropped: Option<std::ops::Range<usize>> = None;
        while i < els.len() {
            if para_start {
                // [Drop Cap] before the first letter: as Word has it, a
                // framed paragraph of its own that holds the enlarged
                // letter, with the text flowing around it
                if !intbl && std::ptr::eq(els.as_ptr(), self.doc.els.as_ptr()) {
                    let end = els[i..].iter().position(|e| matches!(e, El::Code(Code::HRt | Code::HPg | Code::TblDef { .. }))).map_or(els.len(), |p| i + p);
                    if let Some((dc, dk)) = crate::docx::drop_cap_at(&els[i..end]) {
                        if let El::Code(Code::Fmt(crate::fmt::Fmt::DropCap { lines, margin })) = &els[i + dc] {
                            // ([Drop Cap Def]: several characters, their font and attributes)
                            let opt = crate::fmt::DropOpt::before(els, i + dc);
                            let n = opt.span(&els[..end], i + dk);
                            let text: String = els[i + dk..i + dk + n].iter().filter_map(|e| if let El::Ch(c) = e { Some(*c) } else { None }).collect();
                            self.drop_cap(&text, *lines, *margin, &opt);
                            dropped = Some(i + dk..i + dk + n);
                        }
                    }
                }
                self.para_start(els, i, intbl);
                num_ahead = self.lead_num.is_some();
                if dropped.as_ref().is_some_and(|k| k.start >= i) {
                    let st = self.char_state();
                    self.out.push_str(&st);
                }
                para_start = false;
                leading = true;
            }
            match &els[i] {
                El::Ch(_) if dropped.as_ref().is_some_and(|d| d.contains(&i)) => leading = false,
                El::Ch(c) => {
                    leading = false;
                    // (^B, the page number)
                    if *c == '\u{2}' { self.out.push_str(PAGE_FIELD) } else { rtf_text(&mut self.out, &c.to_string()) }
                }
                El::Code(c) => match c {
                    Code::HRt => {
                        self.out.push_str("\\par\n");
                        para_start = true;
                    }
                    Code::HPg => {
                        self.out.push_str("\\par\\page\n");
                        para_start = true;
                    }
                    // (before the number of a list item: the level's)
                    Code::Tab | Code::Indent | Code::DblIndent | Code::MarRel if num_ahead => {}
                    // a paragraph number: at the start of its paragraph the
                    // number of a list item (written out for a program
                    // that knows no lists), anywhere else its text
                    Code::ParNum(l) if self.num_main => {
                        let level = l.unwrap_or(1).clamp(1, 8);
                        let mut text = String::new();
                        rtf_text(&mut text, &self.num.next(level));
                        if self.lead_num == Some(&els[i] as *const El as usize) {
                            num_ahead = false;
                            let tab = self.lists.last().is_some_and(|x| x.1[(level - 1) as usize]);
                            self.out.push_str(&format!("{{\\listtext {text}{}}}", if tab { "\\tab " } else { "" }));
                            if tab {
                                // the tab behind the number is the list's
                                i += 1;
                                while matches!(els.get(i + 1), Some(El::Code(Code::MarRel))) {
                                    i += 1;
                                }
                            }
                        } else {
                            leading = false;
                            self.out.push_str(&text);
                        }
                    }
                    Code::ParNumDef(d) if self.num_main => {
                        // (those before the number of their paragraph are lists already)
                        let at = &els[i] as *const El as usize;
                        match self.pnd_done.iter().position(|p| *p == at) {
                            Some(p) => {
                                self.pnd_done.remove(p);
                            }
                            None => self.new_list(Some(d), els, i),
                        }
                    }
                    Code::Tab | Code::Fmt(crate::fmt::Fmt::HardTab(_) | crate::fmt::Fmt::DecTab) => {
                        leading = false;
                        self.out.push_str("\\tab ")
                    }
                    Code::Indent | Code::DblIndent | Code::MarRel if leading => {}
                    Code::Indent | Code::DblIndent => self.out.push_str("\\tab "),
                    Code::HardSpace => self.out.push_str("\\~"),
                    Code::HardHyphen => self.out.push_str("\\_"),
                    Code::SoftHyphen => self.out.push_str("\\-"),
                    Code::AttrOn(a) | Code::AttrOff(a) => {
                        let on = matches!(c, Code::AttrOn(_));
                        let before = size_pct(self.attrs);
                        self.attrs.set(*a, on);
                        if size_pct(self.attrs) != before {
                            self.out.push_str(&format!("\\fs{} ", self.font.size_cpt * size_pct(self.attrs) / 5000));
                        } else if *a == Attr::Redline && !on {
                            // back to the print colour
                            let k = self.color_idx(self.color);
                            self.out.push_str(&format!("\\cf{k} "));
                        } else {
                            self.out.push_str(if on { attr_on(*a) } else { attr_off(*a) });
                            self.out.push(' ');
                        }
                    }
                    Code::Font(f) => {
                        self.font = f.clone();
                        let k = self.font_idx(&f.name);
                        self.out.push_str(&format!("\\f{k}\\fs{} ", f.size_cpt * size_pct(self.attrs) / 5000));
                    }
                    Code::Just(_) | Code::LRMargin { .. } | Code::LineSpacing(_) | Code::TabSet(_) | Code::Center | Code::CenterDot | Code::FlushRight => {}
                    // print colour: all text from here on (redlined text keeps its red)
                    Code::Fmt(crate::fmt::Fmt::Color(r, g, b)) => {
                        self.color = crate::pcolor::rgb(*r, *g, *b);
                        if !self.attrs.has(Attr::Redline) {
                            let k = self.color_idx(self.color);
                            self.out.push_str(&format!("\\cf{k} "));
                        }
                    }
                    Code::Note { kind, els: n } => {
                        let alt = if *kind == NoteKind::End { "\\ftnalt" } else { "" };
                        self.out.push_str(&format!("{{\\super\\chftn}}{{\\footnote{alt}\\pard\\plain {{\\super\\chftn}} "));
                        let saved = (self.attrs, self.font.clone(), self.rev);
                        // (the text of a note starts black)
                        let color = std::mem::take(&mut self.color);
                        self.attrs = AttrSet::default();
                        self.rev = None;
                        self.els(n, false);
                        self.out.push('}');
                        self.color = color;
                        (self.attrs, self.font, self.rev) = saved;
                        let st = self.char_state();
                        self.out.push_str(&st);
                    }
                    Code::HeadFoot { .. } => {}
                    Code::TblDef { .. } => {
                        if let Some(t) = crate::tables::parse(els, i) {
                            self.table(els, &t);
                            i = t.off + 1;
                            if i < els.len() && matches!(els[i], El::Code(Code::HRt)) {
                                i += 1;
                            }
                            para_start = true;
                            continue;
                        }
                    }
                    Code::RevOn { del, author, .. } => {
                        let au = match self.authors.iter().position(|a| a == author) {
                            Some(k) => k + 1,
                            None => {
                                self.authors.push(author.clone());
                                self.authors.len()
                            }
                        };
                        self.rev = Some((*del, au));
                        self.out.push_str(&if *del { format!("\\deleted\\revauthdel{au} ") } else { format!("\\revised\\revauth{au} ") });
                    }
                    Code::RevOff { del } => {
                        self.rev = None;
                        self.out.push_str(if *del { "\\deleted0 " } else { "\\revised0 " });
                    }
                    Code::Link(u) => {
                        let mut inst = String::new();
                        match u.strip_prefix('#') {
                            Some(a) => rtf_text(&mut inst, &format!("HYPERLINK \\\\l \"{a}\"")),
                            None => rtf_text(&mut inst, &format!("HYPERLINK \"{u}\"")),
                        }
                        self.out.push_str(&format!("{{\\field{{\\*\\fldinst{{{inst}}}}}{{\\fldrslt{{"));
                        link_depth += 1;
                    }
                    Code::LinkEnd if link_depth > 0 => {
                        link_depth -= 1;
                        self.out.push_str("}}}");
                        let st = self.char_state();
                        self.out.push_str(&st);
                    }
                    Code::Fmt(crate::fmt::Fmt::FileName { path }) => {
                        let mut t = String::new();
                        rtf_text(&mut t, &crate::counters::file_text(self.doc, *path));
                        self.out.push_str(&format!("{{\\field{{\\*\\fldinst{{FILENAME{}}}}}{{\\fldrslt{{{t}}}}}}}", if *path { " \\\\p" } else { "" }));
                    }
                    Code::Fmt(crate::fmt::Fmt::InsertPgNum(style)) => {
                        for (k, t) in style.replace("^B", "\u{2}").split('\u{2}').enumerate() {
                            if k > 0 {
                                self.out.push_str(PAGE_FIELD);
                            }
                            rtf_text(&mut self.out, t);
                        }
                    }
                    // [Date:…]: a DATE field, the date of today as its result
                    Code::DateCode(f) => {
                        let (mut i, mut t) = (String::new(), String::new());
                        rtf_text(&mut i, &crate::datefmt51::word_instr(f));
                        rtf_text(&mut t, &crate::menus::format_date(f, crate::datefmt51::german(self.doc)));
                        self.out.push_str(&format!("{{\\field{{\\*\\fldinst{{ {i} }}}}{{\\fldrslt{{{t}}}}}}}"));
                    }
                    Code::Bookmark(n) => {
                        let mut t = String::new();
                        rtf_text(&mut t, n);
                        self.out.push_str(&format!("{{\\*\\bkmkstart {t}}}{{\\*\\bkmkend {t}}}"));
                    }
                    Code::Comment(s) => {
                        let mut t = String::new();
                        for (a, l) in crate::comments::runs(s) {
                            let on: String = a.iter().map(attr_on).collect();
                            if on.is_empty() {
                                rtf_text(&mut t, &l);
                            } else {
                                t.push_str(&format!("{{{on} "));
                                rtf_text(&mut t, &l);
                                t.push('}');
                            }
                        }
                        self.out.push_str(&format!("{{\\*\\atnid BSW}}{{\\*\\atnauthor BSW}}\\chatn {{\\*\\annotation\\pard\\plain {t}}}"));
                    }
                    _ => {}
                },
            }
            i += 1;
        }
        for _ in 0..link_depth {
            self.out.push_str("}}}");
        }
    }

    /// The drop cap paragraph: `\dropcapli` (lines), `\dropcapt` (1 in the
    /// text, 2 in the margin), a frame anchored to the paragraph with the
    /// text wrapping around, lines of exactly the height of the cap.
    fn drop_cap(&mut self, text: &str, lines: u8, margin: bool, opt: &crate::fmt::DropOpt) {
        let margin = margin || opt.pct >= 50;
        let size = self.font.size_cpt;
        let line_h = (size as i64 * 12 / 72 * self.spacing as i64 / 100) as i32;
        let big = crate::layout::drop_cap_size(size, lines, line_h);
        let lower = ((big as i64 - size as i64) * 4 / 1000).max(0);
        let line = 240 * self.spacing as i64 / 100 * lines as i64;
        let f = self.font_idx(&if opt.font.is_empty() { self.font.name.clone() } else { opt.font.clone() });
        let (t, anchor) = if margin { (2, "\\phpg") } else { (1, "\\phmrg") };
        // (Shift Text Right: the room between the frame and the text)
        let dist = if opt.shift > 0 { format!("\\dfrmtxtx{}", (opt.shift as i64 * 1440 + crate::doc::WPU_PER_INCH as i64 / 2) / crate::doc::WPU_PER_INCH as i64) } else { String::new() };
        let mut s = format!("\\pard\\plain\\keepn\\dropcapli{lines}\\dropcapt{t}\\pvpara{anchor}\\posxl\\wraparound{dist}\\nowidctlpar\\sl-{line}\\slmult0\\f{f}\\fs{}\\dn{lower}", big / 50);
        if self.color != 0 {
            s.push_str(&format!("\\cf{}", self.color_idx(self.color)));
        }
        for a in AttrSet(self.attrs.0 | opt.attrs.0).iter() {
            s.push_str(attr_on(a));
        }
        s.push(' ');
        rtf_text(&mut s, text);
        s.push_str("\\par\n");
        self.out.push_str(&s);
    }

    /// A table.  Without `[Tbl Opt]` / `[Cell Lines]` codes every cell
    /// gets a plain `\brdrs` on its four sides.  Otherwise: the lines each
    /// cell shows (`\clbrdr…` with style and width), shading as
    /// `\clcbpat` (a gray added to the colour table), header rows as
    /// `\trhdr`, the position as `\trqc` / `\trqr` / `\trleft` (Full: a
    /// preferred width of 100 % and columns that fill the margins), the
    /// spacing as `\trgaph` and `\trpadd…`.
    fn table(&mut self, els: &[El], t: &crate::tables::Table) {
        let tw = |w: i32| w as i64 * 1440 / 1200;
        use crate::tables::Slot;
        let slots = t.slots(els);
        let opt = crate::tables::opt_at(els, t.def);
        let look = crate::fmt_build::table_look(els, t);
        let plain = look.is_plain();
        let mut cols = t.cols.clone();
        let mut pre = String::from("\\trowd");
        if opt.pad == TblOpt::default().pad {
            pre.push_str("\\trgaph108");
        } else {
            let [l, r, tp, b] = opt.pad;
            pre.push_str(&format!("\\trgaph{}\\trpaddl{}\\trpaddr{}\\trpaddt{}\\trpaddb{}\\trpaddfl3\\trpaddfr3\\trpaddft3\\trpaddfb3", tw((l + r) / 2), tw(l), tw(r), tw(tp), tw(b)));
        }
        let mut left = 0;
        // (between margins that are not the page's: where it stands there)
        let moved = crate::fmt_build::moved_table(&self.doc.init, (self.left, self.right), opt.pos, cols.iter().sum());
        match opt.pos {
            _ if moved.is_some() => {
                if opt.pos == TblPos::Full {
                    cols = crate::fmt_build::full_widths(&cols, self.doc.init.page_width - self.left - self.right);
                }
                left = moved.unwrap_or(0);
                pre.push_str(&format!("\\trleft{}", tw(left)));
            }
            TblPos::Left => {}
            TblPos::Right => pre.push_str("\\trqr"),
            TblPos::Center => pre.push_str("\\trqc"),
            TblPos::Full => {
                cols = crate::fmt_build::full_widths(&cols, self.doc.init.page_width - self.doc.init.left - self.doc.init.right);
                pre.push_str("\\trftsWidth2\\trwWidth5000");
            }
            TblPos::Set(x) => {
                left = x - self.doc.init.left;
                pre.push_str(&format!("\\trleft{}", tw(left)));
            }
        }
        // the gray of the shaded cells: an entry of the colour table
        // (0 = auto, 1 = the red of redlined text, then the grays)
        let shaded = look.cells.iter().flatten().any(|c| c.shade);
        let fill = if shaded { self.gray_idx(opt.gray) } else { 0 };
        let fx = crate::tables::tblx::Info::of(els, t);
        for r in 0..t.rows.len() {
            let mut x = left;
            let mut row = pre.clone();
            if r < opt.header_rows as usize {
                row.push_str("\\trhdr");
            }
            // a row of fixed height: exactly so high
            if let Some(h) = fx.row(r).height {
                row.push_str(&format!("\\trrh-{}", tw(h)));
            }
            for (c, _) in t.rows[r].iter().enumerate() {
                x += cols.get(c).copied().unwrap_or(1200);
                // joined cells: first / further cell across (\clmgf, \clmrg)
                // and down (\clvmgf, \clvmrg); the covered cells stay, empty
                let (ar, ac, cols, rows) = match slots[r][c] {
                    Slot::Normal => (r, c, 1, 1),
                    Slot::Anchor { cols, rows } => (r, c, cols, rows),
                    Slot::Covered { r: ar, c: ac } => match slots[ar][ac] {
                        Slot::Anchor { cols, rows } => (ar, ac, cols, rows),
                        _ => (r, c, 1, 1),
                    },
                };
                if rows > 1 {
                    row.push_str(if r == ar { "\\clvmgf" } else { "\\clvmrg" });
                }
                if cols > 1 {
                    row.push_str(if c == ac { "\\clmgf" } else { "\\clmrg" });
                }
                if plain {
                    row.push_str(&format!("\\clbrdrt\\brdrs\\clbrdrl\\brdrs\\clbrdrb\\brdrs\\clbrdrr\\brdrs\\cellx{}", tw(x)));
                    continue;
                }
                // every cell of the grid states its own four sides
                let cell = look.cells[r][c];
                if cell.shade {
                    row.push_str(&format!("\\clcbpat{fill}"));
                }
                let [l, rt, tp, bt] = cell.lines;
                row.push_str(&format!("\\clbrdrt{}\\clbrdrl{}\\clbrdrb{}\\clbrdrr{}\\cellx{}", rtf_border(tp), rtf_border(l), rtf_border(bt), rtf_border(rt), tw(x)));
            }
            self.out.push_str(&row);
            self.out.push('\n');
            for c in 0..t.rows[r].len() {
                let (a, b) = t.cell_range(els, r, c);
                let mut a = a;
                while a < b && matches!(els.get(a), Some(El::Code(Code::Join { .. } | Code::CellFmt(_)))) {
                    a += 1;
                }
                self.els(&els[a..b], true);
                if a == b {
                    self.para_start(els, a, true);
                }
                self.out.push_str("\\cell ");
            }
            self.out.push_str(&row);
            self.out.push_str("\\row\n");
        }
        self.out.push_str("\\pard ");
    }
}

/// The page border: the document's first `[Page Border]` with a line,
/// 12 pt outside the text, on all pages or — when the code stands behind
/// a hard page break — on all but the first (`\pgbrdropt2`).  RTF has no
/// fill for a page.
fn page_border_rtf(doc: &Document) -> String {
    let mut hpg = false;
    for e in doc.initial_codes.iter().chain(doc.els.iter()) {
        match e {
            El::Code(Code::HPg) => hpg = true,
            El::Code(Code::Fmt(crate::fmt::Fmt::PageBorder(Some(b)))) if b.line != LineStyle::None => {
                let mut s = String::new();
                match b.deco {
                    // (each side its own line, a shadow: linefill.rs; the colours need the colour table and stay black)
                    Some(d) => {
                        let shadow = if d.shadow.dir != 0 && d.shadow.width > 0 { "\\brdrsh" } else { "" };
                        for (side, k) in [("t", 2), ("l", 0), ("b", 3), ("r", 1)] {
                            if !d.sides[k].is_none() {
                                s.push_str(&format!("\\pgbrdr{side}{}{shadow}\\brsp240", crate::linefill::rtf_pen(&doc.line_defs, d.sides[k])));
                            }
                        }
                    }
                    None => {
                        for side in ["t", "l", "b", "r"] {
                            s.push_str(&format!("\\pgbrdr{side}{}\\brsp240", rtf_border(b.line)));
                        }
                    }
                }
                s.push_str(if hpg { "\\pgbrdropt2\n" } else { "\\pgbrdropt0\n" });
                return s;
            }
            _ => {}
        }
    }
    String::new()
}

/// Style and width of one cell border.
fn rtf_border(l: LineStyle) -> &'static str {
    match l {
        LineStyle::None => "\\brdrnone",
        LineStyle::Single => "\\brdrs\\brdrw10",
        LineStyle::Double => "\\brdrdb\\brdrw10",
        LineStyle::Dashed => "\\brdrdash\\brdrw10",
        LineStyle::Dotted => "\\brdrdot\\brdrw10",
        LineStyle::Thick => "\\brdrs\\brdrw30",
        LineStyle::ExtraThick => "\\brdrs\\brdrw60",
    }
}

fn attr_on(a: Attr) -> &'static str {
    match a {
        Attr::Bold => "\\b",
        Attr::Italic => "\\i",
        Attr::Underline => "\\ul",
        Attr::DblUnderline => "\\uldb",
        Attr::Outline => "\\outl",
        Attr::Shadow => "\\shad",
        Attr::SmallCaps => "\\scaps",
        Attr::Redline => "\\cf1",
        Attr::Strikeout => "\\strike",
        Attr::Superscript => "\\super",
        Attr::Subscript => "\\sub",
        Attr::Hidden => "\\v",
        _ => "",
    }
}

fn attr_off(a: Attr) -> &'static str {
    match a {
        Attr::Bold => "\\b0",
        Attr::Italic => "\\i0",
        Attr::Underline | Attr::DblUnderline => "\\ulnone",
        Attr::Outline => "\\outl0",
        Attr::Shadow => "\\shad0",
        Attr::SmallCaps => "\\scaps0",
        Attr::Redline => "\\cf0",
        Attr::Strikeout => "\\strike0",
        Attr::Superscript | Attr::Subscript => "\\nosupersub",
        Attr::Hidden => "\\v0",
        _ => "",
    }
}

/// The list table and the list override table for the paragraph number
/// definitions of a document: list n (from 1) is definition n, its nine
/// levels (the ninth as the eighth) with the number of level n at (n - 1)
/// half inches and the text behind a tab at the next, or right behind it.
fn list_tables(lists: &[(ParNumDef, [bool; 8])]) -> String {
    if lists.is_empty() {
        return String::new();
    }
    let mut s = String::from("{\\*\\listtable");
    for (n, (d, tab)) in lists.iter().enumerate() {
        s.push_str(&format!("{{\\list\\listtemplateid{}", n + 1));
        for k in 0..9usize {
            let l = &d.levels[k.min(7).min(d.levels.len().saturating_sub(1))];
            let nfc = match l.fmt {
                NumFmt::Decimal => 0,
                NumFmt::UpperRoman => 1,
                NumFmt::LowerRoman => 2,
                NumFmt::UpperLetter => 3,
                NumFmt::LowerLetter => 4,
                NumFmt::Bullet => 23,
                NumFmt::Decimal2 => 22,
            };
            // the pattern: its length, its characters, a level's number as the byte of the level
            let (mut text, mut places, mut len) = (String::new(), String::new(), 0);
            let mut it = l.text.chars().peekable();
            while let Some(c) = it.next() {
                len += 1;
                match (c, it.peek().and_then(|d| d.to_digit(10))) {
                    ('%', Some(m)) if (1..=9).contains(&m) && l.fmt != NumFmt::Bullet => {
                        it.next();
                        text.push_str(&format!("\\'{:02x}", m - 1));
                        places.push_str(&format!("\\'{len:02x}"));
                    }
                    _ => rtf_text(&mut text, &c.to_string()),
                }
            }
            let t = tab[k.min(7)];
            let (fi, li) = if t { (-720, (k as i32 + 1) * 720) } else { (0, k as i32 * 720) };
            s.push_str(&format!(
                "{{\\listlevel\\levelnfc{nfc}\\levelnfcn{nfc}\\leveljc0\\leveljcn0\\levelfollow{}\\levelstartat{}{{\\leveltext\\'{len:02x}{text};}}{{\\levelnumbers{places};}}\\fi{fi}\\li{li}}}",
                if t { 0 } else { 2 },
                l.start.max(1)
            ));
        }
        s.push_str(&format!("\\listid{}}}", n + 1));
    }
    s.push_str("}\n{\\*\\listoverridetable");
    for n in 1..=lists.len() {
        s.push_str(&format!("{{\\listoverride\\listid{n}\\listoverridecount0\\ls{n}}}"));
    }
    s.push_str("}\n");
    s
}

/// The document as RTF (Unicode-escaped, readable by Word, WordPad, LibreOffice).
pub fn to_rtf(doc: &Document) -> String {
    // (margins set at the top of the document: the margins of the page;
    // a table that fills the margins stands between them)
    let set_up = crate::docxpage::page_setup(doc);
    let doc = set_up.as_ref().unwrap_or(doc);
    // counters as the text they show; a file name is a FILENAME field
    let counted = crate::counters::as_text(doc, false);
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
    let mut base = doc.init.font.clone();
    for e in &doc.initial_codes {
        if let El::Code(Code::Font(f)) = e {
            base = f.clone();
        }
    }
    let mut w = Rtf {
        doc,
        out: String::new(),
        fonts: vec![base.name.clone()],
        authors: vec![],
        attrs: AttrSet::default(),
        font: base.clone(),
        just: doc.init.justify,
        left: doc.init.left,
        right: doc.init.right,
        spacing: doc.init.line_spacing,
        tabs: doc.init.tabs.clone(),
        par: (0, 0, 0, 100),
        rev: None,
        colors: vec![],
        border: None,
        color: 0,
        lists: vec![],
        num: crate::styles::ListNum::default(),
        num_main: false,
        pnd_done: vec![],
        lead_num: None,
    };
    for e in &doc.initial_codes {
        if let El::Code(Code::ParNumDef(d)) = e {
            w.num.set_def(d);
        }
    }
    crate::borders::scan_para(&mut w.border, &doc.initial_codes);
    for e in &doc.initial_codes {
        if let El::Code(c) = e {
            match c {
                Code::Just(j) => w.just = *j,
                Code::LRMargin { left, right } => {
                    w.left = *left;
                    w.right = *right
                }
                Code::LineSpacing(s) => w.spacing = *s,
                Code::TabSet(t) => w.tabs = t.clone(),
                _ => {}
            }
        }
    }
    // headers and footers first (RTF wants them at the section start), one
    // of a kind for every page or for the odd or even ones.  With
    // \facingp LibreOffice shows a \header on odd pages only: it stands
    // only where odd and even pages differ, and one for every page is then
    // written for both sides
    let mut hf = String::new();
    let heads = |f: &dyn Fn(u8, Occurrence) -> bool| doc.els.iter().any(|e| matches!(e, El::Code(Code::HeadFoot { which, occ, .. }) if *which < HF_WATERMARK && f(*which, *occ)));
    let facing = heads(&|_, o| matches!(o, Occurrence::Odd | Occurrence::Even));
    let mut done: Vec<(bool, &str)> = vec![];
    for e in &doc.els {
        if let El::Code(Code::HeadFoot { which, occ, els }) = e {
            // RTF has no place for a watermark
            if *occ == Occurrence::Discontinue || *which >= HF_WATERMARK {
                continue;
            }
            let kind = if *which < 2 { "header" } else { "footer" };
            let sides: &[&str] = match occ {
                Occurrence::Odd => &["r"],
                Occurrence::Even => &["l"],
                _ if facing => &["r", "l"],
                _ => &[""],
            };
            let own = heads(&|w, o| o == Occurrence::Even && (w < 2) == (*which < 2));
            let sides: Vec<&str> = sides.iter().copied().filter(|s| !done.contains(&(*which < 2, *s)) && !(*occ == Occurrence::Every && *s == "l" && own)).collect();
            if sides.is_empty() {
                continue;
            }
            done.extend(sides.iter().map(|s| (*which < 2, *s)));
            let saved = std::mem::take(&mut w.out);
            w.els(els, false);
            let body = std::mem::replace(&mut w.out, saved);
            for side in sides {
                hf.push_str(&format!("{{\\{kind}{side}\\pard\\plain {body}\\par}}\n"));
            }
        }
    }
    for e in &doc.initial_codes {
        if let El::Code(Code::Fmt(crate::fmt::Fmt::Color(r, g, b))) = e {
            w.color = crate::pcolor::rgb(*r, *g, *b);
        }
    }
    let st = w.char_state();
    w.out.push_str(&st);
    w.num_main = true;
    w.els(&doc.els, false);
    let body = std::mem::take(&mut w.out);
    let tw = |v: i32| v as i64 * 1440 / 1200;
    let i = &doc.init;
    let mut s = String::from("{\\rtf1\\ansi\\ansicpg1252\\uc1\\deff0\n{\\fonttbl");
    for (k, f) in w.fonts.iter().enumerate() {
        let mut n = String::new();
        rtf_text(&mut n, f);
        s.push_str(&format!("{{\\f{k}\\fnil\\fcharset0 {n};}}"));
    }
    s.push_str("}\n{\\colortbl;\\red192\\green0\\blue0;");
    for c in &w.colors {
        s.push_str(&format!("\\red{}\\green{}\\blue{};", (c >> 16) & 255, (c >> 8) & 255, c & 255));
    }
    s.push_str("}\n");
    s.push_str(&list_tables(&w.lists));
    s.push_str("{\\*\\generator Blue Screen Writer 51;}\n");
    if !w.authors.is_empty() {
        s.push_str("{\\*\\revtbl {Unknown;}");
        for a in &w.authors {
            let mut n = String::new();
            rtf_text(&mut n, a);
            s.push_str(&format!("{{{n};}}"));
        }
        s.push_str("}\n");
    }
    let sm = &doc.summary;
    if !sm.descriptive_name.is_empty() || !sm.author.is_empty() {
        let mut t = String::new();
        rtf_text(&mut t, &sm.descriptive_name);
        let mut a = String::new();
        rtf_text(&mut a, &sm.author);
        s.push_str(&format!("{{\\info{{\\title {t}}}{{\\author {a}}}}}\n"));
    }
    // footnote and endnote numbering of the whole document: method
    // (numbers, letters, characters), numbers restarting on each page,
    // the first number; footnotes at the bottom or below the text
    let (fo, fstart) = crate::notes::document_wide(doc, false);
    let (eo, estart) = crate::notes::document_wide(doc, true);
    let mut notes = format!("{}\\aenddoc\\ftnn{}\\aftnn{}", if fo.bottom { "\\ftnbj" } else { "\\ftntj" }, ["ar", "alc", "chi"][fo.method.min(2) as usize], ["ar", "alc", "chi"][eo.method.min(2) as usize]);
    if fo.per_page {
        notes.push_str("\\ftnrstpg");
    }
    if fstart > 1 {
        notes.push_str(&format!("\\ftnstart{fstart}"));
    }
    if estart > 1 {
        notes.push_str(&format!("\\aftnstart{estart}"));
    }
    // the page number the document starts with, how it is written, and
    // Center Pages
    {
        let (n, m, centre) = crate::fmtdocx::start_numbering(doc);
        if let Some(n) = n {
            notes.push_str(&format!("\\pgnstart{n}\\pgnstarts{n}\\pgnrestart"));
        }
        notes.push_str(["", "\\pgnlcltr", "\\pgnucltr", "\\pgnlcrm", "\\pgnucrm"][m as usize]);
        if centre {
            notes.push_str("\\vertalc");
        }
    }
    s.push_str(&format!(
        "\\paperw{}\\paperh{}\\margl{}\\margr{}\\margt{}\\margb{}{}{notes}\n",
        tw(i.page_width),
        tw(i.page_height),
        tw(i.left),
        tw(i.right),
        tw(i.top),
        tw(i.bottom),
        if facing { "\\facingp" } else { "" }
    ));
    s.push_str(&page_border_rtf(doc));
    s.push_str(&hf);
    s.push_str(&body);
    // (an empty last paragraph behind a list item is no item of the list)
    if body.ends_with("\\par\n") && body.rfind("\\pard").is_some_and(|p| body[p..].split(' ').next().is_some_and(|x| x.contains("\\ls"))) {
        s.push_str("\\pard");
    }
    s.push_str("\\par\n}");
    s
}

// ==================================================================== HTML

fn html_esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\u{a0}' => o.push_str("&nbsp;"),
            c => o.push(c),
        }
    }
    o
}

const HTML_TAGS: [(Attr, &str, &str); 8] = [
    (Attr::Bold, "<b>", "</b>"),
    (Attr::Italic, "<i>", "</i>"),
    (Attr::Underline, "<u>", "</u>"),
    (Attr::DblUnderline, "<u style=\"text-decoration-style:double\">", "</u>"),
    (Attr::Strikeout, "<s>", "</s>"),
    (Attr::Superscript, "<sup>", "</sup>"),
    (Attr::Subscript, "<sub>", "</sub>"),
    (Attr::SmallCaps, "<span style=\"font-variant:small-caps\">", "</span>"),
];

/// A run of paragraphs in one border stands in a `<div>` with that
/// border and fill: closes the open one and opens the wanted one.
fn border_div(open: &mut Option<crate::fmt::Border>, want: Option<crate::fmt::Border>) -> String {
    let want = want.filter(|b| !b.is_empty());
    if *open == want {
        return String::new();
    }
    let mut s = String::from(if open.is_some() { "</div>\n" } else { "" });
    if let Some(b) = want {
        let fill = if b.fill > 0 { format!("background:#{};", crate::fmt_build::gray_hex(b.fill).to_lowercase()) } else { String::new() };
        s.push_str(&format!("<div style=\"border:{};padding:2px 5px;{fill}\">\n", css_line(b.line)));
    }
    *open = want;
    s
}

/// One table line as a CSS border.
fn css_line(l: LineStyle) -> &'static str {
    match l {
        LineStyle::None => "none",
        LineStyle::Single => "1px solid #000",
        LineStyle::Double => "3px double #000",
        LineStyle::Dashed => "1px dashed #000",
        LineStyle::Dotted => "1px dotted #000",
        LineStyle::Thick => "2px solid #000",
        LineStyle::ExtraThick => "4px solid #000",
    }
}

struct Html<'a> {
    doc: &'a Document,
    notes: Vec<(NoteKind, String)>,
    base: FontSpec,
}

#[derive(Clone, PartialEq)]
struct Inline {
    attrs: AttrSet,
    font: FontSpec,
    rev: Option<bool>,
    link: Option<String>,
}

impl<'a> Html<'a> {
    fn open(&self, st: &Inline) -> String {
        let mut s = String::new();
        if let Some(u) = &st.link {
            s.push_str(&format!("<a href=\"{}\">", html_esc(u)));
        }
        match st.rev {
            Some(true) => s.push_str("<del>"),
            Some(false) => s.push_str("<ins>"),
            None => {}
        }
        let pct = size_pct(st.attrs);
        if st.font != self.base || pct != 100 || st.attrs.has(Attr::Redline) {
            let mut style = String::new();
            if st.font.name != self.base.name {
                style.push_str(&format!("font-family:'{}';", html_esc(&st.font.name)));
            }
            if st.font.size_cpt != self.base.size_cpt || pct != 100 {
                let pt = st.font.size_cpt as f64 * pct as f64 / 10000.0;
                style.push_str(&format!("font-size:{}pt;", (pt * 10.0).round() / 10.0));
            }
            if st.attrs.has(Attr::Redline) {
                style.push_str("color:#c00000;");
            }
            s.push_str(&format!("<span style=\"{style}\">"));
        }
        for (a, o, _) in HTML_TAGS {
            if st.attrs.has(a) {
                s.push_str(o);
            }
        }
        s
    }

    fn close(&self, st: &Inline) -> String {
        let mut s = String::new();
        for (a, _, c) in HTML_TAGS.iter().rev() {
            if st.attrs.has(*a) {
                s.push_str(c);
            }
        }
        let pct = size_pct(st.attrs);
        if st.font != self.base || pct != 100 || st.attrs.has(Attr::Redline) {
            s.push_str("</span>");
        }
        match st.rev {
            Some(true) => s.push_str("</del>"),
            Some(false) => s.push_str("</ins>"),
            None => {}
        }
        if st.link.is_some() {
            s.push_str("</a>");
        }
        s
    }

    /// Paragraphs of `els`; `state` carries attributes across paragraphs.
    fn els(&mut self, els: &[El], st: &mut Inline, just: &mut Justify, in_cell: bool) -> String {
        let mut out = String::new();
        // paragraph border in effect, and the one whose <div> is open
        let (mut border, mut border_open) = (None, None);
        if !in_cell {
            crate::borders::scan_para(&mut border, &self.doc.initial_codes);
        }
        let mut i = 0;
        let n = els.len();
        while i < n || (i == 0 && n == 0) {
            if i < n {
                if let El::Code(Code::TblDef { .. }) = els[i] {
                    if let Some(t) = crate::tables::parse(els, i) {
                        // lines, shading and options: a table without
                        // [Tbl Opt] / [Cell Lines] codes is written with a
                        // thin line around every cell; otherwise every cell
                        // states the lines it shows, a gray background when
                        // shaded and the cell spacing; header rows stand in
                        // <thead>; the position is a margin (or width:100%)
                        let opt = crate::tables::opt_at(els, t.def);
                        let look = crate::fmt_build::table_look(els, &t);
                        let px = |wpu: i32| {
                            let v = format!("{:.2}", wpu as f64 / 12.5);
                            format!("{}px", v.trim_end_matches('0').trim_end_matches('.'))
                        };
                        let place = match opt.pos {
                            TblPos::Left => String::new(),
                            TblPos::Right => String::from(";margin-left:auto;margin-right:0"),
                            TblPos::Center => String::from(";margin-left:auto;margin-right:auto"),
                            TblPos::Full => String::from(";width:100%"),
                            TblPos::Set(x) => format!(";margin-left:{}", px(x - self.doc.init.left)),
                        };
                        let padding = if opt.pad == TblOpt::default().pad { String::from("2px 6px") } else { format!("{} {} {} {}", px(opt.pad[2]), px(opt.pad[1]), px(opt.pad[3]), px(opt.pad[0])) };
                        let fill = crate::fmt_build::gray_hex(opt.gray);
                        let header = (opt.header_rows as usize).min(t.rows.len());
                        out.push_str(&format!("<table style=\"border-collapse:collapse{place}\">\n"));
                        use crate::tables::Slot;
                        let slots = t.slots(els);
                        for r in 0..t.rows.len() {
                            if header > 0 && r == 0 {
                                out.push_str("<thead>\n");
                            }
                            out.push_str("<tr>");
                            for c in 0..t.rows[r].len() {
                                let (a, b) = t.cell_range(els, r, c);
                                // joined cells: colspan / rowspan, the covered cells are left out
                                let (cols, rows) = match slots[r][c] {
                                    Slot::Normal => (1, 1),
                                    Slot::Anchor { cols, rows } => (cols, rows),
                                    Slot::Covered { .. } => continue,
                                };
                                let w = (c..c + cols).map(|k| t.cols.get(k).copied().unwrap_or(1200)).sum::<i32>() as f64 / 1200.0 * 96.0;
                                let mut span = String::new();
                                if cols > 1 {
                                    span.push_str(&format!(" colspan=\"{cols}\""));
                                }
                                if rows > 1 {
                                    span.push_str(&format!(" rowspan=\"{rows}\""));
                                }
                                let cell = look.area(r, c, cols, rows);
                                let mut border = String::from("border:1px solid #000");
                                if !look.is_plain() && cell.lines != [LineStyle::Single; 4] {
                                    border = ["left", "right", "top", "bottom"].iter().zip(cell.lines).map(|(side, l)| format!("border-{side}:{}", css_line(l))).collect::<Vec<_>>().join(";");
                                }
                                if cell.shade {
                                    border.push_str(&format!(";background-color:#{fill}"));
                                }
                                let mut j2 = *just;
                                let inner = self.els(&els[a..b], st, &mut j2, true);
                                let va = ["top", "middle", "bottom"][crate::math::cell_opt(els, &t, r, c).valign as usize];
                                out.push_str(&format!("<td{span} style=\"{border};padding:{padding};vertical-align:{va};width:{}px\">{inner}</td>", w.round()));
                            }
                            out.push_str("</tr>\n");
                            if header > 0 && r + 1 == header {
                                out.push_str(if header < t.rows.len() { "</thead>\n<tbody>\n" } else { "</thead>\n" });
                            }
                        }
                        if header > 0 && header < t.rows.len() {
                            out.push_str("</tbody>\n");
                        }
                        out.push_str("</table>\n");
                        i = t.off + 1;
                        if i < n && matches!(els[i], El::Code(Code::HRt)) {
                            i += 1;
                        }
                        continue;
                    }
                }
            }
            let mut j = i;
            while j < n && !matches!(els[j], El::Code(Code::HRt | Code::HPg | Code::TblDef { .. })) {
                j += 1;
            }
            if !in_cell {
                crate::borders::scan_para(&mut border, &els[i..j]);
                out.push_str(&border_div(&mut border_open, border));
            }
            // paragraph alignment / indent
            let mut pj = None;
            let mut indent = 0;
            let mut k = i;
            while k < j {
                match &els[k] {
                    El::Code(Code::Just(x)) => *just = *x,
                    El::Code(Code::Center | Code::CenterDot) => {
                        pj = Some(Justify::Center);
                        break;
                    }
                    El::Code(Code::FlushRight) => {
                        pj = Some(Justify::Right);
                        break;
                    }
                    El::Code(Code::Indent | Code::DblIndent) => indent += 1,
                    El::Code(Code::AttrOn(_) | Code::AttrOff(_) | Code::Font(_) | Code::LRMargin { .. } | Code::LineSpacing(_) | Code::TabSet(_) | Code::Bookmark(_)) => {}
                    _ => break,
                }
                k += 1;
            }
            let align = match pj.unwrap_or(*just) {
                Justify::Left => "",
                Justify::Center => "text-align:center;",
                Justify::Right => "text-align:right;",
                Justify::Full => "text-align:justify;",
                Justify::FullAll => "text-align:justify;text-align-last:justify;",
            };
            let ind = if indent > 0 { format!("margin-left:{}em;", indent * 2) } else { String::new() };
            let style = format!("{align}{ind}");
            let tag = if in_cell { "div" } else { "p" };
            if style.is_empty() {
                out.push_str(&format!("<{tag}>"));
            } else {
                out.push_str(&format!("<{tag} style=\"{style}\">"));
            }
            out.push_str(&self.open(st));
            let mut empty = true;
            let mut leading = true;
            for e in &els[i..j] {
                let mut next = st.clone();
                let mut emit = String::new();
                match e {
                    El::Ch(c) => {
                        emit = html_esc(&c.to_string());
                        leading = false;
                    }
                    El::Code(c) => match c {
                        Code::Tab | Code::Fmt(crate::fmt::Fmt::HardTab(_) | crate::fmt::Fmt::DecTab) => {
                            emit = "\t".into();
                            leading = false;
                        }
                        Code::Indent | Code::DblIndent if !leading => emit = "\t".into(),
                        Code::HardSpace => emit = "&nbsp;".into(),
                        Code::HardHyphen => emit = "\u{2011}".into(),
                        Code::SoftHyphen => emit = "&shy;".into(),
                        Code::AttrOn(a) => next.attrs.set(*a, true),
                        Code::AttrOff(a) => next.attrs.set(*a, false),
                        Code::Font(f) => next.font = f.clone(),
                        Code::RevOn { del, .. } => next.rev = Some(*del),
                        Code::RevOff { .. } => next.rev = None,
                        Code::Link(u) => next.link = Some(u.clone()),
                        Code::LinkEnd => next.link = None,
                        Code::Just(x) => *just = *x,
                        Code::Bookmark(b) => emit = format!("<a id=\"{}\"></a>", html_esc(b)),
                        Code::Comment(s) => emit = format!("<!-- {} -->", crate::comments::plain(s).replace("--", "- -")),
                        Code::Note { kind, els: nels } => {
                            let mut nst = Inline { attrs: AttrSet::default(), font: self.base.clone(), rev: None, link: None };
                            let mut nj = Justify::Left;
                            let body = self.els(nels, &mut nst, &mut nj, true);
                            self.notes.push((*kind, body));
                            let num = self.notes.iter().filter(|(k, _)| k == kind).count();
                            let (pre, label) = if *kind == NoteKind::Foot { ("fn", num.to_string()) } else { ("en", roman(num)) };
                            emit = format!("<sup><a href=\"#{pre}{num}\" id=\"{pre}ref{num}\">{label}</a></sup>");
                        }
                        _ => {}
                    },
                }
                if next != *st {
                    out.push_str(&self.close(st));
                    *st = next;
                    out.push_str(&self.open(st));
                }
                if !emit.is_empty() {
                    empty = false;
                    out.push_str(&emit);
                }
            }
            out.push_str(&self.close(st));
            if empty && !in_cell {
                out.push_str("<br>");
            }
            out.push_str(&format!("</{tag}>\n"));
            if j < n && matches!(els[j], El::Code(Code::HPg)) {
                out.push_str("<div style=\"page-break-after:always\"></div>\n");
            }
            if j >= n {
                break;
            }
            i = if matches!(els[j], El::Code(Code::TblDef { .. })) { j } else { j + 1 };
            if i >= n {
                break;
            }
        }
        out.push_str(&border_div(&mut border_open, None));
        let _ = self.doc;
        out
    }
}

fn roman(mut n: usize) -> String {
    let t = [(10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i")];
    let mut s = String::new();
    for (v, r) in t {
        while n >= v {
            s.push_str(r);
            n -= v;
        }
    }
    s
}

/// The document as a clean, self-contained UTF-8 HTML page (for e-mail).
pub fn to_html(doc: &Document) -> String {
    let baked = crate::tables::tblx::for_export(doc);
    let doc = &*baked;
    let mut base = doc.init.font.clone();
    let mut just = doc.init.justify;
    for e in &doc.initial_codes {
        match e {
            El::Code(Code::Font(f)) => base = f.clone(),
            El::Code(Code::Just(j)) => just = *j,
            _ => {}
        }
    }
    let mut h = Html { doc, notes: vec![], base: base.clone() };
    let mut st = Inline { attrs: AttrSet::default(), font: base.clone(), rev: None, link: None };
    let body = h.els(&doc.els, &mut st, &mut just, false);
    let title = if doc.summary.descriptive_name.is_empty() { "Document".to_string() } else { doc.summary.descriptive_name.clone() };
    let pt = base.size_cpt as f64 / 100.0;
    let mut s = format!(
        "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<title>{}</title>\n<style>\nbody {{ font-family: '{}', serif; font-size: {pt}pt; }}\np, div {{ margin: 0; white-space: pre-wrap; tab-size: 4; }}\n.notes {{ font-size: 90%; }}\n</style>\n</head>\n<body>\n",
        html_esc(&title),
        html_esc(&base.name)
    );
    s.push_str(&body);
    for (kind, pre) in [(NoteKind::Foot, "fn"), (NoteKind::End, "en")] {
        let list: Vec<&String> = h.notes.iter().filter(|(k, _)| *k == kind).map(|(_, b)| b).collect();
        if list.is_empty() {
            continue;
        }
        let ty = if kind == NoteKind::End { " type=\"i\"" } else { "" };
        s.push_str(&format!("<hr>\n<ol class=\"notes\"{ty}>\n"));
        for (k, b) in list.iter().enumerate() {
            s.push_str(&format!("<li id=\"{pre}{}\">{b} <a href=\"#{pre}ref{}\">↩</a></li>\n", k + 1, k + 1));
        }
        s.push_str("</ol>\n");
    }
    s.push_str("</body>\n</html>\n");
    s
}

// ============================================================= plain text

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextEnc {
    Utf8,
    Win1252,
    Dos850,
    Win1251,
}

impl TextEnc {
    pub const ALL: [TextEnc; 4] = [TextEnc::Utf8, TextEnc::Win1252, TextEnc::Dos850, TextEnc::Win1251];
    pub fn name(self) -> &'static str {
        match self {
            TextEnc::Utf8 => "UTF-8",
            TextEnc::Win1252 => "Windows-1252 (Western)",
            TextEnc::Dos850 => "DOS 850",
            TextEnc::Win1251 => "Windows-1251 (Cyrillic)",
        }
    }
}

/// Simple substitutes for characters a code page lacks.
fn fallback(c: char) -> &'static str {
    match c {
        '“' | '”' | '„' | '«' | '»' | '‟' => "\"",
        '‘' | '’' | '‚' | '‹' | '›' => "'",
        '–' | '—' | '‑' | '−' => "-",
        '…' => "...",
        '€' => "EUR",
        '\u{a0}' | '\u{202f}' | '\u{2009}' => " ",
        '•' => "*",
        '™' => "(TM)",
        '\u{ad}' => "",
        _ => "?",
    }
}

/// Encode text for a code page; returns the bytes and how many characters
/// had to be replaced.
pub fn encode(s: &str, enc: TextEnc) -> (Vec<u8>, usize) {
    if enc == TextEnc::Utf8 {
        return (s.as_bytes().to_vec(), 0);
    }
    let table: Vec<char> = (0x80u8..=0xFF)
        .map(|b| match enc {
            TextEnc::Dos850 => crate::fileio::CP850_HIGH.chars().nth((b - 0x80) as usize).unwrap_or('?'),
            TextEnc::Win1251 => crate::rtf::decode_byte(b, 1251),
            _ => crate::rtf::decode_byte(b, 1252),
        })
        .collect();
    let mut out = Vec::with_capacity(s.len());
    let mut lost = 0;
    for c in s.chars() {
        if (c as u32) < 0x80 {
            out.push(c as u8);
        } else if let Some(k) = table.iter().position(|&t| t == c) {
            out.push(0x80 + k as u8);
        } else {
            let f = fallback(c);
            if f == "?" {
                lost += 1;
            }
            for fc in f.chars() {
                match table.iter().position(|&t| t == fc) {
                    Some(k) if (fc as u32) >= 0x80 => out.push(0x80 + k as u8),
                    _ => out.push(fc as u8),
                }
            }
        }
    }
    (out, lost)
}

/// The document as plain text with CR/LF line ends in the given encoding.
pub fn to_text(doc: &Document, enc: TextEnc) -> (Vec<u8>, usize) {
    let counted = crate::counters::as_text(doc, true);
    let doc = counted.as_ref().unwrap_or(doc);
    let s = doc.plain_text(0, doc.len()).replace('\n', "\r\n");
    encode(&s, enc)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Document {
        let mut d = Document::from_text("Grüße „Welt“ — Привет\nZweite Zeile\tTab");
        d.els.insert(0, El::Code(Code::AttrOn(Attr::Bold)));
        d.els.insert(6, El::Code(Code::AttrOff(Attr::Bold)));
        d.els.insert(0, El::Code(Code::Just(Justify::Center)));
        d.els.push(El::Code(Code::Note { kind: NoteKind::Foot, els: "Fußnote".chars().map(El::Ch).collect() }));
        d.els.push(El::Code(Code::Link("https://example.org/?a=1&b=2".into())));
        d.els.extend("Link".chars().map(El::Ch));
        d.els.push(El::Code(Code::LinkEnd));
        d
    }

    #[test]
    fn rtf_roundtrip_through_reader() {
        let mut d = sample();
        d.els.push(El::Code(Code::HRt));
        let mut t = crate::tables::new_table(2, 1, 4800);
        let k = t.iter().position(|e| *e == El::Code(Code::Cell)).unwrap();
        t.insert(k + 1, El::Ch('A'));
        d.els.extend(t);
        let r = to_rtf(&d);
        assert!(r.starts_with("{\\rtf1"));
        assert_eq!(r.matches('{').count() - r.matches("\\{").count(), r.matches('}').count() - r.matches("\\}").count(), "{r}");
        let d2 = crate::rtf::read(r.as_bytes()).unwrap();
        let txt = d2.plain_text(0, d2.len());
        assert!(txt.contains("Grüße „Welt“ — Привет"), "{txt:?}\n{r}");
        assert!(txt.contains("LinkA") || txt.contains("Link\nA") || txt.contains("A"), "{txt:?}");
        assert!(d2.els.contains(&El::Code(Code::AttrOn(Attr::Bold))));
        assert!(d2.els.iter().any(|e| matches!(e, El::Code(Code::Note { .. }))));
        assert!(d2.els.iter().any(|e| matches!(e, El::Code(Code::TblDef { .. }))), "{:?}", d2.els);
    }

    #[test]
    fn html_clean() {
        let h = to_html(&sample());
        assert!(h.contains("<meta charset=\"utf-8\">"));
        assert!(h.contains("<p style=\"text-align:center;\"><b>Grüße</b>"), "{h}");
        assert!(h.contains("<a href=\"https://example.org/?a=1&amp;b=2\">Link</a>"), "{h}");
        assert!(h.contains("id=\"fn1\"><div>Fußnote"), "{h}");
        assert_eq!(h.matches("<b>").count(), h.matches("</b>").count());
    }

    #[test]
    fn encodings() {
        let d = Document::from_text("Grüße „x“ €\nЖ");
        let (b, lost) = to_text(&d, TextEnc::Win1252);
        assert_eq!(lost, 1); // Ж
        assert_eq!(crate::fileio::decode_1252(&b), "Grüße „x“ €\r\n?");
        let (b, _) = to_text(&d, TextEnc::Dos850);
        assert_eq!(crate::fileio::decode_cp(&b, crate::fileio::CP850_HIGH), "Grüße \"x\" EUR\r\n?");
        let (b, lost) = to_text(&Document::from_text("Жена «да»"), TextEnc::Win1251);
        assert_eq!(lost, 0);
        assert_eq!(b[0], 0xC6);
        let (b, _) = to_text(&d, TextEnc::Utf8);
        assert_eq!(String::from_utf8(b).unwrap(), "Grüße „x“ €\r\nЖ");
    }
}
