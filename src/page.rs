//! Physical page model: positioned text runs per page, computed from the
//! layout.  Used by View Document, printing and PDF.

use crate::doc::*;
use crate::layout::{Layout, LineEnd};
use crate::smallcaps::Form;

#[derive(Clone, Debug)]
pub struct Run {
    /// x of the first glyph, WPU from the left paper edge
    pub x: i32,
    /// baseline, WPU from the top paper edge
    pub y: i32,
    pub text: Vec<char>,
    /// advance of each char in WPU (incl. justification spacing)
    pub adv: Vec<i32>,
    pub font: String,
    /// size in centi-points after attribute scaling
    pub size_cpt: u32,
    pub attrs: AttrSet,
    /// Ink: 0 is black, anything else that gray level (watermarks).
    pub gray: u8,
    /// Print colour `0xRRGGBB` ([Color]; 0 = black).  Gray and redline
    /// come before it.
    pub color: u32,
    /// Page Mode: the document element behind each character (`NO_EL` for
    /// a character that has none); empty for text that is not the
    /// document's own (headers, notes, page numbers, dot leaders).
    pub els: Vec<u32>,
}

/// `Run::els`: a character no document element stands for.
pub const NO_EL: u32 = u32::MAX;

/// Gray level of watermark text: about 25 % black.
pub const WATERMARK_GRAY: u8 = 191;

#[derive(Clone, Debug, Default)]
pub struct Page {
    pub number: u32,
    pub width: i32,
    pub height: i32,
    pub runs: Vec<Run>,
    /// Filled rectangles (x, y, w, h) in WPU — rules, footnote separator.
    pub rules: Vec<(i32, i32, i32, i32)>,
    /// Pictures and gray fills (graphics boxes), drawn below rules and text.
    pub images: Vec<crate::raster::Placed>,
}

/// To the nearest whole number, halves away from nothing, the same on
/// every machine (the `round` of one C library takes 0.49999999999999994
/// for a half and gives 1: a word printed one unit further right there).
pub(crate) fn rnd(x: f64) -> f64 {
    let t = x.trunc();
    if (x - t).abs() >= 0.5 { t + x.signum() } else { t }
}

/// Lay out nested text (header, footer, note) and return its runs placed
/// with their top at `y_top`, plus the height used.
pub fn nested_runs(doc: &Document, els: &[El], m: &dyn crate::layout::Metrics, y_top: i32) -> (Vec<Run>, i32) {
    let (p, h) = nested_page(doc, els, m, y_top);
    (p.runs, h)
}

/// A line or picture of nested text that belongs on the page: not one as
/// high as the endless page the text is laid out on (a vertical line
/// "full page", a page border).
/// Is the element a hard space (Home, Space)?
fn hard_space(doc: &Document, el: usize) -> bool {
    matches!(doc.els.get(el), Some(El::Code(Code::HardSpace)))
}

fn nested_fits((_, _, _, h): (i32, i32, i32, i32)) -> bool {
    h < 100 * 1200
}

/// `nested_runs` with what is drawn besides the text: graphics lines, the
/// lines of tables and borders, pictures and shading (in `rules` and
/// `images` of the page returned; 5.1 prints a line in a header).
pub fn nested_page(doc: &Document, els: &[El], m: &dyn crate::layout::Metrics, y_top: i32) -> (Page, i32) {
    let mut d = crate::layout::nest_doc(doc, els);
    // (laid out where it prints: an advance to a line in it goes to that
    // place on the page, as in 5.1, never below the bottom margin)
    d.init.top = y_top;
    d.init.page_height = i32::MAX / 4;
    let l = crate::layout::with_start(vec![], || crate::layout::nest_layout(doc, &d, m));
    // (the room of its lines: a table's lines and spacing in it, `line_slots`)
    let slots = crate::layout::line_slots(&l, crate::layout::block_lines(&l));
    let start = slots.first().map_or(y_top, |s| s.0);
    let h: i32 = slots.iter().map(|s| s.1).sum::<i32>() + (start - y_top).max(0);
    let pages = crate::layout::with_start(vec![], || build_pages(&d, &l, m));
    let mut out = Page::default();
    for p in pages {
        for mut r in p.runs {
            r.els = vec![];
            out.runs.push(r);
        }
        out.rules.extend(p.rules.into_iter().filter(|r| nested_fits(*r)));
        out.images.extend(p.images.into_iter().filter(|i| nested_fits(i.clip)));
    }
    (out, h)
}

/// Nested text line by line (a footnote, which may be split between
/// pages): the height of every line and its runs, placed with the top of
/// the line at 0.
fn nested_lines(doc: &Document, els: &[El], m: &dyn crate::layout::Metrics, room: i32) -> Vec<(i32, Vec<Run>, Vec<(i32, i32, i32, i32)>)> {
    let mut d = crate::layout::nest_doc(doc, els);
    d.init.top = 0;
    d.init.page_height = i32::MAX / 4;
    let l = crate::layout::with_start(vec![], || crate::layout::layout(&d, m));
    let n = crate::layout::block_lines(&l);
    // (each line with the room it takes: a table's lines and spacing, and
    // a row of cells with more than one line in one piece: `note_slots`)
    let slots = crate::layout::note_slots_in(&l, n, room);
    let mut out: Vec<(i32, Vec<Run>, Vec<(i32, i32, i32, i32)>)> = slots.iter().map(|s| (s.1, vec![], vec![])).collect();
    for p in crate::layout::with_start(vec![], || build_pages(&d, &l, m)) {
        for mut r in p.runs {
            let k = slots.partition_point(|s| s.0 <= r.y).saturating_sub(1);
            if let Some(o) = out.get_mut(k) {
                r.y -= slots[k].0;
                r.els = vec![];
                o.1.push(r);
            }
        }
        // (a graphics line, the lines of a table in the note: a thin
        // line lying flat goes with the line of text it stands in, one at
        // the border of two with the upper one, so that a row keeps its
        // bottom line; a line going down and a filled area are cut into
        // the part beside each line of text, so that a note split between
        // two pages draws on each page what belongs to its part)
        for (x, y, w, h) in p.rules.into_iter().filter(|r| nested_fits(*r)) {
            if slots.is_empty() {
                continue;
            }
            if h <= w && h < 100 {
                let k = slots.partition_point(|s| s.0 < y).saturating_sub(1);
                out[k].2.push((x, y - slots[k].0, w, h));
                continue;
            }
            let last = slots.len() - 1;
            for (k, s) in slots.iter().enumerate() {
                let top = if k == 0 { y } else { y.max(s.0) };
                let bottom = if k == last { y + h } else { (y + h).min(s.0 + s.1) };
                if bottom > top {
                    out[k].2.push((x, top - s.0, w, bottom - top));
                }
            }
        }
    }
    out
}

/// The document as printed: the endnotes as text, at the
/// `[Endnote Placement]` codes and at the end (notes.rs).
pub fn print_document(doc: &Document, layout: &Layout) -> Option<Document> {
    crate::notes::print_document(doc, layout, true)
}

/// … with every endnote at the end, behind all elements of the document
/// (Page Mode: the elements keep their places).
pub fn print_document_at_end(doc: &Document, layout: &Layout) -> Option<Document> {
    crate::notes::print_document(doc, layout, false)
}

fn scaled(attrs: AttrSet, base: u32) -> u32 {
    crate::fontsetup::scaled(attrs, base)
}

/// ^B in headers/footers prints the page number; the numbers of 6.x
/// (`[Chap Num Disp]` …, `[Insert Pg Num]`) print as they are on the page.
fn substitute_page_number(els: &[El], info: &crate::fmt::PageInfo) -> Vec<El> {
    use crate::fmt::{Fmt, NumOp};
    let mut v = vec![];
    for e in els {
        match e {
            El::Ch('\u{2}') => v.extend(info.num_text().chars().map(El::Ch)),
            El::Code(Code::Fmt(Fmt::PgNum { which, op: NumOp::Disp })) => v.extend(info.text(*which).chars().map(El::Ch)),
            El::Code(Code::Fmt(Fmt::InsertPgNum(style))) => v.extend(info.fill(style).chars().map(El::Ch)),
            other => v.push(other.clone()),
        }
    }
    v
}

/// The numbers shown in the text (`[Insert Pg Num]`, `[Pg Num Disp]`,
/// `[Chap Num Disp]` …) as they are where each stands.
pub fn shown_numbers(doc: &Document, layout: &Layout) -> std::collections::HashMap<usize, String> {
    use crate::fmt::{Fmt, NumOp, NumState};
    let mut out = std::collections::HashMap::new();
    if !doc.els.iter().any(|e| matches!(e, El::Ch('\u{2}') | El::Code(Code::Fmt(Fmt::InsertPgNum(_) | Fmt::PgNum { op: NumOp::Disp, .. })))) {
        return out;
    }
    let mut ns = NumState::start(doc);
    for l in &layout.lines {
        for k in l.start..l.end.min(doc.els.len()) {
            match &doc.els[k] {
                El::Code(Code::Fmt(Fmt::InsertPgNum(style))) => {
                    out.insert(k, ns.fill(style, l.page));
                }
                El::Code(Code::Fmt(Fmt::PgNum { which, op: NumOp::Disp })) => {
                    out.insert(k, ns.text(*which, l.page));
                }
                El::Code(c) => ns.apply(c, l.page),
                // ^B of 5.1 in the text
                El::Ch('\u{2}') => {
                    out.insert(k, ns.fill("\u{2}", l.page));
                }
                _ => {}
            }
        }
    }
    out
}


pub fn build_pages(doc: &Document, layout: &Layout, m: &dyn crate::layout::Metrics) -> Vec<Page> {
    // delayed codes in place, binding width in the margins (pagex.rs)
    if let Some(pages) = crate::pagex::build_pages(doc, m) {
        return pages;
    }
    // Page Mode asks for the pages on screen only (never for nested text)
    let only = crate::pagemode::take_range();
    // styles and paragraph numbers print expanded
    if let Some(flat) = crate::styles::flat_document(doc) {
        // (Page Mode with a collapsed outline: outline.rs)
        let _folded = crate::outline::for_flat(doc, &flat);
        let l = crate::layout::layout_flat(&flat, m);
        let mut pages = build_pages_flat(&flat, &l, m, only);
        crate::pagemode::remap_flat(doc, &mut pages);
        return pages;
    }
    build_pages_flat(doc, layout, m, only)
}

/// Ink of the shadow copy behind [Shadow] text: half black.
pub const SHADOW_GRAY: u8 = 128;

/// Attributes the way the printer gets them, alike for every way out
/// (Windows printing and PDF, the built-in PDF writer, the Mac, View
/// Document): `[SM CAP]` text as capitals, the small letters as smaller
/// capitals (those the font has of its own keep the attribute, and each way
/// out draws their glyphs: `smallcaps.rs`); `[SHADW]` text with a gray copy of itself a little to the
/// right and below, behind it (as WordPerfect prints shadow on a printer
/// that has no shadow of its own).  Pages that have been through it do not
/// change again.
pub fn print_effects(pages: &mut [Page]) {
    for p in pages {
        if !p.runs.iter().any(|r| r.attrs.shaped() || r.attrs.has(Attr::Shadow)) {
            continue;
        }
        let mut out = Vec::with_capacity(p.runs.len() + 4);
        for r in std::mem::take(&mut p.runs) {
            for mut r in small_caps(r, true) {
                if r.attrs.has(Attr::Shadow) {
                    // (about 1/16 of the size: 0.01" at 12 point)
                    let off = (r.size_cpt as i32 / 6 / 16).max(3);
                    let mut sh = r.clone();
                    sh.x += off;
                    sh.y += off;
                    sh.gray = SHADOW_GRAY;
                    for a in [Attr::Shadow, Attr::Underline, Attr::DblUnderline, Attr::Strikeout, Attr::Redline] {
                        sh.attrs.set(a, false);
                    }
                    sh.els = vec![NO_EL; sh.text.len()];
                    out.push(sh);
                    r.attrs.set(Attr::Shadow, false);
                }
                out.push(r);
            }
        }
        p.runs = out;
    }
}

/// A run in small capitals cut into pieces of capitals at the full size
/// and of small letters made capitals at 4/5 of it; each piece keeps its
/// characters where they were.  `own`: letters the font has small capitals
/// for stay as they are, in pieces that keep the attribute; so do figures
/// that are not the font's usual ones (`[Num Form]`).
pub fn small_caps(r: Run, own: bool) -> Vec<Run> {
    if !r.attrs.shaped() {
        return vec![r];
    }
    let mut out: Vec<Run> = vec![];
    let mut x = r.x;
    for (k, &ch) in r.text.iter().enumerate() {
        let form = match crate::pagerender::shape(&r.font, r.attrs, ch) {
            Form::Glyph(_) if !own => crate::smallcaps::form(ch, None, &|_| Some(1.0)),
            f => f,
        };
        let adv = r.adv.get(k).copied().unwrap_or(0);
        let keep = matches!(form, Form::Glyph(_));
        let (up, size) = match form {
            Form::Shrunk(v) => (v, r.size_cpt * 4 / 5),
            _ => (vec![(ch, 0.0)], r.size_cpt),
        };
        let el = r.els.get(k).copied();
        let same = out.last().is_some_and(|l| l.size_cpt == size && l.attrs.shaped() == keep);
        if !same {
            let mut n = r.clone();
            if !keep {
                n.attrs.set(Attr::SmallCaps, false);
                n.attrs.0 &= !AttrSet::FORMS;
            }
            (n.x, n.size_cpt, n.text, n.adv, n.els) = (x, size, vec![], vec![], vec![]);
            out.push(n);
        }
        let l = out.last_mut().unwrap();
        // (a letter that is two capitals: they share its room)
        let place = |j: usize| up.get(j).map_or(adv, |p| rnd(p.1 * adv as f64) as i32);
        for (j, u) in up.iter().enumerate() {
            l.text.push(u.0);
            l.adv.push(place(j + 1) - place(j));
            if let Some(e) = el.filter(|_| !r.els.is_empty()) {
                l.els.push(e);
            }
        }
        x += adv;
    }
    out
}

/// `only`: the pages (first, last; 1-based) whose text is wanted — the
/// others come out with their size, lines and numbers but without the text.
fn build_pages_flat(doc: &Document, layout: &Layout, m: &dyn crate::layout::Metrics, only: Option<(u32, u32)>) -> Vec<Page> {
    // … except lines of table header rows, which repeat on later pages
    let mut repeated: std::collections::HashSet<usize> = Default::default();
    if only.is_some() {
        for rp in &layout.tbl_repeats {
            for v in rp.first_v..=rp.last_v {
                if let Some(crate::layout::VRow::Lines(ls)) = layout.vrows.get(v) {
                    repeated.extend(ls.iter().copied());
                }
            }
        }
    }
    let init = &doc.init;
    let mut pages: Vec<Page> = Vec::new();
    // walk the document state alongside the lines
    let mut font = init.font.clone();
    let mut just = init.justify;
    let mut right = init.right;
    let mut left = init.left;
    let mut bottom = init.bottom;
    let mut pgnum_pos: u8 = 0;
    let mut page_offset: i64 = 0; // [Pg Num:n] adjustments
    for e in doc.initial_codes.iter().chain(&doc.nest_start) {
        if let El::Code(c) = e {
            match c {
                Code::Font(f) => font = f.clone(),
                Code::Just(j) => just = *j,
                Code::LRMargin { left: l, right: r } => {
                    left = *l;
                    right = *r
                }
                Code::PageNumberPos(p) => pgnum_pos = *p,
                _ => {}
            }
        }
    }
    let mut attrs = AttrSet::default();
    // (a note behind `[SMALL][Ftn Opt][small]` starts with the attribute)
    for e in &doc.nest_start {
        if let El::Code(Code::AttrOn(a)) = e {
            attrs.set(*a, true);
        }
    }
    for e in doc.initial_codes.iter().chain(&doc.nest_start) {
        if let El::Code(Code::Fmt(f)) = e {
            attrs.follow(f);
        }
    }
    let mut scan = 0usize; // next element whose code effects are applied
    // Format codes of fmt.rs (underline mode, justification limits, …)
    let infos = crate::fmt::page_infos(doc, layout);
    let shown = shown_numbers(doc, layout);
    let counted = if crate::counters::any(&doc.els) { crate::counters::shown(doc, &doc.els) } else { Default::default() };
    let mut fxs = crate::fmt::FmtState::default();
    for e in &doc.initial_codes {
        if let El::Code(Code::Fmt(f)) = e {
            fxs.apply(f);
        }
    }
    let page_size = |n: u32| crate::fmtlayout::paper_size(init, layout.page_paper.get(n as usize - 1).unwrap_or(&None));
    // per line: its page and the runs it gave (for repeated table headers)
    let mut line_runs: Vec<(usize, usize, usize)> = Vec::with_capacity(layout.lines.len());
    for line in &layout.lines {
        while pages.len() < line.page as usize {
            let n = pages.len() as u32 + 1;
            let (w, h) = page_size(n);
            pages.push(Page { number: n, width: w, height: h, runs: vec![], rules: vec![], images: vec![] });
        }
        // apply codes up to the line start
        while scan < line.start {
            if let El::Code(c) = &doc.els[scan] {
                match c {
                    Code::Font(f) => font = f.clone(),
                    Code::Just(j) => just = *j,
                    Code::LRMargin { left: l, right: r } => {
                        left = *l;
                        right = *r
                    }
                    Code::TBMargin { bottom: b, .. } => bottom = *b,
                    Code::AttrOn(a) => attrs.set(*a, true),
                    Code::AttrOff(a) => attrs.set(*a, false),
                    Code::PageNumberPos(p) => pgnum_pos = *p,
                    Code::PageNumber(n) => page_offset = *n as i64 - line.page as i64,
                    Code::Fmt(f) => {
                        fxs.apply(f);
                        attrs.follow(f);
                    }
                    _ => {}
                }
            }
            scan += 1;
        }
        if only.is_some_and(|(a, b)| line.page < a || line.page > b) && !repeated.contains(&line_runs.len()) {
            // no runs for this line, just what its codes change for the
            // lines after it
            for e in &doc.els[line.start..line.end] {
                match e {
                    El::Code(Code::AttrOn(a)) => attrs.set(*a, true),
                    El::Code(Code::AttrOff(a)) => attrs.set(*a, false),
                    El::Code(Code::Font(f)) => font = f.clone(),
                    El::Code(Code::Fmt(crate::fmt::Fmt::DropCap { .. } | crate::fmt::Fmt::Adv(..))) => {}
                    El::Code(Code::Fmt(f)) => {
                        fxs.apply(f);
                        attrs.follow(f);
                    }
                    _ => {}
                }
            }
            line_runs.push((line.page as usize - 1, 0, 0));
            for e in &doc.els[scan.max(line.start).min(line.end)..line.end] {
                // (codes that stand in the line count for the lines after
                // it: a [Just] at the start of a paragraph held for its
                // first line only)
                match e {
                    El::Code(Code::Just(j)) => just = *j,
                    El::Code(Code::PageNumberPos(p)) => pgnum_pos = *p,
                    El::Code(Code::PageNumber(n)) => page_offset = *n as i64 - line.page as i64,
                    _ => {}
                }
            }
            scan = scan.max(line.end);
            continue;
        }
        let page = &mut pages[line.page as usize - 1];
        let first_run = page.runs.len();
        let _ = (left, bottom);
        // baseline ≈ top + 0.8 × line height (single spacing component)
        // (a taller font later in the line pushes the baseline down, never into the line above)
        let base_h = ((font.size_cpt as i64 * 12 / 72) as i32).max(line.tall.min(line.height));
        // (the line stands where its advance codes put it: `line.y` and
        // `line.adv` are from `layout::adv_place`)
        let base0 = if crate::gfx::line_has_char_box(doc, line) { line.y + line.height - base_h / 5 } else { line.y + base_h * 4 / 5 };
        let mut baseline = base0;
        // full justification: distribute slack over spaces on soft lines
        let rm = line.right;
        let _ = right;
        let mut extra_per_space = 0f64;
        // (between the letters of words, where a limit of [Just Lim] holds
        // the spaces; the last character before a space and the last of
        // the line get none)
        let mut extra_per_letter = 0f64;
        // (the spaces that get it: behind this element only)
        let mut stretch_after: Option<usize> = None;
        // lines in visual (right-to-left) order: glyphs are placed one by one
        let rtl_line = crate::bidi::line_has_rtl(&line.cells);
        // Japanese paragraph? (decided on the first CJK character)
        let mut line_jp: Option<bool> = None;
        // (Full, All Lines: the last line of a paragraph too, however short)
        // (a [Just] code before the first character of the line counts for it)
        let first_el = line.cells.first().map_or(line.start, |c| c.el).clamp(line.start, line.end);
        let line_just = doc.els[line.start..first_el].iter().rev().find_map(|e| if let El::Code(Code::Just(j)) = e { Some(*j) } else { None }).unwrap_or(just);
        let all_lines = line_just == Justify::FullAll && matches!(line.term, LineEnd::Hard | LineEnd::HardPage | LineEnd::Eof);
        // (the last line of a paragraph only shrinks, when it took in
        // more than fits)
        let soft = line.term == LineEnd::Soft || all_lines;
        if matches!(line_just, Justify::Full | Justify::FullAll) && !rtl_line {
            let last_nonspace = line.cells.iter().rposition(|c| c.ch != ' ');
            if let Some(ln) = last_nonspace {
                let last = &line.cells[ln];
                // (the hyphen of a hyphenated word prints behind the text
                // of the line: 2.0.9 measured the one of hyphenation from
                // in front of the word's last letter, and such a line
                // ended a letter past the edge)
                // (in the font it prints in: 2.0.9 took the font of the
                // line start, and a line whose last word is in another
                // font ended short of the edge or past it)
                let lf = doc.els[line.start..last.el.min(line.end)].iter().rev().find_map(|e| if let El::Code(Code::Font(f)) = e { Some(f) } else { None }).unwrap_or(&font);
                let hyphen = line.hyph && last.ch == '-' && ln + 1 == line.cells.len();
                // (the word's last letter, in front of which the layout
                // ends a line it hyphenated itself)
                let letter = line.cells[..ln].last().filter(|c| hyphen && c.el == last.el && matches!(doc.els.get(c.el), Some(El::Ch(_))));
                let xpos = match letter {
                    Some(c) => line.paper_x(c.el) + m.width_in(lf, scaled(c.attrs, lf.size_cpt), c.attrs, c.ch),
                    None => line.paper_x(last.el),
                };
                let end = xpos + m.width_in(lf, scaled(last.attrs, lf.size_cpt), last.attrs, last.ch);
                // (a line with a right, centre or decimal tab or Tab Align
                // that is stretched: only the spaces behind its last tab
                // stretch, the text before and the aligned text keep their
                // places, as real 5.1 prints it, measured.  One that took in
                // more than fits shrinks all its spaces, those the layout
                // counted when it took the text in, and ends at the edge)
                let tab_after = line.tab_kinds.iter().any(|t| t.1 != crate::doc::TabKind::Left).then(|| line.tab_kinds.iter().map(|t| t.0).max()).flatten();
                stretch_after = tab_after.filter(|_| end <= rm);
                // (a hard space keeps its width, as 5.1 prints it, measured
                // by the layout review of round 2.0.14: only the spaces
                // between words take part)
                let spaces = line.cells[..ln].iter().filter(|c| c.ch == ' ' && !hard_space(doc, c.el) && stretch_after.is_none_or(|t| c.el > t)).count();
                // (a line that took in more than fits: its spaces shrink)
                if spaces > 0 && (end > rm || soft && end < rm) {
                    extra_per_space = (rm - end) as f64 / spaces as f64;
                    // [Just Lim]: spaces stretch at most to expand %
                    // (a [Just Lim] in front of the line's first character is
                    // in force for this line already)
                    let (compress, expand) = doc.els[line.start.min(doc.els.len())..line.end.min(doc.els.len())]
                        .iter()
                        .take_while(|e| matches!(e, El::Code(_)))
                        .filter_map(|e| if let El::Code(Code::Fmt(crate::fmt::Fmt::JustLim { compress, expand })) = e { Some((*compress, *expand)) } else { None })
                        .last()
                        .unwrap_or(fxs.just_lim);
                    let sw = m.width(&font, font.size_cpt, ' ') as f64;
                    // (a line with centred or flush right text is placed by
                    // it and not stretched: real 5.1 prints the first line
                    // of a wrapped centred heading centred under Full
                    // justification, measured)
                    let aligned = doc.els[line.start..line.end.min(doc.els.len())].iter().any(|e| matches!(e, El::Code(Code::Center | Code::CenterDot | Code::FlushRight | Code::FlushRightDot)));
                    // (a line that does not wrap, under Full, All Lines,
                    // stretches as in 2.0.9)
                    if aligned && extra_per_space > 0.0 && line.term == LineEnd::Soft {
                        extra_per_space = 0.0;
                    }
                    // [Just Lim], as 5.1 prints (measured, round 2.0.14):
                    // a space grows to `expand` percent of its width and
                    // shrinks to `compress` percent; what the line needs
                    // beyond that goes between the letters of its words,
                    // each gap as much.  (0: no limit to the growing.
                    // 2.0.13 left a line short at the upper limit and knew
                    // no lower one.)
                    let want = extra_per_space;
                    if expand >= 100 && !all_lines && extra_per_space > 0.0 {
                        extra_per_space = extra_per_space.min(sw * (expand as f64 - 100.0) / 100.0);
                    }
                    if extra_per_space < 0.0 {
                        extra_per_space = extra_per_space.max(-sw * (100.0 - compress.min(100) as f64) / 100.0);
                    }
                    if extra_per_space != want {
                        let c = &line.cells[..ln];
                        let gaps = (0..ln).filter(|&k| c[k].ch != ' ' && line.cells[k + 1].ch != ' ' && stretch_after.is_none_or(|t| c[k].el > t)).count();
                        if gaps > 0 {
                            extra_per_letter = (want - extra_per_space) * spaces as f64 / gaps as f64;
                            // (a short line, real 5.1, round 2.0.14, two
                            // lines printed at the limits 60 % and 400 %:
                            // once the letters stand further apart than a
                            // third of the widened space, the space is
                            // three times the gap between two letters;
                            // other upper limits are not measured)
                            if extra_per_letter > 0.0 && 3.0 * extra_per_letter > sw + extra_per_space {
                                extra_per_letter = (want + sw) * spaces as f64 / (3 * spaces + gaps) as f64;
                                extra_per_space = 3.0 * extra_per_letter - sw;
                            }
                        }
                    }
                    // (every space shrinks by as much, as in 2.0.9 and as
                    // the layout assumed when it took the text in; but none
                    // to less than nothing, a space never goes back over the
                    // text before it: below, each by itself.  A line that
                    // is still too long, a word wider than a narrow cell,
                    // ends past the edge by what that kept)
                }
            }
        }
        // cells → runs (attribute changes inside the line come from codes)
        let mut cur_attrs = attrs;
        let mut cur_font = font.clone();
        let mut run: Option<Run> = None;
        let mut acc = 0f64;
        let mut k = line.start;
        let mut ci = 0usize;
        // [Drop Cap] met on this line: its letter is the line's first one
        let mut drop_cap: Option<(u8, bool)> = None;
        // dropped characters after the first: drawn with it
        let mut drop_skip = 0usize;
        while k < line.end {
            match &doc.els[k] {
                El::Code(c) => {
                    match c {
                        Code::Fmt(crate::fmt::Fmt::DropCap { lines, margin }) => drop_cap = Some((*lines, *margin)),
                        Code::AttrOn(a) => cur_attrs.set(*a, true),
                        Code::AttrOff(a) => cur_attrs.set(*a, false),
                        Code::Font(f) => cur_font = f.clone(),
                        Code::Fmt(crate::fmt::Fmt::Adv(..)) => {
                            if let Some(&(_, t)) = line.adv.iter().find(|a| a.0 == k) {
                                if base0 + t - line.y != baseline {
                                    if let Some(r) = run.take() {
                                        page.runs.push(r);
                                    }
                                    baseline = base0 + t - line.y;
                                }
                            }
                        }
                        Code::Fmt(f) => {
                            fxs.apply(f);
                            cur_attrs.follow(f);
                        }
                        Code::Tab | Code::Indent | Code::DblIndent if fxs.undrln.1 && (cur_attrs.has(Attr::Underline) || cur_attrs.has(Attr::DblUnderline)) => {
                            // Format: Other, Underline Tabs
                            let x0 = line.paper_x(k);
                            let x1 = line.paper_x(k + 1);
                            if x1 > x0 {
                                let th = (cur_font.size_cpt as i32 / 120).max(6);
                                page.rules.push((x0 + rnd(acc) as i32, baseline + base_h / 8, x1 - x0, th));
                            }
                        }
                        _ => {}
                    }
                    let counter = crate::counters::code_text(doc, &counted, k, c);
                    if counter.is_some() || matches!(c, Code::Fmt(crate::fmt::Fmt::InsertPgNum(_) | crate::fmt::Fmt::PgNum { op: crate::fmt::NumOp::Disp, .. })) {
                        // the number(s) as they are here (a counter, the file name)
                        if let Some(r) = run.take() {
                            page.runs.push(r);
                        }
                        let text: Vec<char> = counter.or_else(|| shown.get(&k).cloned()).map(|s| s.chars().collect()).unwrap_or_default();
                        let size = scaled(cur_attrs, cur_font.size_cpt);
                        let adv: Vec<i32> = text.iter().map(|ch| m.width_in(&cur_font, size, cur_attrs, *ch)).collect();
                        let xpos = line.paper_x(k);
                        page.runs.push(Run { x: xpos + rnd(acc) as i32, y: baseline, text, adv, font: cur_font.name.clone(), size_cpt: size, attrs: cur_attrs, gray: 0, color: fxs.color, els: vec![] });
                        k += 1;
                        continue;
                    }
                    if let Code::Fmt(crate::fmt::Fmt::BarCode(d)) = c {
                        // the bars, standing on the baseline
                        if let Some(r) = run.take() {
                            page.runs.push(r);
                        }
                        let xpos = line.paper_x(k);
                        page.rules.extend(crate::barcode::rects(d, xpos + rnd(acc) as i32, baseline));
                        k += 1;
                        continue;
                    }
                    if let Code::Note { .. } = c {
                        // the reference right here, in the style for the
                        // number in text (superscript unless changed)
                        if let Some(r) = run.take() {
                            page.runs.push(r);
                        }
                        let mut x = line.paper_x(k);
                        x += rnd(acc) as i32;
                        let mut part: Option<Run> = None;
                        for cell in line.cells.iter().filter(|x| x.el == k) {
                            let size = scaled(cell.attrs, cur_font.size_cpt);
                            let w = m.width_in(&cur_font, size, cell.attrs, cell.ch);
                            if part.as_ref().is_some_and(|r| r.attrs != cell.attrs) {
                                page.runs.extend(part.take());
                            }
                            let dy = if cell.attrs.has(Attr::Superscript) {
                                -(base_h / 3)
                            } else if cell.attrs.has(Attr::Subscript) {
                                base_h / 6
                            } else {
                                0
                            };
                            let r = part.get_or_insert_with(|| Run { x, y: baseline + dy, text: vec![], adv: vec![], font: cur_font.name.clone(), size_cpt: size, attrs: cell.attrs, gray: 0, color: fxs.color, els: vec![] });
                            r.text.push(cell.ch);
                            r.adv.push(w);
                            r.els.push(k as u32);
                            x += w;
                        }
                        page.runs.extend(part);
                        k += 1;
                        continue;
                    }
                    let leader = matches!(c, Code::FlushRightDot | Code::CenterDot | Code::Tab).then(|| line.leaders.iter().find(|l| l.0 == k).map(|l| l.1)).flatten();
                    if let Some(grid) = leader {
                        // a dot leader: [Dot Lead Char], its character and the
                        // spaces between two, on the grid of the real programs
                        if let Some(r) = run.take() {
                            page.runs.push(r);
                        }
                        let size = cur_font.size_cpt;
                        let x0 = line.paper_x(k);
                        // (on an overlong line no dot past the right margin)
                        let x1 = line.paper_x(k + 1).min(line.right - rnd(acc) as i32);
                        let (dch, between) = fxs.dot_leader.unwrap_or(crate::layout::DOTS);
                        let widths = (m.width(&cur_font, size, dch), m.width(&cur_font, size, ' '));
                        let alone = x0 <= line.paper_x(line.start);
                        let (x, n) = crate::layout::leader_dots(x0, x1, grid, widths, between, alone);
                        if n > 0 {
                            let step = widths.0.max(1) + between as i32 * widths.1.max(0);
                            page.runs.push(Run { x: x + rnd(acc) as i32, y: baseline, text: vec![dch; n], adv: vec![step; n], font: cur_font.name.clone(), size_cpt: size, attrs: AttrSet::default(), gray: 0, color: fxs.color, els: vec![] });
                        }
                        k += 1;
                        continue;
                    }
                    if matches!(c, Code::Mark(Mark::Ref { .. }) | Code::DateCode(_)) {
                        // cross-reference values and dates
                        if let Some(r) = run.take() {
                            page.runs.push(r);
                        }
                        let cells: Vec<_> = line.cells.iter().filter(|x| x.el == k).collect();
                        if let Some(first) = cells.first() {
                            let a = first.attrs;
                            let size = scaled(a, cur_font.size_cpt);
                            let x0 = line.paper_x(k);
                            let text: Vec<char> = cells.iter().map(|x| x.ch).collect();
                            let adv: Vec<i32> = text.iter().map(|ch| m.width_in(&cur_font, size, a, *ch)).collect();
                            let els = vec![k as u32; text.len()];
                            page.runs.push(Run { x: x0 + rnd(acc) as i32, y: baseline, text, adv, font: cur_font.name.clone(), size_cpt: size, attrs: a, gray: 0, color: fxs.color, els });
                        }
                        k += 1;
                        continue;
                    }
                    if let Code::Fmt(crate::fmt::Fmt::Ovrstk(s)) = c {
                        // every character at the same place, each with its
                        // own attributes (the widest sets the room: layout)
                        if let Some(r) = run.take() {
                            page.runs.push(r);
                        }
                        if let Some(cell) = line.cells.iter().find(|x| x.el == k) {
                            let xpos = line.paper_x(k);
                            let x = xpos + rnd(acc) as i32;
                            // (what the line shows besides the codes: revision marks, links)
                            let extra = cell.attrs.0 & !crate::ovrstk::last(s, cur_attrs).1 .0;
                            let mut cs: Vec<(char, AttrSet, i32)> = crate::ovrstk::chars(s, cur_attrs)
                                .into_iter()
                                .map(|(ch, a)| {
                                    let a = AttrSet(a.0 | extra);
                                    (ch, a, m.width_in(&cur_font, scaled(a, cur_font.size_cpt), a, ch))
                                })
                                .collect();
                            // a line under or through all of them is drawn once, as wide as the widest
                            let widest = (0..cs.len()).max_by_key(|&n| (cs[n].2, std::cmp::Reverse(n))).unwrap_or(0);
                            for line_attr in [Attr::Underline, Attr::DblUnderline, Attr::Strikeout] {
                                if cs.iter().all(|c| c.1.has(line_attr)) {
                                    for (n, c) in cs.iter_mut().enumerate() {
                                        c.1.set(line_attr, n == widest);
                                    }
                                }
                            }
                            for (ch, a, w) in cs {
                                let dy = if a.has(Attr::Superscript) {
                                    -(base_h / 3)
                                } else if a.has(Attr::Subscript) {
                                    base_h / 6
                                } else {
                                    0
                                };
                                page.runs.push(Run { x, y: baseline + dy, text: vec![ch], adv: vec![w], font: cur_font.name.clone(), size_cpt: scaled(a, cur_font.size_cpt), attrs: a, gray: 0, color: fxs.color, els: vec![k as u32] });
                            }
                        }
                        k += 1;
                        continue;
                    }
                    if !matches!(c, Code::HardSpace | Code::HardHyphen) {
                        k += 1;
                        if let Some(r) = run.take() {
                            page.runs.push(r);
                        }
                        continue;
                    }
                }
                El::Ch('\u{2}') => {
                    // ^B: the page number in its place
                    if let Some(r) = run.take() {
                        page.runs.push(r);
                    }
                    let text: Vec<char> = shown.get(&k).map(|s| s.chars().collect()).unwrap_or_default();
                    let size = scaled(cur_attrs, cur_font.size_cpt);
                    let adv: Vec<i32> = text.iter().map(|ch| m.width_in(&cur_font, size, cur_attrs, *ch)).collect();
                    let xpos = line.paper_x(k);
                    page.runs.push(Run { x: xpos + rnd(acc) as i32, y: baseline, text, adv, font: cur_font.name.clone(), size_cpt: size, attrs: cur_attrs, gray: 0, color: fxs.color, els: vec![] });
                    k += 1;
                    continue;
                }
                El::Ch(_) => {}
            }
            // a visible element: find its cell
            while ci < line.cells.len() && line.cells[ci].el < k {
                ci += 1;
            }
            if ci >= line.cells.len() || line.cells[ci].el != k {
                k += 1;
                continue;
            }
            let cell = &line.cells[ci];
            // displayed attributes (include tracked-change marks)
            let mut cur_attrs = cell.attrs;
            if cell.ch == ' ' && !fxs.undrln.0 {
                // Format: Other, Underline Spaces = No
                cur_attrs.set(Attr::Underline, false);
                cur_attrs.set(Attr::DblUnderline, false);
            }
            let xpos = line.paper_x(k);
            let size = scaled(cur_attrs, cur_font.size_cpt);
            if drop_skip > 0 {
                drop_skip -= 1;
                k += 1;
                continue;
            }
            if let Some((dl, margin)) = drop_cap.take() {
                if ci == 0 && cell.ch != ' ' && dl > 1 {
                    // the drop cap: enlarged, its foot on the base line of
                    // the last line beside it (layout left the room); with
                    // a [Drop Cap Def] several characters, in a font and
                    // with attributes of their own, partly in the margin
                    if let Some(r) = run.take() {
                        page.runs.push(r);
                    }
                    let o = fxs.drop_opt.clone();
                    let n = o.as_ref().map_or(1, |o| {
                        o.count(doc.els[k..line.end].iter().map_while(|e| match e {
                            El::Ch(c) => Some(*c),
                            _ => None,
                        }))
                    });
                    let caps: Vec<&crate::layout::LCell> = line.cells[ci..].iter().take(n.max(1)).take_while(|c| c.ch != ' ').collect();
                    let big = crate::layout::drop_cap_size(size, dl, line.height);
                    let cap_font = match &o {
                        Some(o) if !o.font.is_empty() => FontSpec { name: o.font.clone(), size_cpt: cur_font.size_cpt },
                        _ => cur_font.clone(),
                    };
                    let mut cap_attrs = cur_attrs;
                    cap_attrs.0 |= o.as_ref().map_or(0, |o| o.attrs.0);
                    let adv: Vec<i32> = caps.iter().map(|c| m.width_in(&cap_font, big, cap_attrs, c.ch)).collect();
                    let out = if margin { 100 } else { o.as_ref().map_or(0, |o| o.pct.min(100) as i32) };
                    let x = xpos - (adv.iter().sum::<i32>() + crate::layout::drop_cap_gap(size)) * out / 100;
                    let y = baseline + (dl as i32 - 1) * line.height;
                    drop_skip = caps.len().saturating_sub(1);
                    page.runs.push(Run { x: x.max(0), y, text: caps.iter().map(|c| c.ch).collect(), adv, font: cap_font.name.clone(), size_cpt: big, attrs: cap_attrs, gray: 0, color: fxs.color, els: caps.iter().map(|c| c.el as u32).collect() });
                    k += 1;
                    continue;
                }
            }
            let w = m.width_in(&cur_font, size, cur_attrs, cell.ch);
            // CJK characters the font lacks: a Windows CJK font
            let run_font = if crate::cjk::is_cjk(cell.ch) {
                let jp = *line_jp.get_or_insert_with(|| crate::cjk::para_japanese(&doc.els, line.start));
                crate::fonts::font_for_char(&cur_font.name, cell.ch, jp)
            } else if crate::fonts::needs_fallback_check(cell.ch) {
                // (symbols the font lacks: a font that has them)
                crate::fonts::font_for_char(&cur_font.name, cell.ch, false)
            } else {
                cur_font.name.clone()
            };
            let mut x = xpos + rnd(acc) as i32;
            let stretched = cell.ch == ' ' && extra_per_space != 0.0 && !hard_space(doc, cell.el) && stretch_after.is_none_or(|t| cell.el > t);
            // (a letter gives up at most half its width to the tightening
            // at the lower limit of [Just Lim])
            // (on a line with a dot leader a space shrinks at most to
            // nothing; elsewhere as in 2.0.9, below nothing where the line
            // took in more than its spaces can give up)
            let extra_here = match (stretched, line.leaders.is_empty()) {
                (false, _) if extra_per_letter != 0.0 && cell.ch != ' ' && line.cells.get(ci + 1).is_some_and(|n| n.ch != ' ') && stretch_after.is_none_or(|t| cell.el > t) => extra_per_letter.max(-(w.max(0) as f64) / 2.0),
                (false, _) => 0.0,
                // (a space in a smaller font than the line starts in
                // gives up its own width at most: none prints backwards)
                (true, true) => extra_per_space.max(-(w.max(0) as f64)),
                (true, false) => extra_per_space.max(-(w.max(0) as f64)),
            };
            acc += extra_here;
            let dy = if cur_attrs.has(Attr::Superscript) {
                -(base_h / 3)
            } else if cur_attrs.has(Attr::Subscript) {
                base_h / 6
            } else {
                0
            };
            let same = run.as_ref().is_some_and(|r| {
                r.attrs == cur_attrs
                    && r.color == fxs.color
                    && r.font == run_font
                    && r.size_cpt == size
                    && r.y == baseline + dy
                    && (!rtl_line || (r.x + r.adv.iter().sum::<i32>() - x).abs() <= 2)
            });
            if !same {
                if let Some(r) = run.take() {
                    page.runs.push(r);
                }
                run = Some(Run { x, y: baseline + dy, text: vec![], adv: vec![], font: run_font, size_cpt: size, attrs: cur_attrs, gray: 0, color: fxs.color, els: vec![] });
            } else if let Some(r) = run.as_mut() {
                // keep x continuity: the previous advance absorbs rounding
                let expected = r.x + r.adv.iter().sum::<i32>();
                if let Some(last) = r.adv.last_mut() {
                    *last += x - expected;
                }
                x = expected;
                let _ = x;
            }
            let r = run.as_mut().unwrap();
            let extra = rnd(extra_here) as i32;
            r.text.push(cell.ch);
            r.adv.push(w + extra);
            r.els.push(k as u32);
            k += 1;
        }
        if line.hyph {
            // hyphenated word: print the hyphen after the last character
            let size = scaled(cur_attrs, cur_font.size_cpt);
            let hw = m.width(&cur_font, size, '-');
            match run.as_mut() {
                Some(r) => {
                    r.text.push('-');
                    r.adv.push(hw);
                    r.els.push(NO_EL);
                }
                None => {
                    let x = line.paper_x(line.end) + rnd(acc) as i32;
                    page.runs.push(Run { x, y: baseline, text: vec!['-'], adv: vec![hw], font: cur_font.name.clone(), size_cpt: size, attrs: cur_attrs, gray: 0, color: fxs.color, els: vec![] });
                }
            }
        }
        if let Some(r) = run.take() {
            page.runs.push(r);
        }
        line_runs.push((line.page as usize - 1, first_run, page.runs.len()));
        attrs = cur_attrs;
        font = cur_font;
        for e in &doc.els[scan.max(line.start).min(line.end)..line.end] {
            // (codes that stand in the line count for the lines after
            // it: a [Just] at the start of a paragraph held for its
            // first line only)
            match e {
                El::Code(Code::Just(j)) => just = *j,
                El::Code(Code::PageNumberPos(p)) => pgnum_pos = *p,
                El::Code(Code::PageNumber(n)) => page_offset = *n as i64 - line.page as i64,
                _ => {}
            }
        }
        scan = scan.max(line.end);
    }
    table_headers(layout, &mut pages, &line_runs);
    // (pages behind the text: the rest of a split footnote)
    while pages.len() < layout.page_notes.len().max(1) {
        let n = pages.len() as u32 + 1;
        let (w, h) = page_size(n);
        pages.push(Page { number: n, width: w, height: h, runs: vec![], rules: vec![], images: vec![] });
    }
    // Center Page (top to bottom), line numbering, redline method
    crate::fmtpage::body_effects(doc, layout, &infos, &mut pages, m);
    table_lines(layout, &mut pages, &doc.line_defs);
    crate::gfx::draw(doc, layout, &mut pages, m);
    crate::borders::draw(doc, layout, &mut pages);
    // headers, footers and footnotes
    let hf_seps = crate::fmtpage::hf_seps(doc, layout);
    let note_ctx = crate::notes::Ctx::new(doc);
    // (what headers, footers and notes start with: the margins, font and
    // tab settings of `layout::Starts`; the footnotes' own left and right
    // margins are those of the Initial Codes, as 5.1 prints them)
    let starts = crate::layout::Starts::new(doc);
    let (note_left, note_right) = crate::layout::nest_initial(doc).iter().fold((init.left, init.right), |m, e| match e {
        El::Code(Code::LRMargin { left, right }) => (*left, *right),
        _ => m,
    });
    // (the top and bottom margins in effect on each page: a [T/B Mar] in
    // the text moves headers, footers and footnotes too)
    let page_margins = crate::fmtpage::margins_per_page(doc, layout);
    for p in pages.iter_mut() {
        if only.is_some_and(|(a, b)| p.number < a || p.number > b) {
            continue;
        }
        let pi = p.number as usize - 1;
        let (m_top, m_bottom) = page_margins.get(pi).map_or((init.top, init.bottom), |x| (x.2, x.3));
        let mut wm: Vec<Run> = vec![];
        if let Some(hf) = layout.page_hf.get(pi) {
            for (w, idx) in hf.iter().enumerate() {
                let Some(idx) = idx else { continue };
                if let Some(El::Code(Code::HeadFoot { occ, els, .. })) = doc.els.get(*idx) {
                    if !occ.applies(p.number) {
                        continue;
                    }
                    let info = infos.get(pi).cloned().unwrap_or_default();
                    if w >= HF_WATERMARK as usize {
                        // behind the body text: gray, and first in the list
                        if info.suppress & (crate::fmt::SUP_WM_A << (w - HF_WATERMARK as usize).min(1)) != 0 {
                            continue;
                        }
                        let els = substitute_page_number(&crate::counters::flatten_at(doc, *idx, els), &info);
                        // (as up to 2.0.10: nothing of the Initial Codes
                        // reaches a watermark; what 5.1 does for headers
                        // was not measured for the watermarks of 6.2)
                        let (mut runs, _) = crate::layout::plain_nest(|| nested_runs(doc, &els, m, m_top));
                        runs.iter_mut().for_each(|r| r.gray = WATERMARK_GRAY);
                        wm.extend(runs);
                        continue;
                    }
                    if info.suppress & (4 << w) != 0 {
                        continue;
                    }
                    let els = substitute_page_number(&crate::counters::flatten_at(doc, *idx, els), &info);
                    // (one too high with its advances goes without them;
                    // laid out on this page, its paper and margins)
                    let els = crate::layout::hf_text(doc, &els, m, *idx);
                    let (ph, m_t, m_b) = (p.height, m_top, m_bottom);
                    let hf_start = starts.codes(doc, *idx, true);
                    let mut drawn = crate::layout::on_page(m_t, ph - m_b, || {
                        if w < 2 {
                            crate::layout::with_start(hf_start, || nested_page(doc, &els, m, m_t).0)
                        } else {
                            let h = crate::layout::with_start(hf_start.clone(), || crate::layout::block_height(doc, &els, m));
                            crate::layout::with_start(hf_start, || nested_page(doc, &els, m, ph - m_b - h).0)
                        }
                    });
                    // (its graphics lines, table lines, pictures)
                    p.rules.append(&mut drawn.rules);
                    p.images.append(&mut drawn.images);
                    let mut runs = drawn.runs;
                    // (its advances stop at the bottom margin; what comes
                    // after them in a small margin stays on the paper, too;
                    // one without an advance prints as in 2.0.9)
                    let advanced = els.iter().any(|e| matches!(e, El::Code(Code::Fmt(crate::fmt::Fmt::Adv(crate::fmt::Adv::Up | crate::fmt::Adv::Down | crate::fmt::Adv::ToLine, _)))));
                    for r in runs.iter_mut().filter(|_| advanced) {
                        let size_h = r.size_cpt as i32 / 6;
                        r.y = r.y.min(ph - size_h / 5).max(size_h * 4 / 5);
                    }
                    p.runs.extend(runs);
                }
            }
        }
        if let Some(notes) = layout.page_notes.get(pi) {
            if !notes.is_empty() {
                // footer space
                let footer_h = layout
                    .page_hf
                    .get(pi)
                    .map(|hf| {
                        hf[2..4]
                            .iter()
                            .flatten()
                            .filter_map(|i| match doc.els.get(*i) {
                                Some(El::Code(Code::HeadFoot { occ, els, .. })) if occ.applies(p.number) => {
                                    Some(crate::layout::with_start(starts.codes(doc, *i, true), || crate::layout::block_height(doc, &crate::layout::hf_text(doc, els, m, *i), m)) + hf_seps.get(pi).map_or(crate::layout::HF_GAP, |s| s[1]))
                                }
                                _ => None,
                            })
                            .max()
                            .unwrap_or(0)
                    })
                    .unwrap_or(0);
                // the footnotes and parts of footnotes, from the top of
                // their area down
                let mut area: Vec<Run> = vec![];
                let mut area_rules: Vec<(i32, i32, i32, i32)> = vec![];
                let (mut total, mut trail) = (0, 0);
                // ([Ftn Opt]: the options at the page's first note give the
                // separator and where the notes stand)
                let first = note_ctx.foot(notes[0].el).clone();
                for pc in notes {
                    let Some(El::Code(Code::Note { els, .. })) = doc.els.get(pc.el) else { continue };
                    let n = layout.note_nums.get(&pc.el).copied().unwrap_or(0);
                    let o = note_ctx.foot(pc.el);
                    let message = |above: bool, total: &mut i32, area: &mut Vec<Run>| {
                        let (runs, h) = crate::layout::with_start(starts.codes(doc, pc.el, false), || nested_runs(doc, &crate::notes::cont_block(o, above), m, *total));
                        area.extend(runs);
                        *total += h;
                    };
                    if pc.from > 0 && o.continued {
                        message(true, &mut total, &mut area);
                    }
                    let lines = crate::layout::with_start(starts.codes(doc, pc.el, false), || nested_lines(doc, &crate::notes::foot_block(o, n, &crate::counters::flatten_at(doc, pc.el, els)), m, crate::layout::note_room(doc, pc.el)));
                    for (h, runs, rules) in lines.into_iter().take(pc.to).skip(pc.from) {
                        area.extend(runs.into_iter().map(|mut r| {
                            r.y += total;
                            r
                        }));
                        area_rules.extend(rules.into_iter().map(|mut r| {
                            r.1 += total;
                            r
                        }));
                        total += h;
                    }
                    if !pc.last && o.continued {
                        message(false, &mut total, &mut area);
                    }
                    trail = if pc.last { o.between } else { 0 };
                    total += trail;
                }
                let text_end = layout.lines.iter().filter(|l| l.page == p.number).map(|l| l.y + l.height).max().unwrap_or(m_top);
                let mut y = p.height - m_bottom - footer_h - total;
                if y < text_end + crate::layout::NOTE_SEP {
                    // (the room below the last note may hang over)
                    y = (y + trail).min(text_end + crate::layout::NOTE_SEP);
                }
                if !first.bottom {
                    // right below the text of the page
                    y = y.min(text_end + crate::layout::NOTE_SEP);
                }
                // (behind a [Ftn Opt] in the text: the margins in force at
                // that code, as the page's first note has them; 5.1, H4a8)
                let (note_left, note_right) = starts
                    .opt_before(notes[0].el, false)
                    .and_then(|v| {
                        v.iter().find_map(|e| match e {
                            El::Code(Code::LRMargin { left, right }) => Some((*left, *right)),
                            _ => None,
                        })
                    })
                    .unwrap_or((note_left, note_right));
                let sep = [0, 2400, p.width - note_left - note_right][first.line.min(2) as usize];
                if sep > 0 {
                    p.rules.push((note_left, y - crate::layout::NOTE_SEP / 2, sep, 8));
                }
                p.runs.extend(area.into_iter().map(|mut r| {
                    r.y += y;
                    r
                }));
                p.rules.extend(area_rules.into_iter().map(|mut r| {
                    r.1 += y;
                    r
                }));
            }
        }
        if !wm.is_empty() {
            p.runs.splice(0..0, wm);
        }
    }
    // page numbers ([Pg Numbering], [Pg Num Style], [Suppress])
    let _ = (pgnum_pos, page_offset);
    crate::fmtpage::page_numbers(doc, layout, &infos, &mut pages, m, &font);
    pages
}

// ---------------------------------------------------------------- tables

/// Is this repeat of header rows still what the layout holds?  (Text
/// columns regroup the visual rows after pagination.)
fn repeat_ok(layout: &Layout, rp: &crate::layout::TblRepeat) -> bool {
    use crate::layout::{BorderKind, VRow};
    rp.last_v < layout.vrows.len()
        && rp.last_v < layout.vrow_y.len()
        && matches!(layout.vrows.get(rp.first_v), Some(VRow::Border { table, kind: BorderKind::Top, .. }) if *table == rp.table)
}

/// The text of table header rows, printed again on the pages their table
/// continues on (Table Edit, 4 Header).
fn table_headers(layout: &Layout, pages: &mut [Page], line_runs: &[(usize, usize, usize)]) {
    use crate::layout::VRow;
    for rp in layout.tbl_repeats.iter().filter(|rp| repeat_ok(layout, rp)) {
        let dy = rp.y - layout.vrow_y[rp.first_v];
        let mut copies: Vec<Run> = vec![];
        for v in rp.first_v..=rp.last_v {
            let VRow::Lines(ls) = &layout.vrows[v] else { continue };
            for &li in ls {
                let Some(&(pg, a, b)) = line_runs.get(li) else { continue };
                let Some(p) = pages.get(pg) else { continue };
                copies.extend(p.runs[a.min(p.runs.len())..b.min(p.runs.len())].iter().cloned().map(|mut r| {
                    r.y += dy;
                    r.els = vec![];
                    r
                }));
            }
        }
        if let Some(p) = pages.get_mut(rp.page as usize - 1) {
            p.runs.extend(copies);
        }
    }
}

/// How far each stroke of a double table line is from its middle (WPU).
const DOUBLE_OFF: i32 = 16;

/// Stroke width and, for a double line, how far its two strokes are from
/// the middle (WPU).
/// (WordPerfect 5.1 prints a single table line about 0.012" wide and a
/// double one as two such strokes 0.027" apart, middle to middle: thinner
/// or closer, the two strokes run together into one line on paper.)
fn rule_strokes(style: LineStyle) -> (i32, &'static [i32]) {
    match style {
        LineStyle::None => (0, &[]),
        LineStyle::Single | LineStyle::Dashed => (14, &[0]),
        LineStyle::Dotted => (14, &[0]),
        LineStyle::Double => (12, &[-DOUBLE_OFF, DOUBLE_OFF]),
        LineStyle::Thick => (30, &[0]),
        LineStyle::ExtraThick => (54, &[0]),
    }
}

/// Half of the room a line takes across.
pub(crate) fn rule_half(style: LineStyle) -> i32 {
    let (w, offs) = rule_strokes(style);
    offs.iter().map(|o| o.abs()).max().unwrap_or(0) + w / 2
}

/// The lines that meet one end of a table line: the one straight ahead
/// and the two at right angles (above / below a horizontal line, left /
/// right of a vertical one).
#[derive(Clone, Copy)]
struct Meet {
    opp: LineStyle,
    before: LineStyle,
    after: LineStyle,
}

const NO_MEET: Meet = Meet { opp: LineStyle::None, before: LineStyle::None, after: LineStyle::None };

/// One table line as filled rectangles: from `from` to `to` along its
/// direction, centred on `mid` across.  The ends are fitted to the lines
/// they meet (corners close; lines stop at a double line they run into).
fn table_rule(p: &mut Page, horizontal: bool, style: LineStyle, mid: i32, from: i32, to: i32, m0: Meet, m1: Meet) {
    let (w, offs) = rule_strokes(style);
    let double = style == LineStyle::Double;
    // how far a stroke on side `off` is pulled back from the meeting point
    let trim = |m: &Meet, off: i32| -> i32 {
        let (a, b) = if off < 0 { (m.before, m.after) } else { (m.after, m.before) };
        match crate::grid::rule_end(double, m.opp != LineStyle::None, a == LineStyle::Double, b == LineStyle::Double) {
            1 => DOUBLE_OFF - rule_strokes(LineStyle::Double).0 / 2,
            -1 => -rule_half(LineStyle::Double),
            // an end without a line straight ahead reaches under the
            // lines it meets
            _ if m.opp == LineStyle::None => -[m.before, m.after].iter().filter(|s| **s != LineStyle::Double).map(|s| rule_half(*s)).max().unwrap_or(0),
            _ => 0,
        }
    };
    for &off in offs {
        let (a, b) = (from + trim(&m0, off), to - trim(&m1, off));
        let across = mid + off - w / 2;
        let mut piece = |a: i32, b: i32| {
            if b > a {
                p.rules.push(if horizontal { (a, across, b - a, w) } else { (across, a, w, b - a) });
            }
        };
        // (on, period) of dashes and dots
        let pattern = match style {
            LineStyle::Dashed => Some((60, 100)),
            LineStyle::Dotted => Some((14, 42)),
            _ => None,
        };
        match pattern {
            None => piece(a, b),
            Some((on, period)) => {
                let mut x = a;
                while x < b {
                    piece(x, (x + on).min(b));
                    x += period;
                }
            }
        }
    }
}

/// A box of one line style (paragraph and page borders): the middle of
/// its lines runs from (`x0`, `y0`) to (`x1`, `y1`); the corners close
/// the way table corners do.
pub(crate) fn frame(p: &mut Page, style: LineStyle, x0: i32, y0: i32, x1: i32, y1: i32) {
    if style == LineStyle::None || x1 <= x0 || y1 <= y0 {
        return;
    }
    let none = LineStyle::None;
    // the line that leaves each corner at a right angle lies after
    // (below / right of) the first end and before the second
    let first = Meet { opp: none, before: none, after: style };
    let last = Meet { opp: none, before: style, after: none };
    table_rule(p, true, style, y0, x0, x1, first, first);
    table_rule(p, true, style, y1, x0, x1, last, last);
    table_rule(p, false, style, x0, y0, y1, first, first);
    table_rule(p, false, style, x1, y0, y1, last, last);
}

/// A vertical line of one style (between text columns): its middle at
/// `x`, from `y0` to `y1`.
pub(crate) fn vrule(p: &mut Page, style: LineStyle, x: i32, y0: i32, y1: i32) {
    if style != LineStyle::None && y1 > y0 {
        table_rule(p, false, style, x, y0, y1, NO_MEET, NO_MEET);
    }
}

/// Table lines and shading, and the lines of repeated header rows.
fn table_lines(layout: &Layout, pages: &mut [Page], defs: &[crate::linefill::LineDef]) {
    use crate::linefill::{NOMINAL, draw_line, fill_rect};
    use crate::layout::{BorderKind, TableGeom, VRow};
    let none = LineStyle::None;
    // the middle of a vertical line of `style` at boundary `k`: in the
    // room the layout leaves for it, right of the boundary (the text of
    // the cell starts behind it, `layout::line_w`); the table's right
    // edge: left of it
    let vx = |geom: &TableGeom, k: usize, style: LineStyle| {
        let w = crate::layout::line_w(style);
        if k + 1 < geom.x.len() { geom.x[k] + w / 2 } else { geom.x[k] - w / 2 }
    };
    let wider = |a: LineStyle, b: LineStyle| if crate::layout::line_w(b) > crate::layout::line_w(a) { b } else { a };
    // the border in front of row `b` (0 = top of the table) at height `y`
    let border = |pages: &mut [Page], geom: &TableGeom, pg: usize, b: usize, y: i32| {
        let Some(p) = pages.get_mut(pg - 1) else { return };
        let ncols = geom.x.len() - 1;
        let nrows = geom.rows.len();
        let h = |c: usize| geom.line_above(b, c);
        // the lines above and below the border at boundary k
        let up = |k: usize| if b > 0 { geom.style_v(b - 1, k) } else { none };
        let down = |k: usize| if b < nrows { geom.style_v(b, k) } else { none };
        // (it meets the vertical lines in their middle)
        let at = |k: usize| vx(geom, k, wider(up(k), down(k)));
        for c in 0..ncols {
            let m0 = Meet { opp: if c > 0 { h(c - 1) } else { none }, before: up(c), after: down(c) };
            let m1 = Meet { opp: if c + 1 < ncols { h(c + 1) } else { none }, before: up(c + 1), after: down(c + 1) };
            // (a line with a colour or a style of 6.x is drawn as that pen)
            match geom.pen_above(b, c) {
                Some(pen) => draw_line(p, defs, pen, NOMINAL, at(c), y, at(c + 1), y),
                None => table_rule(p, true, h(c), y, at(c), at(c + 1), m0, m1),
            }
        }
    };
    // row `r` between `y0` and `y1`: its shading and the lines beside its
    // cells; `b0` / `b1`: the borders it reaches from and to (None: the
    // row is cut off by the page)
    let span = |pages: &mut [Page], geom: &TableGeom, pg: usize, r: usize, y0: i32, y1: i32, b0: Option<usize>, b1: Option<usize>| {
        let Some(p) = pages.get_mut(pg - 1) else { return };
        if y1 <= y0 {
            return;
        }
        let ncols = geom.x.len() - 1;
        let nrows = geom.rows.len();
        // fills with colours, patterns and gradients
        for c in 0..ncols {
            if let Some(f) = geom.fill_of(r, c).filter(|f| !f.is_none()) {
                fill_rect(p, f, geom.x[c], y0, geom.x[c + 1] - geom.x[c], y1 - y0);
            }
        }
        if geom.gray > 0 {
            let color = (geom.gray.min(100) as u32 * 255 / 100) << 24;
            let mut c = 0;
            while c < ncols {
                // (cells side by side as one area)
                let c0 = c;
                while c < ncols && geom.shaded(r, c) && geom.fill_of(r, c).is_none() {
                    c += 1;
                }
                if c > c0 {
                    p.images.push(crate::raster::Placed::solid(geom.x[c0], y0, geom.x[c] - geom.x[c0], y1 - y0, color));
                } else {
                    c += 1;
                }
            }
        }
        let meet = |b: Option<usize>, k: usize, top: bool| match b {
            None => NO_MEET,
            Some(b) => Meet {
                opp: if top {
                    if b > 0 { geom.style_v(b - 1, k) } else { none }
                } else if b < nrows {
                    geom.style_v(b, k)
                } else {
                    none
                },
                before: if k > 0 { geom.line_above(b, k - 1) } else { none },
                after: if k < ncols { geom.line_above(b, k) } else { none },
            },
        };
        for k in 0..=ncols {
            let x = vx(geom, k, geom.style_v(r, k));
            match geom.pen_v(r, k) {
                Some(pen) => draw_line(p, defs, pen, NOMINAL, x, y0, x, y1),
                None => table_rule(p, false, geom.style_v(r, k), x, y0, y1, meet(b0, k, true), meet(b1, k, false)),
            }
        }
    };
    /// The table row being drawn.
    struct Open {
        table: usize,
        row: usize,
        page: usize,
        y0: i32,
        /// the border at `y0` (None: top of a page)
        b0: Option<usize>,
        /// text of the row stands on this page
        lines: bool,
    }
    let mut cur: Option<Open> = None;
    let mut prev_bottom = 0;
    for (v, vr) in layout.vrows.iter().enumerate() {
        let pg = layout.vrow_page.get(v).copied().unwrap_or(1) as usize;
        let y = layout.vrow_y.get(v).copied().unwrap_or(0);
        if matches!(vr, VRow::Gap(_)) {
            continue;
        }
        let at_border = matches!(vr, VRow::Border { .. });
        // the table goes on on another page
        if let Some(o) = cur.take_if(|o| o.page != pg) {
            let geom = &layout.tables[o.table];
            if o.lines {
                span(pages, geom, o.page, o.row, o.y0, prev_bottom, o.b0, None);
            }
            // the header rows again
            let mut next = (!at_border).then_some(Open { table: o.table, row: o.row, page: pg, y0: y, b0: None, lines: false });
            if let Some(rp) = layout.tbl_repeats.iter().find(|rp| rp.table == o.table && rp.page as usize == pg && repeat_ok(layout, rp)) {
                let dy = rp.y - layout.vrow_y[rp.first_v];
                let mut head: Option<Open> = None;
                for hv in rp.first_v..=rp.last_v {
                    if let VRow::Border { kind, row: b, .. } = &layout.vrows[hv] {
                        let hy = layout.vrow_y[hv] + geom.rule_offset(*kind, *b) + dy;
                        if let Some(h) = head.take() {
                            span(pages, geom, pg, h.row, h.y0, hy, h.b0, Some(*b));
                        }
                        border(pages, geom, pg, *b, hy);
                        head = Some(Open { table: o.table, row: *b, page: pg, y0: hy, b0: Some(*b), lines: false });
                    }
                }
                if let Some(h) = head {
                    // text follows: the row that was cut goes on below the
                    // last header line; a line follows: it closes the
                    // last header row
                    next = Some(if at_border { h } else { Open { row: o.row, ..h } });
                }
            } else if !at_border {
                // (no header rows: the row's line again above its text,
                // where the layout left room for it, `TableGeom::page_lead`)
                let hy = y - geom.page_lead(o.row) + geom.line_h(o.row) / 2;
                border(pages, geom, pg, o.row, hy);
                next = Some(Open { table: o.table, row: o.row, page: pg, y0: hy, b0: Some(o.row), lines: false });
            }
            cur = next;
        }
        match vr {
            VRow::Border { table, kind, row } => {
                let geom = &layout.tables[*table];
                let yy = y + geom.rule_offset(*kind, *row);
                if let Some(o) = cur.take() {
                    if o.table == *table {
                        span(pages, geom, pg, o.row, o.y0, yy, o.b0, Some(*row));
                    }
                }
                border(pages, geom, pg, *row, yy);
                if *kind != BorderKind::Bottom {
                    cur = Some(Open { table: *table, row: *row, page: pg, y0: yy, b0: Some(*row), lines: false });
                }
                prev_bottom = y + geom.border_height(*kind, *row);
            }
            VRow::Lines(ls) => {
                if let Some(o) = cur.as_mut() {
                    o.lines = true;
                }
                prev_bottom = y + ls.iter().filter_map(|&li| layout.lines.get(li)).map(|l| l.height).max().unwrap_or(0);
            }
            VRow::Gap(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meet(opp: LineStyle, before: LineStyle, after: LineStyle) -> Meet {
        Meet { opp, before, after }
    }

    #[test]
    fn table_rules() {
        use LineStyle::{Dashed, Dotted, Double, ExtraThick, Single, Thick};
        let none = LineStyle::None;
        let draw = |horizontal, style, m0, m1| {
            let mut p = Page::default();
            table_rule(&mut p, horizontal, style, 1000, 2000, 3000, m0, m1);
            p.rules
        };
        // no line, a thin one, the thick ones (centred on 1000)
        assert!(draw(true, none, NO_MEET, NO_MEET).is_empty());
        assert_eq!(draw(true, Single, NO_MEET, NO_MEET), vec![(2000, 993, 1000, 14)]);
        assert_eq!(draw(false, Thick, NO_MEET, NO_MEET), vec![(985, 2000, 30, 1000)]);
        assert_eq!(draw(true, ExtraThick, NO_MEET, NO_MEET), vec![(2000, 973, 1000, 54)]);
        // double: two thin rules, far enough apart to print as two
        assert_eq!(draw(true, Double, NO_MEET, NO_MEET), vec![(2000, 978, 1000, 12), (2000, 1010, 1000, 12)]);
        // dashes and dots end with the line
        let dashes = draw(true, Dashed, NO_MEET, NO_MEET);
        assert_eq!(dashes.len(), 10);
        assert_eq!((dashes[0], dashes[9]), ((2000, 993, 60, 14), (2900, 993, 60, 14)));
        let dots = draw(false, Dotted, NO_MEET, NO_MEET);
        assert_eq!(dots.len(), 24);
        assert!(dots.iter().all(|r| r.1 + r.3 <= 3000 && r.2 == 14));
        // the top left corner of a double frame: the outer stroke goes
        // round the outside, the inner one starts at the inner stroke of
        // the line going down
        let corner = meet(none, none, Double);
        assert_eq!(draw(true, Double, corner, NO_MEET), vec![(1978, 978, 1022, 12), (2010, 1010, 990, 12)]);
        // a single line running into a double one stops at its near stroke
        // (both ends), one that goes on straight is not cut
        let into = meet(none, Double, Double);
        assert_eq!(draw(true, Single, into, into), vec![(2010, 993, 980, 14)]);
        let through = meet(Single, Double, Double);
        assert_eq!(draw(true, Single, through, NO_MEET), vec![(2000, 993, 1000, 14)]);
        // a corner of single lines closes; so does one with a thick line
        assert_eq!(draw(true, Single, meet(none, none, Single), NO_MEET), vec![(1993, 993, 1007, 14)]);
        assert_eq!(draw(true, Single, meet(none, Thick, none), NO_MEET), vec![(1985, 993, 1015, 14)]);
    }

    /// [SHADW] and [SM CAP] print, in a table cell as anywhere (PRINTER.TST
    /// printed both as plain text).
    #[test]
    fn shadow_and_small_caps_print() {
        use crate::layout::MonoMetrics;
        let on = |a| El::Code(Code::AttrOn(a));
        let off = |a| El::Code(Code::AttrOff(a));
        let text = |s: &str| s.chars().map(El::Ch).collect::<Vec<_>>();
        let mut d = Document::from_text("");
        d.els.clear();
        d.els.extend([El::Code(Code::TblDef { cols: vec![2400, 2400] }), El::Code(Code::Row), El::Code(Code::Cell), on(Attr::Shadow)]);
        d.els.extend(text("Shadow"));
        d.els.extend([off(Attr::Shadow), El::Code(Code::Cell), on(Attr::SmallCaps)]);
        d.els.extend(text("Small Caps"));
        d.els.extend([off(Attr::SmallCaps), El::Code(Code::TblOff), on(Attr::SmallCaps)]);
        d.els.extend(text("Out"));
        d.els.push(off(Attr::SmallCaps));
        let l = crate::layout::layout(&d, &MonoMetrics);
        let mut pages = build_pages(&d, &l, &MonoMetrics);
        let before = pages[0].runs.clone();
        print_effects(&mut pages);
        let runs = &pages[0].runs;
        let s = |r: &Run| r.text.iter().collect::<String>();
        // shadow: a gray copy a little right and down, drawn first
        let k = runs.iter().position(|r| s(r) == "Shadow" && r.gray == 0).unwrap();
        let (main, copy) = (&runs[k], &runs[k - 1]);
        assert_eq!(s(copy), "Shadow");
        assert_eq!((copy.gray, copy.x - main.x, copy.y - main.y), (SHADOW_GRAY, 12, 12));
        assert!(!copy.attrs.has(Attr::Shadow) && copy.els.iter().all(|e| *e == NO_EL));
        // small caps: capitals, the small letters 4/5 the size, each letter
        // where it was
        for word in ["Small Caps", "Out"] {
            let old = before.iter().find(|r| s(r) == word).unwrap();
            let parts: Vec<&Run> = runs.iter().filter(|r| r.y == old.y && r.x >= old.x && r.x < old.x + old.adv.iter().sum::<i32>()).collect();
            let shown: String = parts.iter().map(|r| s(r)).collect();
            assert_eq!(shown, word.to_uppercase());
            assert!(parts.iter().all(|r| !r.attrs.has(Attr::SmallCaps)));
            for r in &parts {
                let small = old.text.iter().zip(&old.adv).scan(old.x, |x, (c, a)| {
                    let at = *x;
                    *x += a;
                    Some((at, c.is_lowercase()))
                });
                let lower = small.clone().find(|(at, _)| *at == r.x).unwrap().1;
                assert_eq!(r.size_cpt, if lower { old.size_cpt * 4 / 5 } else { old.size_cpt }, "{word}: {}", s(r));
            }
            assert_eq!(parts.iter().map(|r| r.adv.iter().sum::<i32>()).sum::<i32>(), old.adv.iter().sum::<i32>());
        }
    }
}
