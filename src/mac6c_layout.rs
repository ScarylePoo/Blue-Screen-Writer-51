//! Product commands of the 6.x macro language (see `mac6c.rs`): layout
//! and format.  Line and page format, margins, tabs, justification,
//! hyphenation, advance, suppress, headers and footers, delay codes,
//! subdivide, binding, paper size, page numbering, the printer functions.
//!
//! The real 6.2 moves a paragraph code to the start of the paragraph and a
//! page code to the top of the page; here a code goes where the program's
//! own menus put it: at the cursor (the page codes of `pagex.rs` at the
//! top of the page).  6.x has one command per margin while one code holds
//! two here: the other side comes from the format at the cursor.

use crate::doc::{Code, El, Justify, Occurrence, TabKind, TabSet, TabStop};
use crate::fmt::{Adv, Fmt, FmtState, LineNum, NumMethod, NumOp, Paper, PaperDef, SUP_PG_BC, SUP_PGNUM, SUP_WM_A, SUP_WM_B, Spacing};
use crate::mac6::Val;
use crate::mac6_vm::{Args, H, R, err, ok};
use crate::mac6c::{code, ed, format};
use crate::ui::Wp;

const BAD: &str = "Invalid parameter";

fn fs(wp: &Wp) -> crate::editor::FormatState {
    let e = wp.ed_ref();
    e.format_state_at(e.cursor)
}

fn fx(wp: &Wp) -> FmtState {
    let e = wp.ed_ref();
    crate::fmt::state_at(&e.doc, e.cursor)
}

fn fmt(wp: &mut Wp, f: Fmt) -> R {
    format(wp, Code::Fmt(f))
}

// ----------------------------------------------------------------- margins

/// One margin: 0 left, 1 right, 2 top, 3 bottom (`add`: relative to the one in effect).
fn margin(wp: &mut Wp, a: &Args, side: u8, add: bool) -> R {
    if !a.has(0) {
        return err(BAD);
    }
    let f = fs(wp);
    let old = [f.left, f.right, f.top, f.bottom][side as usize];
    let m = if add { old + a.wpu(0) } else { a.wpu(0) };
    if !(0..=65535).contains(&m) {
        return err(BAD);
    }
    format(wp, match side {
        0 => Code::LRMargin { left: m, right: f.right },
        1 => Code::LRMargin { left: f.left, right: m },
        2 => Code::TBMargin { top: m, bottom: f.bottom },
        _ => Code::TBMargin { top: f.top, bottom: m },
    })
}

// -------------------------------------------------------------------- tabs

/// A tab type of the language: the kind, and with a dot leader.
fn tab_kind(n: i64) -> Option<(TabKind, bool)> {
    let kind = match n & !16 {
        0 => TabKind::Left,
        1 => TabKind::Center,
        2 => TabKind::Right,
        3 => TabKind::Decimal,
        _ => return None,
    };
    Some((kind, n & 16 != 0))
}

fn tab_number(t: &TabStop) -> i64 {
    (match t.kind {
        TabKind::Left => 0,
        TabKind::Center => 1,
        TabKind::Right => 2,
        TabKind::Decimal => 3,
    }) + if t.dot_leader { 16 } else { 0 }
}

/// Position and type pairs into a list of stops (a stop at the same place is replaced).
fn add_stops(vals: &[Val], unit: f64, stops: &mut Vec<TabStop>) -> bool {
    for p in vals.chunks(2) {
        let pos = p[0].wpu(unit) as i32;
        let Some((kind, dot_leader)) = tab_kind(p.get(1).map_or(0, |v| v.num() as i64)) else { return false };
        stops.retain(|t| t.pos != pos);
        stops.push(TabStop { pos, kind, dot_leader });
    }
    stops.sort_by_key(|t| t.pos);
    true
}

/// The pairs of a command: an array `{…}` or the parameters themselves.
fn pairs(a: &Args, from: usize) -> Vec<Val> {
    match a.val(from) {
        Val::Arr(v) => v.to_vec(),
        _ => a.v.iter().skip(from).cloned().collect(),
    }
}

/// A tab that does not look at the tab kind set at its place.
fn hard_tab(wp: &mut Wp, a: &Args, kind: TabKind) -> R {
    // (a dot leader belongs to the tab stop here, not to the tab)
    if a.int_or(0, 0) != 0 {
        return err(BAD);
    }
    code(wp, Code::Fmt(Fmt::HardTab(kind)))
}

// ------------------------------------------------------------ page numbers

fn num_code(which: u8, op: NumOp) -> Code {
    Code::Fmt(Fmt::PgNum { which, op })
}

/// A numbering method of the language (0 numbers … 4 capital roman numerals).
fn method(a: &Args) -> Option<NumMethod> {
    let k = a.int(0);
    (0..=4).contains(&k).then(|| NumMethod::from_index(k as usize))
}

/// The method of a number where the cursor is.
fn method_at(e: &crate::editor::Editor, which: u8) -> NumMethod {
    crate::fmt::NumState::at(&e.doc, e.cursor, |_| 1).meth[which as usize]
}

/// A new page number and its method right before the cursor are taken
/// out (so that the next command writes them again as one): the number
/// and the method they gave.
fn take_page_set(e: &mut crate::editor::Editor) -> (Option<u32>, Option<NumMethod>) {
    let (mut n, mut m) = (None, None);
    while e.cursor > 0 {
        let k = e.cursor - 1;
        match &e.doc.els[k] {
            El::Code(Code::PageNumber(x)) if n.is_none() => n = Some(*x),
            El::Code(Code::Fmt(Fmt::PgNumRoman(x))) if n.is_none() => (n, m) = (Some(*x), m.or(Some(NumMethod::LowerRoman))),
            El::Code(Code::Fmt(Fmt::PgNum { which: 0, op: NumOp::Method(x) })) if m.is_none() && n.is_none() => m = Some(*x),
            _ => break,
        }
        // (the step Undo goes back to is taken first: the text with the old codes)
        e.snapshot();
        e.doc.els.remove(k);
        e.dirty(); // (the editor is told at once, not only by what is inserted next)
        e.cursor = k;
    }
    (n, m)
}

/// A new page number (in this method), or the method alone, as the
/// program's Page Numbering writes them.
fn put_page_set(e: &mut crate::editor::Editor, n: Option<u32>, m: NumMethod) {
    match (n, m) {
        (Some(n), NumMethod::Numbers) => e.insert_code(Code::PageNumber(n.max(1))),
        (Some(n), NumMethod::LowerRoman) => e.insert_code(Code::Fmt(Fmt::PgNumRoman(n.max(1)))),
        (Some(n), m) => {
            e.insert_code(Code::PageNumber(n.max(1)));
            e.insert_code(num_code(0, NumOp::Method(m)));
        }
        (None, m) => e.insert_code(num_code(0, NumOp::Method(m))),
    }
}

/// Page number (`n`) or method (`m`) at the cursor.
fn page_set(wp: &mut Wp, n: Option<u32>, m: Option<NumMethod>) -> R {
    ed(wp, |e| {
        e.snapshot();
        let (old_n, old_m) = take_page_set(e);
        let m = m.or(old_m).unwrap_or_else(|| method_at(e, 0));
        put_page_set(e, n.or(old_n), m);
        e.dirty();
    })
}

/// Secondary page (1), chapter (2), volume (3): number, method, one more, one less, shown.
fn other_num(wp: &mut Wp, a: &Args, which: u8, op: u8) -> R {
    let c = match op {
        0 => match a.int(0) {
            n @ 0..=65535 => num_code(which, NumOp::Set(n as u32)),
            _ => return err(BAD),
        },
        1 => match method(a) {
            Some(m) => num_code(which, NumOp::Method(m)),
            None => return err(BAD),
        },
        2 => return code(wp, num_code(which, NumOp::Inc)),
        3 => return code(wp, num_code(which, NumOp::Dec)),
        _ => return code(wp, num_code(which, NumOp::Disp)),
    };
    format(wp, c)
}

/// A paragraph format code: at the start of the paragraph, as the menus put it.
fn para(wp: &mut Wp, f: Fmt) -> R {
    let n = wp.ed_ref().doc.els.len();
    crate::fmtmenu::ins_para(wp, f.clone());
    // a new code goes after the codes of the paragraph start (as the commands came, like 6.2)
    let e = wp.ed();
    if e.doc.els.len() > n {
        if let Some(at) = (0..e.cursor).rev().find(|&k| e.doc.els[k] == El::Code(Code::Fmt(f.clone()))) {
            let end = at + e.doc.els[at..e.cursor].iter().take_while(|x| crate::editor::is_invisible(x)).count();
            let c = e.doc.els.remove(at);
            e.doc.els.insert(end - 1, c);
            e.dirty(); // (the editor is told of every change, also behind one that told it)
        }
    }
    wp.after_edit();
    ok()
}

/// A paragraph adjustment (may be negative).
fn para_adj(wp: &mut Wp, a: &Args, make: fn(i32) -> Fmt) -> R {
    let m = a.wpu(0);
    if !a.has(0) || m.abs() > 26400 {
        return err(BAD);
    }
    para(wp, make(m))
}

// ------------------------------------------------------ headers and footers

/// Header A (0), Header B (1), Footer A (2), Footer B (3): off, create, edit.
fn head_foot(wp: &mut Wp, a: &Args, which: u8) -> R {
    let occ = match a.int_or(1, 3) {
        1 => Occurrence::Odd,
        2 => Occurrence::Even,
        3 => Occurrence::Every,
        _ => return err(BAD),
    };
    let name = crate::doc::hf_name(which);
    let create = |wp: &mut Wp| {
        crate::subedit::open(wp, name, vec![], false, move |wp, els| wp.ed().insert_code(Code::HeadFoot { which, occ, els }));
    };
    match a.int(0) {
        0 => return code(wp, Code::HeadFoot { which, occ: Occurrence::Discontinue, els: vec![] }),
        1 => create(wp),
        2 => {
            // the last one before the cursor (none there: a new one)
            let e = wp.ed_ref();
            let found = e.doc.els[..e.cursor].iter().rposition(|x| matches!(x, El::Code(Code::HeadFoot { which: w, occ, .. }) if *w == which && *occ != Occurrence::Discontinue));
            let Some(idx) = found else {
                create(wp);
                return ok();
            };
            let els = match &e.doc.els[idx] {
                El::Code(Code::HeadFoot { els, .. }) => els.clone(),
                _ => vec![],
            };
            crate::subedit::open(wp, name, els, false, move |wp, els| {
                let e = wp.ed();
                if let Some(El::Code(Code::HeadFoot { els: old, .. })) = e.doc.els.get_mut(idx) {
                    *old = els;
                    e.modified = true;
                    e.relayout();
                }
            });
            // (6.2 starts at the top of the text that is there)
            wp.ed().cursor = 0;
            wp.after_edit();
        }
        _ => return err(BAD),
    }
    ok()
}

// ------------------------------------------------------------------- paper

const PAPER_TYPES: &[(i64, &str)] = &[(1, "Standard"), (2, "Bond"), (3, "Letterhead"), (4, "Labels"), (5, "Envelope"), (6, "Transparency"), (7, "Cardstock"), (8, "Glossy"), (9, "Special"), (255, "Other")];

fn paper_type(n: i64) -> Option<&'static str> {
    PAPER_TYPES.iter().find(|t| t.0 == n).map(|t| t.1)
}

/// The definition a PaperSizeSelect names: by name (and size, when given) from
/// the list, or without a name in the list the size itself.
fn find_paper(defs: &[PaperDef], name: &str, w: Option<i32>, h: Option<i32>, ty: Option<&str>) -> Option<Paper> {
    let size_ok = |p: &Paper| w.is_none_or(|w| (p.w - w).abs() <= 12) && h.is_none_or(|h| (p.h - h).abs() <= 12);
    let named = |d: &&PaperDef| !name.is_empty() && d.name.eq_ignore_ascii_case(name);
    if let Some(d) = defs.iter().filter(named).find(|d| size_ok(&d.paper)).or_else(|| defs.iter().find(named)) {
        return Some(d.paper.clone());
    }
    // 6.2's names of the paper of its printers ("Letter (Portrait)", which
    // its own sample macros select): the paper of that size here
    let six = |n: &str| name.eq_ignore_ascii_case(n);
    let size = if six("Letter (Portrait)") || six("Letter") {
        Some((10200, 13200))
    } else if six("Letter (Landscape)") {
        Some((13200, 10200))
    } else if six("Legal (Portrait)") || six("Legal") {
        Some((10200, 16800))
    } else if six("Legal (Landscape)") {
        Some((16800, 10200))
    } else if six("A4 (Portrait)") {
        Some((9921, 14031))
    } else if six("A4 (Landscape)") {
        Some((14031, 9921))
    } else {
        None
    };
    if let Some((pw, ph)) = size {
        let near = |p: &Paper| (p.w - pw).abs() <= 24 && (p.h - ph).abs() <= 24 && p.ty == "Standard";
        return Some(defs.iter().map(|d| &d.paper).find(|p| near(p)).cloned().unwrap_or(Paper { w: pw, h: ph, ty: "Standard".into(), labels: None }));
    }
    match (w, h) {
        (Some(w), Some(h)) if w > 0 && h > 0 => Some(Paper { w, h, ty: ty.unwrap_or("Standard").into(), labels: None }),
        _ => None,
    }
}

/// A definition into the list: one of that name is replaced, a new one
/// goes before the entry for all other paper.
fn put_paper(defs: &mut Vec<PaperDef>, d: PaperDef) {
    if let Some(old) = defs.iter_mut().find(|x| x.name.eq_ignore_ascii_case(&d.name)) {
        *old = d;
        return;
    }
    let at = defs.iter().position(|x| x.paper.ty == "[ALL OTHERS]").unwrap_or(defs.len());
    defs.insert(at, d);
}

// ---------------------------------------------------------------- settings

/// A setting changed as Setup changes it (saved only outside tests and headless runs).
fn setting(wp: &mut Wp, f: impl FnOnce(&mut crate::settings::Settings)) -> R {
    let mut s = wp.settings.clone();
    f(&mut s);
    if !crate::mac6c::headless() {
        if let Err(e) = s.save() {
            wp.flash(&format!("ERROR: cannot save settings — {e}"));
        }
    }
    // (what these commands change is read where it is used: nothing to apply)
    wp.settings = s;
    ok()
}

fn smart_quotes(wp: &mut Wp, a: &Args) -> R {
    // (the quote characters follow the language of the text, or the box)
    let on = a.on(0, true);
    setting(wp, |s| {
        let single = s.ext.qc.single_on(s.ext.smart_quotes);
        s.ext.smart_quotes = on;
        s.ext.qc.set_single(single, on);
    })
}

fn single_quotes(wp: &mut Wp, a: &Args) -> R {
    let on = a.on(0, true);
    setting(wp, |s| s.ext.qc.set_single(on, s.ext.smart_quotes))
}

/// One display character: empty (or a space) shows nothing.
fn display_char(a: &Args) -> String {
    a.s(0).chars().next().filter(|c| !c.is_control() && *c != ' ').map(String::from).unwrap_or_default()
}

// ---------------------------------------------------------------- commands

pub const CMDS: &[(&str, H)] = &[
    // ---- margins
    ("MarginLeft", |wp, a| margin(wp, a, 0, false)),
    ("MarginRight", |wp, a| margin(wp, a, 1, false)),
    ("MarginTop", |wp, a| margin(wp, a, 2, false)),
    ("MarginBottom", |wp, a| margin(wp, a, 3, false)),
    // ---- line format
    ("LineSpacing", |wp, a| {
        let x = a.n(0);
        if !(x > 0.0 && x < 100.0) {
            return err(BAD);
        }
        format(wp, Code::LineSpacing((x * 100.0).round() as u32))
    }),
    ("Justification", |wp, a| {
        // (decimal alignment is not a kind of justification here)
        let j = match a.int(0) {
            0 => Justify::Left,
            1 => Justify::Full,
            2 => Justify::Center,
            3 => Justify::Right,
            4 => Justify::FullAll,
            _ => return err(BAD),
        };
        format(wp, Code::Just(j))
    }),
    ("LineHeight", |wp, a| match a.val(0) {
        Val::Num(n) if n == 0.0 => fmt(wp, Fmt::LnHeight(None)),
        _ if a.wpu(0) > 0 => fmt(wp, Fmt::LnHeight(Some(a.wpu(0)))),
        _ => err(BAD),
    }),
    ("LineNumbering", |wp, a| {
        if !a.on(0, true) {
            return fmt(wp, Fmt::LnNum(None));
        }
        let mut n: LineNum = fx(wp).ln_num.unwrap_or_default();
        if a.has(1) {
            n.restart = a.int(1) != 0;
        }
        if a.has(2) {
            n.count_blank = a.int(2) != 0;
        }
        if a.has(5) {
            // from the left edge of the paper, or to the left of the margin
            let p = a.wpu(5).max(0);
            n.pos = if a.int_or(4, 0) == 1 { (fs(wp).left - p).max(0) } else { p };
        }
        if a.has(7) {
            n.every = a.int(7).clamp(1, 999) as u32;
        }
        fmt(wp, Fmt::LnNum(Some(n)))
    }),
    ("LineNumberSet", |wp, a| {
        let mut n: LineNum = fx(wp).ln_num.unwrap_or_default();
        n.start = a.int(0).clamp(1, 65535) as u32;
        fmt(wp, Fmt::LnNum(Some(n)))
    }),
    ("WidowOrphan", |wp, a| format(wp, Code::WidowOrphan(a.on(0, true)))),
    // ---- paragraph format
    ("MarginAdjustLeft", |wp, a| para_adj(wp, a, Fmt::ParaLeft)),
    ("MarginAdjustRight", |wp, a| para_adj(wp, a, Fmt::ParaRight)),
    ("FirstLineIndent", |wp, a| para_adj(wp, a, Fmt::FirstIndent)),
    ("ParagraphSpacing", |wp, a| {
        let s = (a.n(0) * 100.0).round();
        if !(50.0..=2000.0).contains(&s) {
            return err(BAD);
        }
        para(wp, Fmt::ParaSpacing(s as u32))
    }),
    ("EndCenterOrAlignment", |wp, _| code(wp, Code::Fmt(Fmt::EndCenter))),
    ("BarcodePOSTNET", |wp, a| match crate::barcode::digits(&a.s(0)) {
        Some(d) => code(wp, Code::Fmt(Fmt::BarCode(d))),
        None => err(BAD),
    }),
    ("DotLeader", |wp, a| {
        let (ch, spaces) = fx(wp).dot_leader.unwrap_or(crate::layout::DOTS);
        let ch = if a.has(0) { a.s(0).chars().next().unwrap_or(ch) } else { ch };
        let spaces = if a.has(1) { a.int(1).clamp(0, 20) as u8 } else { spaces };
        fmt(wp, Fmt::DotLeader { ch, spaces })
    }),
    // ---- hyphenation
    ("Hyphenation", |wp, a| format(wp, Code::Hyphenation(a.on(0, true)))),
    ("HyphenationZoneLeft", |wp, a| {
        let right = fx(wp).hzone.1;
        fmt(wp, Fmt::HZone { left: a.n(0).round().clamp(0.0, 100.0) as u8, right })
    }),
    ("HyphenationZoneRight", |wp, a| {
        let left = fx(wp).hzone.0;
        fmt(wp, Fmt::HZone { left, right: a.n(0).round().clamp(0.0, 100.0) as u8 })
    }),
    ("HyphenationIgnore", |wp, _| code(wp, Code::Fmt(Fmt::CancelHyph))),
    ("HyphenationSoftReturn", |wp, _| code(wp, Code::Fmt(Fmt::ISRt))),
    ("HyphenationPrompt", |_, a| match a.int(0) {
        k @ 0..=2 => {
            crate::hyph::set_prompt_setting(k as u8);
            ok()
        }
        _ => err(BAD),
    }),
    // ---- tabs
    ("TabSet", |wp, a| {
        let mut t = TabSet { stops: vec![], relative: a.int_or(0, 0) == 1 };
        if !add_stops(&pairs(a, 1), a.unit, &mut t.stops) {
            return err(BAD);
        }
        format(wp, Code::TabSet(t))
    }),
    ("TabAdd", |wp, a| {
        let mut t = fs(wp).tabs;
        if a.len() == 0 || !add_stops(&pairs(a, 0), a.unit, &mut t.stops) {
            return err(BAD);
        }
        format(wp, Code::TabSet(t))
    }),
    ("TabDelete", |wp, a| {
        let mut t = fs(wp).tabs;
        let pos = a.wpu(0);
        t.stops.retain(|s| s.pos != pos);
        format(wp, Code::TabSet(t))
    }),
    ("TabLft", |wp, a| hard_tab(wp, a, TabKind::Left)),
    ("TabCenter", |wp, a| hard_tab(wp, a, TabKind::Center)),
    ("TabRight", |wp, a| hard_tab(wp, a, TabKind::Right)),
    ("TabDecimal", |wp, a| hard_tab(wp, a, TabKind::Decimal)),
    ("DecimalAlignmentCharacter", |wp, a| {
        let Some(dec) = a.s(0).chars().next() else { return err(BAD) };
        let thou = fx(wp).thou;
        fmt(wp, Fmt::DecAlign { dec, thou })
    }),
    ("ThousandsSeparator", |wp, a| {
        let Some(thou) = a.s(0).chars().next() else { return err(BAD) };
        let dec = fx(wp).dec;
        fmt(wp, Fmt::DecAlign { dec, thou })
    }),
    // ---- page format
    ("CenterCurrentPage", |wp, a| {
        if a.on(0, true) {
            return format(wp, Code::CenterPage);
        }
        // off: the code(s) of the page the cursor is on go
        ed(wp, |e| {
            e.ensure_layout();
            let pg = e.layout.lines.get(e.layout.line_of(e.cursor)).map_or(1, |l| l.page);
            let (s, t) = e.layout.lines.iter().filter(|l| l.page == pg).fold((usize::MAX, 0), |r, l| (r.0.min(l.start), r.1.max(l.end)));
            let hits: Vec<usize> = (s..t.min(e.doc.els.len())).filter(|k| matches!(e.doc.els[*k], El::Code(Code::CenterPage))).collect();
            if hits.is_empty() {
                return;
            }
            e.snapshot();
            for k in hits.into_iter().rev() {
                e.doc.els.remove(k);
                if e.cursor > k {
                    e.cursor -= 1;
                }
            }
            e.block_anchor = None;
            e.dirty();
        })
    }),
    ("CenterPages", |wp, a| fmt(wp, Fmt::CenterPages(a.on(0, true)))),
    ("ForcePage", |wp, a| match a.int(0) {
        0 => fmt(wp, Fmt::Force { odd: false }),
        1 => fmt(wp, Fmt::Force { odd: true }),
        2 => ed(wp, crate::columns::hard_page),
        _ => err(BAD),
    }),
    ("Suppress", |wp, a| {
        let mut bits = 0u8;
        for k in 0..a.len() {
            bits |= match a.int(k) {
                0 => SUP_PGNUM,
                1 => SUP_PG_BC,
                2 => 4,
                3 => 8,
                4 => 0x10,
                5 => 0x20,
                6 => SUP_WM_A,
                7 => SUP_WM_B,
                _ => return err(BAD),
            };
        }
        if bits == 0 {
            return err(BAD);
        }
        format(wp, Code::Suppress(bits))
    }),
    ("ConditionalEndOfPage", |wp, a| match a.int(0) {
        n @ 1..=10000 => code(wp, Code::Fmt(Fmt::CndlEop(n as u32))),
        _ => err(BAD),
    }),
    ("BlockProtect", |wp, a| {
        let on = a.on(0, true);
        // around the block; without one the code for on (off) alone
        match wp.ed_ref().block_range() {
            Some((s, t)) if on => ed(wp, |e| {
                e.block_anchor = None;
                e.cursor = t;
                e.insert_code(Code::Fmt(Fmt::BlockPro(false)));
                e.cursor = s;
                e.insert_code(Code::Fmt(Fmt::BlockPro(true)));
            }),
            _ => code(wp, Code::Fmt(Fmt::BlockPro(on))),
        }
    }),
    ("SubdividePage", |wp, a| {
        let (c, r) = (a.int_or(0, 1), a.int_or(1, 1));
        if !(1..=32).contains(&c) || !(1..=32).contains(&r) {
            return err(BAD);
        }
        crate::pagex::put_page_code(wp, Fmt::Subdivide(((c, r) != (1, 1)).then_some((c as u32, r as u32))));
        wp.after_edit();
        ok()
    }),
    ("SubdividePageOff", |wp, _| {
        crate::pagex::put_page_code(wp, Fmt::Subdivide(None));
        wp.after_edit();
        ok()
    }),
    ("DoubleSidedPrint", |wp, a| {
        let k = match a.int(0) {
            0 => 0,
            1 => 1,
            2 | 3 => 2,
            _ => return err(BAD),
        };
        crate::pagex::put_page_code(wp, Fmt::Duplex(k));
        wp.after_edit();
        ok()
    }),
    ("Binding", |wp, a| {
        // (the bound edge follows from the paper and the double-sided
        // setting here: left, or top; never right or bottom)
        if !matches!(a.int(0), 0 | 2) || a.wpu(1) < 0 {
            return err(BAD);
        }
        crate::pagex::set_binding(wp, a.wpu(1));
        wp.after_edit();
        ok()
    }),
    ("DelayCodes", |wp, a| {
        // the codes are edited like a header: the macro goes on in them until SubstructureExit
        let n = match a.int(0) {
            n @ 0..=9999 => n as u32,
            _ => return err(BAD),
        };
        let old = crate::pagex::delay_on_page(wp, n);
        let els = old.as_ref().map(|o| o.1.clone()).unwrap_or_default();
        crate::subedit::open(wp, "Delay Codes", els, true, move |wp, els| {
            let els: Vec<El> = els.into_iter().filter(crate::pagex::delayable).collect();
            if els.is_empty() && old.is_none() {
                return;
            }
            crate::pagex::put_page_code(wp, Fmt::Delay(n, els));
        });
        ok()
    }),
    ("MakeItFit", |wp, a| {
        let mut items = [false; 6];
        let list = pairs(a, 1);
        for v in &list {
            match items.get_mut(v.num() as usize) {
                Some(it) if v.num() >= 0.0 => *it = true,
                _ => return err(BAD),
            }
        }
        if a.int(0) < 1 || list.is_empty() {
            return err(BAD);
        }
        let e = wp.ed();
        match crate::extras::make_it_fit(&e.doc, e.metrics(), a.int(0) as u32, &items, 24, std::time::Duration::from_secs(6)) {
            Ok(els) => {
                // the cursor stays in its text (the codes at the top changed)
                let (k0, k1) = (crate::extras::top_run(&e.doc.els), crate::extras::top_run(&els));
                let cur = if e.cursor >= k0 { e.cursor - k0 + k1 } else { k1 };
                e.set_els(els);
                e.cursor = cur.min(e.doc.els.len());
                e.settle_kept();
                wp.after_edit();
                ok()
            }
            Err(why) => err(&why),
        }
    }),
    // ---- paper
    ("PaperSizeSelect", |wp, a| {
        let dim = |k: usize| a.has(k).then(|| a.wpu(k));
        let ty = match a.has(3).then(|| paper_type(a.int(3))) {
            Some(None) => return err(BAD),
            Some(t) => t,
            None => None,
        };
        let Some(p) = find_paper(&crate::fmt::load_papers(), a.s(0).trim(), dim(1), dim(2), ty) else { return err("Paper size not found") };
        crate::fmtmenu::select_paper(wp, &p);
        wp.after_edit();
        ok()
    }),
    ("PaperSize", |_, a| {
        // a definition for the list of Paper Size/Type (where the paper is
        // fed from, and adjustments of the text on it, belong to the printer here)
        let (name, w, h) = (a.s(0).trim().to_string(), a.wpu(2), a.wpu(3));
        let Some(ty) = paper_type(a.int_or(1, 1)) else { return err(BAD) };
        if name.is_empty() || w <= 0 || h <= 0 {
            return err(BAD);
        }
        let mut defs = crate::fmt::load_papers();
        let labels = (ty == "Labels").then(crate::fmt::Labels::default);
        put_paper(&mut defs, PaperDef { name, paper: Paper { w, h, ty: ty.into(), labels } });
        if crate::mac6c::settings_files() {
            crate::fmt::save_papers(&defs);
        }
        ok()
    }),
    ("PaperSizeDelete", |_, a| {
        let name = a.s(0);
        let mut defs = crate::fmt::load_papers();
        let Some(k) = defs.iter().position(|d| d.name.eq_ignore_ascii_case(name.trim())) else { return err("Paper size not found") };
        if defs.len() > 1 && crate::mac6c::settings_files() {
            defs.remove(k);
            crate::fmt::save_papers(&defs);
        }
        ok()
    }),
    // ---- page numbering
    ("PageNumber", |wp, a| match a.int(0) {
        n @ 1..=65535 => page_set(wp, Some(n as u32), None),
        _ => err(BAD),
    }),
    ("PageNumberIncrement", |wp, _| code(wp, num_code(0, NumOp::Inc))),
    ("PageNumberDecrement", |wp, _| code(wp, num_code(0, NumOp::Dec))),
    ("PageNumberMethod", |wp, a| match method(a) {
        Some(m) => page_set(wp, None, Some(m)),
        None => err(BAD),
    }),
    ("PageNumberPosition", |wp, a| match a.int(0) {
        // (the number is printed in the font of the text here)
        p @ 0..=8 => format(wp, Code::PageNumberPos(p as u8)),
        _ => err(BAD),
    }),
    ("PageNumberFormat", |wp, a| {
        // text around the numbers: [page #] (or ^B), [scndy pg #], [chpt #], [vol #]
        let f = crate::fmt::parse_format(&a.s(0));
        if f.is_empty() {
            return err(BAD);
        }
        fmt(wp, Fmt::PgNumStyle(f))
    }),
    ("PageNumberDisplay", |wp, _| code(wp, num_code(0, NumOp::Disp))),
    ("PageNumberDisplayFormat", |wp, _| {
        crate::fmtmenu::insert_page_number(wp);
        ok()
    }),
    ("SecondaryPageNumber", |wp, a| other_num(wp, a, 1, 0)),
    ("SecondaryPageNumberMethod", |wp, a| other_num(wp, a, 1, 1)),
    ("SecondaryPageNumberIncrement", |wp, a| other_num(wp, a, 1, 2)),
    ("SecondaryPageNumberDecrement", |wp, a| other_num(wp, a, 1, 3)),
    ("SecondaryPageNumberDisplay", |wp, a| other_num(wp, a, 1, 4)),
    ("ChapterNumber", |wp, a| other_num(wp, a, 2, 0)),
    ("ChapterNumberMethod", |wp, a| other_num(wp, a, 2, 1)),
    ("ChapterNumberIncrement", |wp, a| other_num(wp, a, 2, 2)),
    ("ChapterNumberDecrement", |wp, a| other_num(wp, a, 2, 3)),
    ("ChapterNumberDisplay", |wp, a| other_num(wp, a, 2, 4)),
    ("VolumeNumber", |wp, a| other_num(wp, a, 3, 0)),
    ("VolumeNumberMethod", |wp, a| other_num(wp, a, 3, 1)),
    ("VolumeNumberIncrement", |wp, a| other_num(wp, a, 3, 2)),
    ("VolumeNumberDecrement", |wp, a| other_num(wp, a, 3, 3)),
    ("VolumeNumberDisplay", |wp, a| other_num(wp, a, 3, 4)),
    // ---- headers, footers, codes kept apart
    ("HeaderA", |wp, a| head_foot(wp, a, 0)),
    ("HeaderB", |wp, a| head_foot(wp, a, 1)),
    ("FooterA", |wp, a| head_foot(wp, a, 2)),
    ("FooterB", |wp, a| head_foot(wp, a, 3)),
    ("HeaderSeparationDistance", |wp, a| match a.wpu(0) {
        d @ 0..=12000 if a.has(0) => fmt(wp, Fmt::HfSep { footer: false, dist: d }),
        _ => err(BAD),
    }),
    ("FooterSeparationDistance", |wp, a| match a.wpu(0) {
        d @ 0..=12000 if a.has(0) => fmt(wp, Fmt::HfSep { footer: true, dist: d }),
        _ => err(BAD),
    }),
    ("InitialCodesDoc", |wp, _| {
        crate::subedit::edit_initial_codes(wp);
        ok()
    }),
    ("InitialCodesSetup", |wp, _| {
        crate::setup::edit_initial_codes(wp);
        ok()
    }),
    // ---- other format, printer functions
    ("Advance", |wp, a| {
        let how = match a.int(0) {
            0 => Adv::Left,
            1 => Adv::Right,
            2 => Adv::ToPos,
            3 => Adv::Up,
            4 => Adv::Down,
            5 => Adv::ToLine,
            _ => return err(BAD),
        };
        code(wp, Code::Fmt(Fmt::Adv(how, a.wpu(1).abs())))
    }),
    ("Kerning", |wp, a| fmt(wp, Fmt::Kern(a.on(0, true)))),
    ("BaselinePlacement", |wp, a| fmt(wp, Fmt::Bline(a.on(0, true)))),
    ("Leading", |wp, a| {
        // (one adjustment in 6.x: for the lines within and between paragraphs)
        let v = a.wpu(0);
        fmt(wp, Fmt::LeadingAdj { primary: v, secondary: v })
    }),
    ("WordLetterSpacing", |wp, a| {
        let sp = |k: usize, cur: Spacing| match a.int(k) {
            _ if !a.has(k) => cur,
            0 => Spacing::Normal,
            100 => Spacing::Optimal,
            p => Spacing::Percent(p.clamp(50, 250) as u16),
        };
        let cur = fx(wp).wrd_ltr;
        fmt(wp, Fmt::WrdLtr { word: sp(0, cur.0), letter: sp(1, cur.1) })
    }),
    ("WordSpacingJustificationLimits", |wp, a| {
        let cur = fx(wp).just_lim;
        let compress = if a.has(0) { a.int(0).clamp(0, 100) as u16 } else { cur.0 };
        let expand = if a.has(1) { a.int(1).clamp(0, 9999) as u16 } else { cur.1 };
        fmt(wp, Fmt::JustLim { compress, expand })
    }),
    ("UnderlineSpaces", |wp, a| {
        let tabs = fx(wp).undrln.1;
        fmt(wp, Fmt::Undrln { spaces: a.on(0, true), tabs })
    }),
    ("UnderlineTabs", |wp, a| {
        let spaces = fx(wp).undrln.0;
        fmt(wp, Fmt::Undrln { spaces, tabs: a.on(0, true) })
    }),
    // ---- settings
    ("DoubleSmartQuote", smart_quotes),
    ("SingleSmartQuote", single_quotes),
    ("HardReturnDisplayCharacter", |wp, a| {
        let c = display_char(a);
        setting(wp, |s| s.env.hard_return_char = c)
    }),
    ("SpaceDisplayCharacter", |wp, a| {
        let c = display_char(a);
        setting(wp, |s| s.env.space_char = c)
    }),
];

// --------------------------------------------------------------- recording

/// A measurement as a macro writes it: inches.
fn inch(w: i32) -> String {
    format!("{}\"", crate::mac6::num_text(w as f64 / 1200.0))
}

fn on_off(b: bool) -> &'static str {
    if b { "On!" } else { "Off!" }
}

fn yes_no(b: bool) -> &'static str {
    if b { "Yes!" } else { "No!" }
}

/// Recording: the command that inserts this code again (None: no command known).
pub fn record(c: &Code) -> Option<String> {
    Some(match c {
        Code::LRMargin { left, right } => format!("MarginLeft({}) MarginRight({})", inch(*left), inch(*right)),
        Code::TBMargin { top, bottom } => format!("MarginTop({}) MarginBottom({})", inch(*top), inch(*bottom)),
        Code::LineSpacing(n) => format!("LineSpacing({})", crate::mac6::num_text(*n as f64 / 100.0)),
        Code::Just(j) => format!(
            "Justification({})",
            match j {
                Justify::Left => "Left!",
                Justify::Full => "Full!",
                Justify::Center => "Center!",
                Justify::Right => "Right!",
                Justify::FullAll => "FullAll!",
            }
        ),
        Code::TabSet(t) => {
            let stops: Vec<String> = t.stops.iter().map(|s| format!("{};{}", inch(s.pos), tab_number(s))).collect();
            let origin = if t.relative { "Relative!" } else { "Absolute!" };
            if stops.is_empty() { format!("TabSet({origin})") } else { format!("TabSet({origin};{{{}}})", stops.join(";")) }
        }
        Code::CenterPage => "CenterCurrentPage(On!)".into(),
        Code::Hyphenation(on) => format!("Hyphenation({})", on_off(*on)),
        Code::WidowOrphan(on) => format!("WidowOrphan({})", on_off(*on)),
        Code::PageNumber(n) => format!("PageNumberMethod(Numbers!) PageNumber({n})"),
        Code::PageNumberPos(p) if *p <= 8 => {
            let names = ["None!", "TopLeft!", "TopCenter!", "TopRight!", "TopAlternating!", "BottomLeft!", "BottomCenter!", "BottomRight!", "BottomAlternating!"];
            format!("PageNumberPosition({};UseDefaultValues!)", names[*p as usize])
        }
        Code::Suppress(bits) => {
            // PageNumbering! (0), PageNumberBottomCenter!, HeaderA!, HeaderB!, FooterA!, FooterB!,
            // WatermarkA!, WatermarkB! (7): written as numbers, which the command table knows no names for
            let names = [SUP_PGNUM, SUP_PG_BC, 4, 8, 0x10, 0x20, SUP_WM_A, SUP_WM_B];
            let v: Vec<String> = (0..8).filter(|&k| bits & names[k] != 0).map(|k| k.to_string()).collect();
            if v.is_empty() {
                return None;
            }
            format!("Suppress({})", v.join(";"))
        }
        Code::HeadFoot { which: which @ 0..=3, occ: Occurrence::Discontinue, .. } => format!("{}(Off!)", ["HeaderA", "HeaderB", "FooterA", "FooterB"][*which as usize]),
        Code::Fmt(f) => match f {
            Fmt::HZone { left, right } => format!("HyphenationZoneLeft({left}) HyphenationZoneRight({right})"),
            Fmt::CancelHyph => "HyphenationIgnore".into(),
            Fmt::ISRt => "HyphenationSoftReturn".into(),
            Fmt::LnHeight(None) => "LineHeight(Auto!)".into(),
            Fmt::LnHeight(Some(h)) if *h > 0 => format!("LineHeight({})", inch(*h)),
            Fmt::LnNum(None) => "LineNumbering(Off!)".into(),
            Fmt::LnNum(Some(n)) => format!(
                "LineNumbering(On!;{};{};;PosNumberFromLeftEdgeOfPage!;{};;{}) LineNumberSet({})",
                if n.restart { "RestartNumbersEachPage!" } else { "DontRestartNumbersEachPage!" },
                if n.count_blank { "CountBlankLines!" } else { "DontCountBlankLines!" },
                inch(n.pos),
                n.every,
                n.start
            ),
            Fmt::JustLim { compress, expand } => format!("WordSpacingJustificationLimits({compress};{expand})"),
            Fmt::Force { odd } => format!("ForcePage({})", if *odd { "Odd!" } else { "Even!" }),
            Fmt::PgNumRoman(n) => format!("PageNumberMethod(LowerRoman!) PageNumber({n})"),
            Fmt::PgNumStyle(s) if !s.contains(['"', '\n']) => format!("PageNumberFormat(\"{}\")", crate::fmt::format_text(s)),
            // (in the Page Number Format in effect where it is recorded)
            Fmt::InsertPgNum(_) => "PageNumberDisplayFormat".into(),
            Fmt::PgNum { which: which @ 0..=3, op } => {
                let name = ["PageNumber", "SecondaryPageNumber", "ChapterNumber", "VolumeNumber"][*which as usize];
                match op {
                    NumOp::Set(n) if *which > 0 => format!("{name}({n})"),
                    NumOp::Set(_) => return None,
                    NumOp::Method(m) => format!("{name}Method({}!)", ["Numbers", "LowerLetters", "UpperLetters", "LowerRoman", "UpperRoman"][*m as usize]),
                    NumOp::Inc => format!("{name}Increment"),
                    NumOp::Dec => format!("{name}Decrement"),
                    NumOp::Disp => format!("{name}Display"),
                }
            }
            Fmt::ParaLeft(v) => format!("MarginAdjustLeft({})", inch(*v)),
            Fmt::ParaRight(v) => format!("MarginAdjustRight({})", inch(*v)),
            Fmt::FirstIndent(v) => format!("FirstLineIndent({})", inch(*v)),
            Fmt::ParaSpacing(n) => format!("ParagraphSpacing({})", crate::mac6::num_text(*n as f64 / 100.0)),
            Fmt::EndCenter => "EndCenterOrAlignment".into(),
            Fmt::DotLeader { ch, spaces } if *ch != '"' => format!("DotLeader(\"{ch}\";{spaces})"),
            Fmt::CenterPages(on) => format!("CenterPages({})", on_off(*on)),
            Fmt::HfSep { footer, dist } => format!("{}SeparationDistance({})", if *footer { "Footer" } else { "Header" }, inch(*dist)),
            Fmt::BarCode(d) => format!("BarcodePOSTNET(\"{}\")", crate::barcode::shown(d)),
            Fmt::Paper(p) if p.labels.is_none() => {
                let ty = PAPER_TYPES.iter().find(|t| t.1 == p.ty)?.1;
                format!("PaperSizeSelect(\"\";{};{};{ty}!)", inch(p.w), inch(p.h))
            }
            Fmt::BlockPro(on) => format!("BlockProtect({})", on_off(*on)),
            Fmt::CndlEop(n) => format!("ConditionalEndOfPage({n})"),
            Fmt::Adv(how, v) => {
                // AdvanceLeft! (0), AdvanceRight!, AdvanceFromLeftEdge!, AdvanceUp!, AdvanceDown!,
                // AdvanceFromTop! (5): numbers, as for Suppress
                let name = match how {
                    Adv::Left => 0,
                    Adv::Right => 1,
                    Adv::ToPos => 2,
                    Adv::Up => 3,
                    Adv::Down => 4,
                    Adv::ToLine => 5,
                };
                format!("Advance({name};{})", inch(*v))
            }
            Fmt::DecAlign { dec, thou } if *dec != '"' && *thou != '"' => format!("DecimalAlignmentCharacter(\"{dec}\") ThousandsSeparator(\"{thou}\")"),
            Fmt::Kern(on) => format!("Kerning({})", on_off(*on)),
            Fmt::Bline(on) => format!("BaselinePlacement({})", on_off(*on)),
            Fmt::LeadingAdj { primary, secondary } if primary == secondary => format!("Leading({})", inch(*primary)),
            Fmt::WrdLtr { word, letter } => {
                let sp = |s: &Spacing| match s {
                    Spacing::Normal => "Normal!".to_string(),
                    Spacing::Optimal => "Optimal!".to_string(),
                    Spacing::Percent(p) => p.to_string(),
                };
                if matches!(word, Spacing::Percent(0 | 100)) || matches!(letter, Spacing::Percent(0 | 100)) {
                    return None;
                }
                format!("WordLetterSpacing({};{})", sp(word), sp(letter))
            }
            Fmt::Undrln { spaces, tabs } => format!("UnderlineSpaces({}) UnderlineTabs({})", yes_no(*spaces), yes_no(*tabs)),
            Fmt::HardTab(k) => match k {
                TabKind::Left => "TabLft",
                TabKind::Center => "TabCenter",
                TabKind::Right => "TabRight",
                TabKind::Decimal => "TabDecimal",
            }
            .into(),
            Fmt::Subdivide(None) => "SubdividePageOff".into(),
            Fmt::Subdivide(Some((c, r))) => format!("SubdividePage({c};{r})"),
            Fmt::Duplex(k @ 0..=2) => format!("DoubleSidedPrint({})", ["None!", "LongEdge!", "ShortEdge!"][*k as usize]),
            Fmt::Binding(w) if *w > 0 => format!("Binding(LeftEdge!;{})", inch(*w)),
            _ => return None,
        },
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mac6_tests::{run, start, text, wp};

    /// Every code `record` writes a command for comes back from that command.
    #[test]
    fn recorded_layout_commands_insert_the_same_code() {
        let ts = |stops: &[(i32, TabKind, bool)], relative| TabSet { stops: stops.iter().map(|&(pos, kind, dot_leader)| TabStop { pos, kind, dot_leader }).collect(), relative };
        let mut codes = vec![
            Code::LRMargin { left: 1800, right: 2400 },
            Code::TBMargin { top: 2400, bottom: 1800 },
            Code::LineSpacing(150),
            Code::TabSet(ts(&[(1200, TabKind::Left, false), (3000, TabKind::Center, false), (4800, TabKind::Right, true), (6000, TabKind::Decimal, false)], false)),
            Code::TabSet(ts(&[(600, TabKind::Decimal, true)], true)),
            Code::CenterPage,
            Code::Hyphenation(true),
            Code::Hyphenation(false),
            Code::WidowOrphan(true),
            Code::PageNumber(5),
            Code::PageNumberPos(6),
            Code::PageNumberPos(0),
            Code::Suppress(SUP_PGNUM | 4 | 0x20 | SUP_WM_A),
            Code::Suppress(SUP_PG_BC | 8 | 0x10 | SUP_WM_B),
            Code::HeadFoot { which: 2, occ: Occurrence::Discontinue, els: vec![] },
        ];
        codes.extend([Justify::Left, Justify::Full, Justify::Center, Justify::Right, Justify::FullAll].map(Code::Just));
        let mut f = vec![
            Fmt::HZone { left: 8, right: 4 },
            Fmt::CancelHyph,
            Fmt::ISRt,
            Fmt::LnHeight(None),
            Fmt::LnHeight(Some(360)),
            Fmt::LnNum(None),
            Fmt::LnNum(Some(LineNum { count_blank: false, every: 2, pos: 600, start: 3, restart: false })),
            Fmt::JustLim { compress: 40, expand: 300 },
            Fmt::Force { odd: true },
            Fmt::Force { odd: false },
            Fmt::PgNumRoman(4),
            Fmt::PgNumStyle("Page \u{2} of chapter \u{4}".into()),
            Fmt::InsertPgNum("\u{2}".into()),
            Fmt::Paper(Paper { w: 10200, h: 16800, ty: "Standard".into(), labels: None }),
            Fmt::BlockPro(true),
            Fmt::BlockPro(false),
            Fmt::CndlEop(4),
            Fmt::DecAlign { dec: ',', thou: '.' },
            Fmt::Kern(true),
            Fmt::Bline(true),
            Fmt::LeadingAdj { primary: 120, secondary: 120 },
            Fmt::WrdLtr { word: Spacing::Normal, letter: Spacing::Percent(80) },
            Fmt::WrdLtr { word: Spacing::Optimal, letter: Spacing::Optimal },
            Fmt::Undrln { spaces: false, tabs: true },
            Fmt::Subdivide(Some((2, 1))),
            Fmt::Duplex(1),
            Fmt::Binding(600),
            Fmt::ParaLeft(600),
            Fmt::ParaRight(-300),
            Fmt::FirstIndent(360),
            Fmt::ParaSpacing(150),
            Fmt::EndCenter,
            Fmt::DotLeader { ch: '-', spaces: 2 },
            Fmt::CenterPages(true),
            Fmt::CenterPages(false),
            Fmt::HfSep { footer: false, dist: 600 },
            Fmt::HfSep { footer: true, dist: 300 },
            Fmt::BarCode("123456789".into()),
        ];
        f.extend([Adv::Left, Adv::Right, Adv::ToPos, Adv::Up, Adv::Down, Adv::ToLine].map(|a| Fmt::Adv(a, 1200)));
        f.extend([TabKind::Left, TabKind::Center, TabKind::Right, TabKind::Decimal].map(Fmt::HardTab));
        for which in 0..4u8 {
            let mut ops = vec![NumOp::Method(NumMethod::UpperLetters), NumOp::Inc, NumOp::Dec, NumOp::Disp];
            if which > 0 {
                ops.push(NumOp::Set(7));
            }
            f.extend(ops.into_iter().map(|op| Fmt::PgNum { which, op }));
        }
        codes.extend(f.into_iter().map(Code::Fmt));
        for c in codes {
            let src = record(&c).unwrap_or_else(|| panic!("no command for {c:?}"));
            let mut w = wp();
            start(&mut w, &format!("Type(\"a\") HardReturn {src}"));
            assert!(crate::mac6_vm::last_error(&w).is_none(), "{src}: {:?}", crate::mac6_vm::last_error(&w));
            assert!(w.ed_ref().doc.els.contains(&El::Code(c.clone())), "{src} gave {}", text(&w));
        }
    }

    fn check(cases: &[(&str, &str)]) {
        for (src, want) in cases {
            assert_eq!(run(src), *want, "{src}");
        }
    }

    /// What the reader of this program makes of the documents the real 6.2 saved for these macros.
    #[test]
    fn layout_as_the_real_6_2() {
        // as the real 6.2 (the codes of these cases stand where 6.2 puts them too: at the
        // start of a paragraph or page; the real 6.2 moves them there from elsewhere)
        check(&[
            ("Type(\"a\") HardReturn MarginLeft(1.5\") MarginRight(2\") Type(\"x\") HardPageBreak MarginTop(2\") MarginBottom(1.5\") Type(\"y\")", "a\n[L/R Mar:1.5\",2\"]x[HPg][T/B Mar:2\",1.5\"]y"),
            ("Type(\"a\") HardReturn LineSpacing(2) Justification(Center!) Type(\"x\") HardReturn Justification(FullAll!) Type(\"y\")", "a\n[Ln Spacing:2][Just:Center]x\n[Just:Full, All Lines]y"),
            ("Type(\"a\") HardPageBreak CenterCurrentPage(On!) Type(\"b\") HardPageBreak CenterPages(On!) Type(\"c\")", "a[HPg][Center Pg]b[HPg][Cntr Pgs:On]c"),
            ("Type(\"a\") HardPageBreak PageNumber(5) PageNumberMethod(LowerRoman!) PageNumberPosition(BottomCenter!;UseDefaultValues!) Type(\"b\") PageNumberIncrement PageNumberDisplay Type(\"c\")", "a[HPg][Pg Num:v][Pg Numbering:Bottom Center]b[Pg Num Inc][Pg Num Disp]c"),
            ("Type(\"a\") HardPageBreak HeaderA(Create!;AllPages!) Type(\"h\") SubstructureExit FooterB(Create!;OddPages!) Type(\"f\") SubstructureExit Type(\"b\")", "a[HPg][Header A:Every page;h][Footer B:Odd pages;f]b"),
            ("Type(\"a\") HardReturn MarginAdjustLeft(0.5\") MarginAdjustRight(0.25\") FirstLineIndent(0.3\") ParagraphSpacing(1.5) Type(\"b\")", "a\n[Lft Mar Adj:0.5\"][Rgt Mar Adj:0.25\"][First Ln Ind:0.3\"][Para Spacing:1.5]b"),
            ("Type(\"a\") HardPageBreak ChapterNumber(3) ChapterNumberMethod(UpperRoman!) VolumeNumber(2) SecondaryPageNumber(4) Type(\"b\") ChapterNumberDisplay SecondaryPageNumberIncrement VolumeNumberDisplay", "a[HPg][Chap Num Set:3][Chap Num Meth:Uppercase Roman][Vol Num Set:2][Sec Pg Num Set:4]b[Chap Num Disp][Sec Pg Num Inc][Vol Num Disp]"),
            ("Type(\"a\") HardPageBreak HeaderSeparationDistance(0.5\") FooterSeparationDistance(0.25\") Type(\"b\") DotLeader(\"-\";2) Type(\"c\")", "a[HPg][Header Sep:0.5\"][Footer Sep:0.25\"]b[Dot Lead Char:-,2]c"),
            ("Type(\"a\") Center Type(\"b\") EndCenterOrAlignment Type(\"c\") HardReturn Type(\"x\") TabCenter Type(\"d\") TabRight Type(\"e\")", "a[Center]b[End Cntr/Align]c\nx[CNTR TAB]d[RGT TAB]e"),
        ]);
    }

    #[test]
    fn margins_and_line_format() {
        check(&[
            ("MarginLeft(1.5\") Type(\"x\")", "[L/R Mar:1.5\",1\"]x"),
            // one code holds both sides: the other one comes from the format in effect
            ("MarginLeft(1.5\") MarginRight(2\") Type(\"x\") MarginTop(2\") MarginBottom(1.5\")", "[L/R Mar:1.5\",2\"]x[T/B Mar:2\",1.5\"]"),
            ("LineSpacing(1.5) Justification(Center!) Type(\"x\") HardReturn Justification(FullAll!) LineHeight(0.3\") LineHeight(Auto!)", "[Ln Spacing:1.5][Just:Center]x\n[Just:Full, All Lines][Ln Height:Auto]"),
            ("LineNumbering(On!;RestartNumbersEachPage!;DontCountBlankLines!;;PosNumberFromLeftMargin!;0.5\";;2) Type(\"a\") LineNumberSet(4) LineNumbering(Off!)", "[Ln Num:On]a[Ln Num:Off]"),
            ("WidowOrphan(On!) Hyphenation(On!) HyphenationZoneLeft(8) HyphenationZoneRight(5) Type(\"a\") HyphenationIgnore HyphenationSoftReturn", "[W/O On][Hyph On][HZone:8%,5%]a[/][ISRt]"),
        ]);
        assert_eq!(run("ONERROR(e) LineSpacing(0) QUIT LABEL(e) Type(\"err\")"), "err");
    }

    #[test]
    fn tabs() {
        check(&[
            ("TabSet(Absolute!;{1\";TabLeft!;2.5\";TabCenter!;4\";TabRightDot!}) Type(\"x\") HardReturn TabAdd(5\";TabDecimal!) TabDelete(1\")", "[Tab Set:Abs; 1,2.5C,4R.]x\n[Tab Set:Abs; 2.5C,4R.,5D]"),
            ("TabSet(Relative!;0.5\";TabLeft!;1\";TabDecimalDot!) TabLft Type(\"a\") TabCenter TabRight TabDecimal DecimalAlignmentCharacter(\",\") ThousandsSeparator(\".\")", "[Tab Set:Rel; 0.5,1D.][TAB]a[CNTR TAB][RGT TAB][DEC TAB][Decml/Algn Char:,,.]"),
        ]);
    }

    #[test]
    fn paragraph_format() {
        check(&[
            ("MarginAdjustLeft(0.5\") MarginAdjustRight(-0.25\") Type(\"x\") FirstLineIndent(0.3\") ParagraphSpacing(1.5)", "[Lft Mar Adj:0.5\"][Rgt Mar Adj:-0.25\"][First Ln Ind:0.3\"][Para Spacing:1.5]x"),
            // at the start of the paragraph the cursor is in; one of the same kind there is replaced
            ("Type(\"a\") HardReturn Type(\"b\") MarginAdjustLeft(0.5\") Type(\"c\") MarginAdjustLeft(1\")", "a\n[Lft Mar Adj:1\"]bc"),
            ("Type(\"a\") Center Type(\"b\") EndCenterOrAlignment DotLeader(\"-\";2) Type(\"c\")", "a[Center]b[End Cntr/Align][Dot Lead Char:-,2]c"),
        ]);
    }

    #[test]
    fn page_format() {
        check(&[
            ("CenterCurrentPage(On!) CenterPages(On!) Type(\"a\") CenterCurrentPage(Off!) CenterPages(Off!)", "[Cntr Pgs:On]a[Cntr Pgs:Off]"),
            ("ForcePage(Odd!) Type(\"a\") ForcePage(New!) Type(\"b\") Suppress(0;3)", "[Force:Odd]a[HPg]b[Suppress:PgNum,HB]"),
            ("Suppress(0;2;6) Type(\"a\") ConditionalEndOfPage(4) Type(\"b\") BlockProtect(On!) Type(\"c\") BlockProtect(Off!)", "[Suppress:PgNum,HA,WA]a[Cndl EOP:4]b[Block Pro:On]c[Block Pro:Off]"),
            ("Type(\"abc def\") PosDocTop BlockOn(CharMode!) PosWordNext BlockProtect(On!)", "[Block Pro:On]abc [Block Pro:Off]def"),
            ("Type(\"a\") SubdividePage(2;1) Type(\"b\") DoubleSidedPrint(LongEdge!) Binding(LeftEdge!;0.5\") Type(\"c\") SubdividePageOff", "[Binding Width:0.5\"][Dbl-Sided Print:Long Edge][Subdivide Page:Off]abc"),
            ("Type(\"a\") DelayCodes(2) MarginLeft(2\") SubstructureExit Type(\"b\")", "[Delay:2]ab"),
            ("Type(\"a\") PaperSizeSelect(\"\";8.5\";14\";Standard!) Type(\"b\")", "a[Paper Sz/Typ:8.5\" x 14\",Standard]b"),
        ]);
        assert_eq!(run("ONERROR(e) Suppress(9) QUIT LABEL(e) Type(\"err\")"), "err");
    }

    #[test]
    fn page_numbering() {
        check(&[
            // a number and its method right after each other make one code
            ("PageNumber(5) PageNumberMethod(LowerRoman!) PageNumberPosition(BottomCenter!;UseDefaultValues!) PageNumberFormat(\"Page [page #]\") PageNumberDisplay Type(\"b\") PageNumberDisplayFormat PageNumberIncrement PageNumberDecrement Type(\"c\")", "[Pg Num:v][Pg Numbering:Bottom Center][Pg Num Style:Page ^B][Pg Num Disp]b[Insert Pg Num:Page ^B][Pg Num Inc][Pg Num Dec]c"),
            ("PageNumberMethod(UpperLetters!) PageNumber(3) Type(\"a\") PageNumber(2) PageNumberMethod(Numbers!) Type(\"b\") PageNumberMethod(LowerRoman!)", "[Pg Num:3][Pg Num Meth:Uppercase Letters]a[Pg Num:2]b[Pg Num Meth:Lowercase Roman]"),
            ("SecondaryPageNumber(3) ChapterNumber(2) VolumeNumber(4) ChapterNumberMethod(UpperRoman!) Type(\"b\") ChapterNumberDisplay SecondaryPageNumberIncrement VolumeNumberDecrement VolumeNumberDisplay SecondaryPageNumberDisplay PageNumberFormat(\"[chpt #]-[page #]\")", "[Sec Pg Num Set:3][Chap Num Set:2][Vol Num Set:4][Chap Num Meth:Uppercase Roman]b[Chap Num Disp][Sec Pg Num Inc][Vol Num Dec][Vol Num Disp][Sec Pg Num Disp][Pg Num Style:[chpt #]-^B]"),
        ]);
    }

    #[test]
    fn headers_and_footers() {
        check(&[
            // the macro goes on inside the header until SubstructureExit; Edit! starts at its top
            ("HeaderA(Create!;AllPages!) Type(\"head\") SubstructureExit Type(\"body\") FooterB(Create!;OddPages!) Type(\"foot\") SubstructureExit HeaderA(Edit!) Type(\"2\") SubstructureExit Type(\"z\") HeaderA(Off!)", "[Header A:Every page;2head]body[Footer B:Odd pages;foot]z[Header A:Discontinue]"),
            ("HeaderSeparationDistance(0.5\") FooterSeparationDistance(0.25\") Type(\"a\")", "[Header Sep:0.5\"][Footer Sep:0.25\"]a"),
        ]);
    }

    #[test]
    fn other_format_and_printer_functions() {
        // (the command table has no names for the types of Advance: numbers)
        let got = run("Type(\"a\") Advance(4;1\") Type(\"b\") Advance(2;3\") Kerning(On!) Leading(0.1\") BaselinePlacement(On!) WordLetterSpacing(Normal!;80) WordSpacingJustificationLimits(40;300) UnderlineSpaces(No!) UnderlineTabs(Yes!)");
        assert!(got.starts_with("a[AdvDn:1\"]b[AdvToPos:3\"][Kern:On][Leading Adj:0.1\",0.1\"][Bline:On][Wrd/Ltr Spacing:Normal,80% of Optimal][Just Lim:40,300]"), "{got}");
    }

    #[test]
    fn settings() {
        let mut w = wp();
        start(&mut w, "HardReturnDisplayCharacter(\"<\") SpaceDisplayCharacter(\"·\") DoubleSmartQuote(Off!)");
        assert_eq!((w.settings.env.hard_return_char.as_str(), w.settings.env.space_char.as_str(), w.settings.ext.smart_quotes), ("<", "·", false));
        start(&mut w, "HardReturnDisplayCharacter(\"\") SingleSmartQuote(On!)");
        // (the two kinds are switched each for itself)
        let double = w.settings.ext.smart_quotes;
        assert_eq!((w.settings.env.hard_return_char.as_str(), double, w.settings.ext.qc.single_on(double)), ("", false, true));
    }
}
