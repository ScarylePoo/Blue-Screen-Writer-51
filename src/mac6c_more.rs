//! Product commands of the 6.x macro language (see `mac6c.rs`): the
//! functions added after the first round outside graphics: Insert
//! Filename, table lines and their colours, outline families and outline
//! styles, Print Preview menus, speller and font setup, hypertext,
//! QuickMark, styles and their libraries, sort and delimited text options.
//!
//! As everywhere: each command calls what the menu choice calls.  A
//! command of 6.x whose feature this program does not have has no handler
//! here (the macro then stops with "not available").

use crate::doc::{Code, El, EnterAction, FontSpec, LineStyle, ParNumDef, StyleDef, StyleKind};
use crate::fmt::Fmt;
use crate::keys::{Func, Input};
use crate::linefill::{self, Pen, Rgb3};
use crate::mac6::Val;
use crate::mac6_vm::{Args, H, R, Stop, err, ok};
use crate::mac6c::{code, headless};
use crate::mac6c_gfx::{pen_color, rgb_arg, shade_arg, shaded};
use crate::settings::Settings;
use crate::styles_sys as sys;
use crate::tables::tblx::{self, LookX};
use crate::tables::{self, Slot, Table};
use crate::ui::Wp;
use std::cell::RefCell;
use std::path::PathBuf;

const INVALID: &str = "Invalid parameter";

thread_local! {
    /// OutlineStyleEditBegin … End: the style being edited and the
    /// document's styles as they were (for Cancel).
    static OSTYLE: RefCell<Option<(String, Vec<StyleDef>)>> = const { RefCell::new(None) };
    /// GraphicsFontsSelectBegin … End: the fonts the font lists leave out.
    static HIDDEN: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
}

// ----------------------------------------------------------------- helpers

/// Change a setting as Setup does (saved and applied; a headless run
/// leaves the settings file alone).
fn setting(wp: &mut Wp, f: impl FnOnce(&mut Settings)) -> R {
    if headless() {
        let mut s = wp.settings.clone();
        f(&mut s);
        s.apply(wp);
    } else {
        crate::setup::change(wp, f);
    }
    wp.after_edit();
    ok()
}

fn reselect(wp: &mut Wp, _: &Args) -> R {
    let e = wp.ed();
    // (offsets noted before later edits: kept inside the document, the cursor settled)
    if let Some((a, c)) = e.last_block {
        let n = e.doc.els.len();
        e.cursor = c.min(n);
        e.settle();
        e.block_anchor = Some(a.min(n));
        e.dirty();
    }
    wp.after_edit();
    ok()
}

/// A file name of Setup (empty: none).
fn path_arg(a: &Args, i: usize) -> Option<PathBuf> {
    let t = a.s(i).trim().to_string();
    (!t.is_empty()).then(|| PathBuf::from(t))
}

fn modified(wp: &mut Wp) -> R {
    let e = wp.ed();
    e.modified = true;
    e.relayout();
    wp.after_edit();
    ok()
}

// ------------------------------------------------------------------ tables

fn cur_table(wp: &Wp) -> Result<(Table, usize, usize), Stop> {
    let e = wp.ed_ref();
    let t = tables::table_at(&e.doc.els, e.cursor).ok_or_else(|| Stop::Error("Not in a table".into()))?;
    let (r, c) = t.locate(e.cursor).ok_or_else(|| Stop::Error("Not in a table".into()))?;
    Ok((t, r, c))
}

/// Table Lines, Default Line: the line of the whole table (`None`: the
/// table's own single and double lines again).
fn default_line(wp: &mut Wp, f: impl FnOnce(Option<Pen>) -> Option<Pen>) -> R {
    cur_table(wp)?;
    crate::tbllook::change(wp, |x| x.line = f(x.line).filter(|p| *p != Pen::default()));
    ok()
}

/// The colour of the parameters (name or red, green, blue; shading):
/// `None` for black, the pen's own.
fn color_args(a: &Args) -> Result<Option<Rgb3>, Stop> {
    let Some(c) = rgb_arg(a, 0)? else { return err(INVALID) };
    Ok(pen_color(shaded(c, shade_arg(a, 4))))
}

/// The lines around the cell of the cursor (with Block on: around each
/// cell of the block) get this colour (`None`: the colour of the line
/// style again), each keeping its style.  The line between two cells is
/// set on both, so either side gives the same.
fn cell_line_color(wp: &mut Wp, color: Option<Rgb3>) -> R {
    let (t, r, c) = cur_table(wp)?;
    let e = wp.ed();
    let from = e.block_anchor.filter(|a| *a > t.def && *a <= t.off).and_then(|a| t.locate(a));
    e.block_anchor = None;
    let els = &wp.ed_ref().doc.els;
    let info = tblx::Info::of(els, &t);
    let shown = tblx::resolved(els, &t, &info);
    let slots = t.slots(els);
    let owner = |r: usize, c: usize| match slots.get(r).and_then(|row| row.get(c)) {
        Some(Slot::Covered { r, c }) => Some((*r, *c)),
        Some(_) => Some((r, c)),
        None => None,
    };
    let fmt = |rc: (usize, usize)| t.fmt_of(els, rc.0, rc.1).map(|x| x.1).unwrap_or_default();
    let (a, b) = (from.unwrap_or((r, c)), (r, c));
    let mut looks: Vec<((usize, usize), LookX)> = vec![];
    let mut set = |rc: (usize, usize), side: usize, p: Pen| {
        if let Some(k) = looks.iter().position(|x| x.0 == rc) {
            looks[k].1.pens[side] = Some(p);
        } else {
            let mut l = info.look(rc.0, rc.1);
            l.pens[side] = Some(p);
            looks.push((rc, l));
        }
    };
    for rr in a.0.min(b.0)..=a.0.max(b.0).min(t.rows.len() - 1) {
        for cc in a.1.min(b.1)..=a.1.max(b.1) {
            let Some(o) = owner(rr, cc) else { continue };
            // the neighbour on each side (left, right, top, bottom) and its side facing this cell
            let next = [(cc.checked_sub(1).and_then(|x| owner(rr, x)), 1), (owner(rr, cc + 1), 0), (rr.checked_sub(1).and_then(|x| owner(x, cc)), 3), (owner(rr + 1, cc), 2)];
            for (side, (n, opp)) in next.into_iter().enumerate() {
                if n == Some(o) {
                    continue; // inside a joined cell
                }
                let style = fmt(o).lines[side].or(n.and_then(|n| fmt(n).lines[opp])).unwrap_or(if n.is_none() { LineStyle::Double } else { LineStyle::Single });
                let now = shown.get(rr).and_then(|row| row.get(cc)).and_then(|l| l.pens[side]).unwrap_or(Pen::from_line(style));
                let p = Pen { color, ..now };
                set(o, side, p);
                if let Some(n) = n {
                    set(n, opp, p);
                }
            }
        }
    }
    tblx::change(wp, move |_, _, _, _| (vec![], vec![], vec![], looks));
    ok()
}

/// A line style of the language as the pen of a table's default line.
fn table_pen(n: i64) -> Result<Option<u8>, Stop> {
    Ok(Some(match n {
        0 => linefill::SINGLE,
        1 => linefill::DOUBLE,
        2 => linefill::DASHED,
        3 => linefill::DOTTED,
        4 => linefill::THICK,
        5 => linefill::EXTRA_THICK,
        6 => linefill::THIN_THICK,
        7 => linefill::THICK_THIN,
        127 => linefill::NONE,
        126 => return Ok(None),
        _ => return err("Line style not available"),
    }))
}

// ----------------------------------------------------------------- outline

/// An outline style of the parameter: a name, or a number of the
/// predefined outline styles of 6.x.
fn outline_name(v: &Val) -> Result<String, Stop> {
    Ok(match v {
        Val::Str(s) if !s.trim().is_empty() => s.trim().to_string(),
        Val::Num(n) => match *n as i64 {
            45 => "Paragraph",
            46 => "Outline",
            47 => "Legal",
            48 => "Bullets",
            49 => "Headings",
            51 => "Numbers",
            _ => return err("Outline style not available"),
        }
        .to_string(),
        _ => return err(INVALID),
    })
}

/// Only the document's outline styles (Location CurrentDoc!, or none said).
fn in_doc(a: &Args, i: usize) -> Result<(), Stop> {
    if a.int_or(i, 0) != 0 {
        return err("Only the outline styles of the document can be changed by a macro here");
    }
    Ok(())
}

/// The outline style `name` of the document's style list; a predefined
/// one is taken into it first (as Outline Style, Edit does).
fn outline_into_doc(wp: &mut Wp, name: &str) -> Result<String, Stop> {
    let doc = &wp.ed_ref().doc;
    if let Some(s) = sys::user_outlines(&doc.styles).iter().find(|s| s.name.eq_ignore_ascii_case(name)) {
        return Ok(s.name.clone());
    }
    let Some((n, d)) = sys::OUTLINES.iter().find(|o| o.0.eq_ignore_ascii_case(name)) else { return err("Outline style not found") };
    let def = sys::outline_def(n).unwrap_or_else(crate::styles::default_def);
    let e = wp.ed();
    e.doc.styles.push(StyleDef { name: n.to_string(), kind: StyleKind::Outline, description: d.to_string(), on: vec![El::Code(Code::ParNumDef(def))], ..Default::default() });
    sys::sort(&mut e.doc.styles);
    e.modified = true;
    Ok(n.to_string())
}

/// Change the outline style being edited.
fn outline_edit(wp: &mut Wp, f: impl FnOnce(&mut StyleDef)) -> R {
    let Some(name) = OSTYLE.with(|s| s.borrow().as_ref().map(|x| x.0.clone())) else { return err("OutlineStyleEditBegin comes first") };
    let Some(st) = wp.ed().doc.styles.iter_mut().find(|s| s.name == name) else { return err("Outline style not found") };
    f(st);
    modified(wp)
}

/// The numbering definition of an outline style.
fn style_def(s: &mut StyleDef) -> Option<&mut ParNumDef> {
    s.on.iter_mut().find_map(|e| match e {
        El::Code(Code::ParNumDef(d)) => Some(d),
        _ => None,
    })
}

/// The level styles of an outline style: `Name 1` … `Name 8`.
fn level_names(name: &str) -> Vec<String> {
    (1..=8).map(|k| format!("{name} {k}")).collect()
}

// ------------------------------------------------------------------ styles

/// A style of the parameter: a name, or a number of the system styles of
/// 6.x (here: the headings).
fn style_name(v: &Val) -> Result<String, Stop> {
    match v {
        Val::Str(s) => Ok(s.trim().to_string()),
        Val::Num(n) if (68.0..=75.0).contains(n) => Ok(format!("Heading {}", *n as i64 - 67)),
        Val::Num(n) if *n == 0.0 => Ok(String::new()),
        _ => err("Style not available"),
    }
}

// ---------------------------------------------------------------- commands

pub const CMDS: &[(&str, H)] = &[
    // ---- Writing Tools of 6.2: QuickCorrect's options, Disable Speller/Grammar, the box itself
    ("CapBeginSentence", |wp, a| {
        let on = a.on(0, true);
        setting(wp, |s| s.ext.qc.capitalize = on)
    }),
    ("IrregularCap", |wp, a| {
        let on = a.on(0, true);
        setting(wp, |s| s.ext.qc.two = Some(on))
    }),
    ("SingleSpaceInSentence", |wp, a| {
        let on = a.on(0, true);
        setting(wp, |s| s.ext.qc.double_space = on)
    }),
    ("EndOfSentenceSpacing", |wp, a| match a.int(0) {
        n @ 0..=2 => setting(wp, |s| s.ext.qc.sentence = n as u8),
        _ => err(INVALID),
    }),
    ("UseRegQuotesWithNumbers", |wp, a| {
        let on = a.on(0, true);
        setting(wp, |s| s.ext.qc.regular_numbers = on)
    }),
    ("SpellerGrammatikDisable", |wp, _| {
        crate::wtools::toggle_proof(wp);
        ok()
    }),
    ("WritingToolsDlg", |wp, _| {
        crate::wtools::writing_tools(wp);
        ok()
    }),
    // ---- the block that was on last, on again (as it stands now in the document)
    ("ReselectLastBlock", reselect),
    ("ReselectLastSelection", reselect),
    // ---- Repeat (Ctrl-R of 6.2, Esc of 5.1): the count is asked for, the next key is repeated
    ("RepeatDlg", |wp, _| {
        wp.pending_repeat = Some(u32::MAX);
        wp.message = Some(format!("Repeat Value = {}", wp.repeat_value));
        ok()
    }),
    // ---- Table Options, Auto Row Insert (Tab in the last cell adds a row)
    ("TableAutoRowInsert", |wp, a| {
        cur_table(wp)?;
        let yes = a.on(0, true);
        tables::change_opt(wp, |o| o.no_auto_row = !yes);
        ok()
    }),
    // ---- Insert Filename (Format, Other): the code shows the name the document is saved under
    ("InsertFilename", |wp, _| code(wp, Code::Fmt(Fmt::FileName { path: false }))),
    ("InsertFilenameWithPath", |wp, _| code(wp, Code::Fmt(Fmt::FileName { path: true }))),
    ("InsertFilenameDlg", |wp, _| {
        wp.push(crate::counters::filename_menu());
        ok()
    }),
    // ---- boxes of the program that a key opens
    ("Help", |wp, _| {
        wp.edit_func(Func::Help, 0);
        ok()
    }),
    ("SearchDlg", |wp, _| {
        wp.edit_func(Func::SearchFwd, 0);
        ok()
    }),
    ("FileSaveDlg", |wp, _| {
        wp.edit_func(Func::Save, 0);
        ok()
    }),
    ("SpellerEditSupDictionary", |wp, _| {
        let lang = {
            let e = wp.ed_ref();
            crate::aids::spell_lang_at(wp, &e.doc.els, e.cursor)
        };
        wp.push(crate::spellsetup::pick_screen(&lang));
        ok()
    }),
    // ---- table lines: the default line of the table, the colour of the lines of cells
    ("TableDefaultLine", |wp, a| {
        let style = table_pen(a.int(0))?;
        default_line(wp, |p| match style {
            Some(s) => Some(Pen { style: s, color: p.and_then(|p| p.color) }),
            None => p.and_then(|p| p.color).map(|c| Pen { style: linefill::SINGLE, color: Some(c) }),
        })
    }),
    ("TableDefaultLineColor", |wp, a| {
        let color = color_args(a)?;
        default_line(wp, |p| Some(Pen { color, ..p.unwrap_or_default() }))
    }),
    ("TableUseDefaultLinesColor", |wp, _| default_line(wp, |p| p.map(|p| Pen { color: None, ..p }))),
    ("TableCellLineColor", |wp, a| {
        let color = color_args(a)?;
        cell_line_color(wp, color)
    }),
    ("TableCellUseLineColor", |wp, _| cell_line_color(wp, None)),
    // ---- outline families (Outline, Hide/Show): hidden, not deleted
    ("OutlineFamilyHide", |wp, a| {
        if a.int_or(0, 1) == 0 {
            crate::outline::show_family(wp);
        } else {
            crate::outline::hide_family(wp);
        }
        ok()
    }),
    // (the parameter of 6.x says nothing more here: the family comes back as it was hidden)
    ("OutlineFamilyShow", |wp, _| {
        crate::outline::show_family(wp);
        ok()
    }),
    ("OutlineBeginNewDlg", |wp, _| {
        let s = crate::styles_ui::outline_list(wp);
        wp.push(s);
        ok()
    }),
    // ---- outline styles of the document (a style of type Outline whose codes are the numbering definition)
    ("OutlineStyleCreate", |wp, a| {
        in_doc(a, 1)?;
        let name = a.s(0).trim().to_string();
        let doc = &wp.ed_ref().doc;
        if name.is_empty() || sys::OUTLINES.iter().any(|o| o.0.eq_ignore_ascii_case(&name)) || crate::styles::find_style(doc, &name).is_some() {
            return err("Duplicate style name");
        }
        let def = ParNumDef { outline_style: name.clone(), ..crate::styles::def_at(doc, wp.ed_ref().cursor) };
        let before = doc.styles.clone();
        let e = wp.ed();
        e.doc.styles.push(StyleDef { name: name.clone(), kind: StyleKind::Outline, on: vec![El::Code(Code::ParNumDef(def))], ..Default::default() });
        sys::sort(&mut e.doc.styles);
        // (as the box of 6.x: the new style is being edited)
        OSTYLE.with(|s| *s.borrow_mut() = Some((name, before)));
        modified(wp)
    }),
    ("OutlineStyleEditBegin", |wp, a| {
        in_doc(a, 1)?;
        let want = outline_name(&a.val(0))?;
        let before = wp.ed_ref().doc.styles.clone();
        let name = outline_into_doc(wp, &want)?;
        OSTYLE.with(|s| *s.borrow_mut() = Some((name, before)));
        ok()
    }),
    ("OutlineStyleEditEnd", |wp, a| {
        let Some((_, before)) = OSTYLE.with(|s| s.borrow_mut().take()) else { return err("OutlineStyleEditBegin comes first") };
        if !a.on(0, true) {
            wp.ed().doc.styles = before;
        }
        modified(wp)
    }),
    ("OutlineStyleDescription", |wp, a| {
        let d = a.s(0);
        outline_edit(wp, |s| s.description = d)
    }),
    ("OutlineStyleNumberFormat", |wp, a| {
        let k = a.int(0);
        let Val::Str(f) = a.val(1) else { return err(INVALID) };
        if !(1..=8).contains(&k) {
            return err(INVALID);
        }
        let k = k as usize;
        outline_edit(wp, |s| {
            if let Some(d) = style_def(s) {
                // (a format that starts with a period hangs on the level before, as legal numbers do)
                let attach = k > 1 && f.trim_start().starts_with('.');
                let start = d.levels[k - 1].start;
                d.levels[k - 1] = crate::styles::level_from_display(&f, k, attach, k.checked_sub(2).and_then(|i| d.levels.get(i)), start);
            }
        })
    }),
    ("OutlineStyleRename", |wp, a| {
        let new = a.s(0).trim().to_string();
        let Some(old) = OSTYLE.with(|s| s.borrow().as_ref().map(|x| x.0.clone())) else { return err("OutlineStyleEditBegin comes first") };
        if sys::OUTLINES.iter().any(|o| o.0 == old) {
            return err("A predefined outline style cannot be renamed");
        }
        if new.is_empty() || new != old && (sys::OUTLINES.iter().any(|o| o.0.eq_ignore_ascii_case(&new)) || crate::styles::find_style(&wp.ed_ref().doc, &new).is_some()) {
            return err(INVALID);
        }
        let doc = &mut wp.ed().doc;
        // the style and its level styles, what refers to them, the numbering definitions that name it
        for (o, n) in std::iter::once((old.clone(), new.clone())).chain(level_names(&old).into_iter().zip(level_names(&new))) {
            if let Some(s) = doc.styles.iter_mut().find(|s| s.name == o) {
                s.name = n.clone();
                if let Some(d) = style_def(s).filter(|d| d.outline_style == old) {
                    d.outline_style = new.clone();
                }
                crate::styles_ui::rename_style(doc, &o, &n);
            }
        }
        for e in doc.els.iter_mut() {
            if let El::Code(Code::ParNumDef(d)) = e {
                if d.outline_style == old {
                    d.outline_style = new.clone();
                }
            }
        }
        sys::sort(&mut doc.styles);
        OSTYLE.with(|s| {
            if let Some(x) = s.borrow_mut().as_mut() {
                x.0 = new;
            }
        });
        modified(wp)
    }),
    ("OutlineStyleDelete", |wp, a| {
        in_doc(a, 1)?;
        let name = outline_name(&a.val(0))?;
        if sys::OUTLINES.iter().any(|o| o.0.eq_ignore_ascii_case(&name)) {
            return err("A predefined outline style cannot be deleted");
        }
        let doc = &wp.ed_ref().doc;
        let Some(name) = sys::user_outlines(&doc.styles).iter().find(|s| s.name.eq_ignore_ascii_case(&name)).map(|s| s.name.clone()) else { return err("Outline style not found") };
        wp.ed().doc.styles.retain(|s| s.name != name);
        modified(wp)
    }),
    // a copy under another name, or into (from) the personal or shared library, with its level styles
    ("OutlineStyleCopy", |wp, a| {
        let name = outline_name(&a.val(0))?;
        let src = |i: usize| match a.int_or(i, 0) {
            0 => Ok(sys::Src::Document),
            1 => Ok(sys::Src::Personal),
            2 => Ok(sys::Src::Shared),
            _ => err(INVALID),
        };
        let (from, to) = (src(1)?, src(2)?);
        let new = if a.has(3) && !a.s(3).trim().is_empty() { a.s(3).trim().to_string() } else { name.clone() };
        if from == to && new == name {
            return err(INVALID);
        }
        let name = if from == sys::Src::Document { outline_into_doc(wp, &name)? } else { name };
        let settings = wp.settings.clone();
        let doc = &mut wp.ed().doc;
        if let Err(e) = sys::copy_between(&settings, doc, from, to, &name, &new, false) {
            return err(&e);
        }
        for (o, n) in level_names(&name).into_iter().zip(level_names(&new)) {
            let _ = sys::copy_between(&settings, doc, from, to, &o, &n, false);
        }
        sys::sort(&mut doc.styles);
        modified(wp)
    }),
    // ---- Print Preview: its pull-down menus (6.2 interface)
    ("PrintPreviewMenu", |wp, _| preview_menu(wp, Input::Func(Func::MenuBar))),
    ("PrintPreviewFileMenu", |wp, _| preview_menu(wp, Input::Func(Func::AltLetter('f')))),
    ("PrintPreviewViewMenu", |wp, _| preview_menu(wp, Input::Func(Func::AltLetter('v')))),
    ("PrintPreviewPagesMenu", |wp, _| preview_menu(wp, Input::Func(Func::AltLetter('p')))),
    // ---- hypertext and QuickMark
    ("HypertextReturnFrom", |wp, _| {
        crate::hyper62::back(wp);
        ok()
    }),
    ("QuickmarkBlock", |wp, _| {
        let q = crate::links::QUICKMARK;
        if !crate::bookmarks::list(&wp.ed_ref().doc.els).iter().any(|m| m.name.eq_ignore_ascii_case(q) && m.end.is_some()) {
            return Err(Stop::NotFound);
        }
        crate::mac6c::mark_prev(wp);
        if crate::bookmarks::find(wp, q, true) { ok() } else { Err(Stop::NotFound) }
    }),
    // ---- styles: the libraries of Setup (they count for every document here), links, system styles
    ("StylePersonalLibrary", |wp, a| {
        let p = path_arg(a, 0);
        setting(wp, |s| s.style_library = p)
    }),
    ("StyleSharedLibrary", |wp, a| {
        let p = path_arg(a, 0);
        setting(wp, |s| s.style_library_shared = p)
    }),
    ("StyleDefaultSharedLibrary", |wp, a| {
        let p = path_arg(a, 0);
        setting(wp, |s| s.style_library_shared = p)
    }),
    // (Enter Key Action: off, and the style named on; between StyleEditBegin and StyleEditEnd)
    ("StyleLinkTo", |wp, a| {
        let name = style_name(&a.val(0))?;
        let doc = &wp.ed_ref().doc;
        let name = match doc.styles.iter().find(|s| s.name.eq_ignore_ascii_case(&name)) {
            Some(s) => s.name.clone(),
            None if name.is_empty() => name,
            None => {
                let Some(st) = sys::system_style(&name) else { return err("Style not found") };
                wp.ed().doc.styles.push(st);
                name
            }
        };
        crate::mac6c_mark::style_edit(wp, |s| {
            s.enter = if name.is_empty() { EnterAction::HRt } else { EnterAction::Off };
            s.link = name;
        })
    }),
    ("StyleSystemOn", |wp, a| {
        let name = match a.val(0) {
            Val::Num(_) => style_name(&a.val(0))?,
            _ => return err(INVALID),
        };
        let Some(st) = sys::system_style(&name) else { return err("Style not available") };
        let e = wp.ed();
        if !e.doc.styles.iter().any(|s| s.name == name) {
            sys::put(&mut e.doc.styles, st, &[]);
            e.modified = true;
        }
        crate::styles_ui::style_on(wp, &name);
        ok()
    }),
    // ---- sort: letters that differ only in case
    ("SortCaseOrder", |_, a| {
        let case = match a.int(0) {
            0 => 0,
            1 => 1,
            _ => return err(INVALID),
        };
        crate::mac6c_mark::SORT.with(|s| s.borrow_mut().0.case = case);
        ok()
    }),
    // ---- delimited text (Setup, Environment): No! leaves the option empty
    ("MergeFieldDelimiter", |wp, a| delim(wp, a, |s, v| s.env.delim.field = v)),
    ("MergeRecordDelimiter", |wp, a| delim(wp, a, |s, v| s.env.delim.record = v)),
    ("MergeFieldEncapsulateCharacter", |wp, a| delim(wp, a, |s, v| s.env.delim.quote = v)),
    ("MergeStripCharacters", |wp, a| delim(wp, a, |s, v| s.env.delim.strip = v)),
    // ---- Font Setup
    ("AttributeSizeRatios", |wp, a| {
        // the ratios are kept as Fine, Small, Large, Very Large, Extra Large, Super/Subscript
        let k = match a.int(0) {
            0 => 4,
            1 => 3,
            2 => 2,
            3 => 1,
            4 => 0,
            5 => 5,
            _ => return err(INVALID),
        };
        let r = a.int(1);
        if !(10..=500).contains(&r) {
            return err(INVALID);
        }
        setting(wp, |s| s.font.ratios[k] = r as u32)
    }),
    // (the printer's initial font: here the initial font of all new documents, Font Setup)
    ("PrinterFont", |wp, a| {
        let name = a.s(2).trim().to_string();
        if name.is_empty() {
            return err(INVALID);
        }
        let size = if a.has(3) { a.n(3) } else { wp.settings.font.initial.as_ref().map_or(12.0, |f| f.size_cpt as f64 / 100.0) };
        if !(1.0..=999.0).contains(&size) {
            return err(INVALID);
        }
        let f = FontSpec { name, size_cpt: (size * 100.0).round() as u32 };
        setting(wp, |s| s.font.initial = Some(f))
    }),
    // Select Graphics Fonts: which of the fonts the font lists show
    ("GraphicsFontsSelectBegin", |wp, _| {
        let now = wp.settings.font.hidden.clone();
        HIDDEN.with(|h| *h.borrow_mut() = Some(now));
        ok()
    }),
    ("GraphicsFontsSelectMarkFont", |_, a| {
        let font = a.s(0).trim().to_string();
        let hide = match a.int_or(1, 0) {
            0 => false,
            1 => true,
            _ => return err(INVALID),
        };
        if font.is_empty() {
            return err(INVALID);
        }
        HIDDEN.with(|h| match h.borrow_mut().as_mut() {
            Some(v) => {
                v.retain(|x| !x.eq_ignore_ascii_case(&font));
                if hide {
                    v.push(font);
                }
                ok()
            }
            None => err("GraphicsFontsSelectBegin comes first"),
        })
    }),
    ("GraphicsFontsSelectEnd", |wp, a| {
        let Some(v) = HIDDEN.with(|h| h.borrow_mut().take()) else { return err("GraphicsFontsSelectBegin comes first") };
        if a.on(0, true) && v != wp.settings.font.hidden {
            return setting(wp, |s| s.font.hidden = v);
        }
        ok()
    }),
    // ---- nothing to do here by nature: the fonts are those of the system (no font types to
    // switch on, no automatic font changes to generate, no printer or screen font mapping
    // tables), and the QuickList is read from its file each time it is shown; accepted so that
    // a macro that uses them goes on
    ("GraphicsFontsActivate", |_, _| ok()),
    ("GraphicsFontsUpdate", |_, _| ok()),
    ("FontMatchBegin", |_, _| ok()),
    ("FontMatchTable", |_, _| ok()),
    ("FontMatchEnd", |_, _| ok()),
    ("QuickListUpdate", |_, _| ok()),
];

/// A pull-down menu of Print Preview (it has them in the 6.2 interface).
fn preview_menu(wp: &mut Wp, i: Input) -> R {
    if !crate::dlg::on() {
        return err("Print Preview has its menus in the 6.2 interface");
    }
    crate::mac6c_files::preview(wp, i)
}

/// A delimiter of delimited text: (State; characters).
fn delim(wp: &mut Wp, a: &Args, f: fn(&mut Settings, String)) -> R {
    let v = if a.on(0, true) { a.s(1) } else { String::new() };
    setting(wp, |s| f(s, v))
}

#[cfg(test)]
mod tests {
    use crate::doc::{Code, El, LineStyle};
    use crate::keys::{Func, Input};
    use crate::linefill::Pen;
    use crate::mac6_tests::{press, run, start, text, wp};
    use crate::mac6_vm::{is_running, last_error};
    use crate::tables::tblx;
    use crate::ui::Wp;

    fn played(src: &str) -> Wp {
        let mut w = wp();
        start(&mut w, src);
        assert!(!is_running(&w), "the macro still runs: {:?} {:?}", w.message, last_error(&w));
        w
    }

    #[test]
    fn mac6c_more_insert_filename_and_boxes() {
        assert_eq!(run("Type(\"a\") InsertFilename InsertFilenameWithPath Type(\"b\")"), "a[Filename][Filename;Path]b");
        // the boxes: the macro goes on when they are closed
        for (cmd, want) in [("InsertFilenameDlg", "[Filename]"), ("SearchDlg", ""), ("Help", ""), ("SpellerEditSupDictionary", "")] {
            let mut w = wp();
            start(&mut w, &format!("{cmd} Type(\"x\")"));
            assert!(is_running(&w) && w.has_screens(), "{cmd}");
            if cmd == "InsertFilenameDlg" {
                press(&mut w, Input::Char('1'));
            } else {
                for f in [Func::Cancel, Func::Exit, Func::Cancel, Func::Exit] {
                    if w.has_screens() {
                        press(&mut w, Input::Func(f));
                    }
                }
            }
            assert!(!w.has_screens(), "{cmd}");
            assert_eq!(text(&w), format!("{want}x"), "{cmd}");
        }
    }

    #[test]
    fn mac6c_more_table_lines() {
        // the default line of the table and its colour
        let w = played("TableCreate(2;2) TableDefaultLine(DashedLine!) TableDefaultLineColor(\"\";255;0;0)");
        let x = crate::tbllook::current(&w);
        assert_eq!(x.line, Some(Pen { style: crate::linefill::DASHED, color: Some((255, 0, 0)) }));
        let w = played("TableCreate(2;2) TableDefaultLine(DashedLine!) TableDefaultLineColor(\"\";255;0;0) TableUseDefaultLinesColor");
        assert_eq!(crate::tbllook::current(&w).line, Some(Pen::of(crate::linefill::DASHED)));
        let w = played("TableCreate(2;2) TableDefaultLine(DashedLine!) TableDefaultLine(TableDefaultLine!)");
        assert_eq!(crate::tbllook::current(&w).line, None);
        assert!(last_error(&played("TableDefaultLine(SingleLine!)")).is_some());
        // the lines around the cell of the cursor: each keeps its style, takes the colour
        let w = played("TableCreate(2;2) TableCellLine(Right!;ThickLine!) TableCellLineColor(\"\";0;0;255)");
        let e = w.ed_ref();
        let t = crate::tables::table_at(&e.doc.els, e.cursor).unwrap();
        let info = tblx::Info::of(&e.doc.els, &t);
        let shown = tblx::resolved(&e.doc.els, &t, &info);
        let blue = Some((0, 0, 255));
        assert_eq!(shown[0][0].pens[1], Some(Pen { style: LineStyle::Thick as u8, color: blue }));
        assert_eq!(shown[0][0].pens[0], Some(Pen { style: LineStyle::Double as u8, color: blue }));
        assert_eq!(shown[0][1].pens[0], Some(Pen { style: LineStyle::Thick as u8, color: blue }));
        assert_eq!(shown[1][1].pens[0].and_then(|p| p.color), None);
        let w = played("TableCreate(2;2) TableCellLineColor(\"\";0;0;255) TableCellUseLineColor");
        let e = w.ed_ref();
        let t = crate::tables::table_at(&e.doc.els, e.cursor).unwrap();
        let shown = tblx::resolved(&e.doc.els, &t, &tblx::Info::of(&e.doc.els, &t));
        assert!(shown[0][0].pens.iter().all(|p| p.is_none_or(|p| p.color.is_none())), "{:?}", shown[0][0]);
    }

    #[test]
    fn mac6c_more_outline() {
        // a family hidden and shown again
        let src = "OutlineBeginNew(\"Paragraph\") Type(\"one\") HardReturn OutlineParagraphNumber(2) Type(\"two\") PosDocTop PosLineEnd";
        let w = played(&format!("{src} OutlineFamilyHide(HideBodyText!)"));
        assert!(crate::outline::has_hidden_family(&w.ed_ref().doc.els));
        let w = played(&format!("{src} OutlineFamilyHide(HideBodyText!) OutlineFamilyShow(ShowBodyText!)"));
        assert!(!crate::outline::has_hidden_family(&w.ed_ref().doc.els));
        // an outline style of the document: created, its numbers, its description, renamed
        let w = played("OutlineStyleCreate(\"Mine\") OutlineStyleNumberFormat(1;\"(A)\") OutlineStyleNumberFormat(2;\"a)\") OutlineStyleNumberFormat(3;\".1\") OutlineStyleDescription(\"my own\") OutlineStyleRename(\"Ours\") OutlineStyleEditEnd(Save!) OutlineStyleSelect(\"Ours\")");
        let doc = &w.ed_ref().doc;
        let s = doc.styles.iter().find(|s| s.name == "Ours").unwrap_or_else(|| panic!("{:?} {:?}", doc.styles.iter().map(|s| &s.name).collect::<Vec<_>>(), last_error(&w)));
        assert_eq!(s.description, "my own");
        let d = crate::styles_sys::user_outline(&doc.styles, "Ours").unwrap();
        assert_eq!((d.levels[0].text.as_str(), d.levels[1].text.as_str(), d.levels[2].text.as_str()), ("(%1)", "%2)", "%2.%3"));
        assert!(doc.els.iter().any(|e| matches!(e, El::Code(Code::ParNumDef(x)) if x.outline_style == "Ours")));
        // Cancel: as it was; a predefined style taken into the document for editing
        let w = played("OutlineStyleEditBegin(LegalOutlnStyle!) OutlineStyleDescription(\"x\") OutlineStyleEditEnd(Cancel!)");
        assert!(w.ed_ref().doc.styles.is_empty());
        let w = played("OutlineStyleEditBegin(\"Legal\") OutlineStyleDescription(\"x\") OutlineStyleEditEnd(Save!)");
        assert_eq!(w.ed_ref().doc.styles[0].description, "x");
        // copied under another name, then the first deleted
        let w = played("OutlineStyleCreate(\"A\") OutlineStyleEditEnd(Save!) OutlineStyleCopy(\"A\";CurrentDoc!;CurrentDoc!;\"B\") OutlineStyleDelete(\"A\")");
        let names: Vec<&str> = w.ed_ref().doc.styles.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["B"]);
        assert!(last_error(&played("OutlineStyleDelete(\"Legal\")")).is_some());
        // Begin New Outline shows the outline style list
        let mut w = wp();
        start(&mut w, "OutlineBeginNewDlg Type(\"x\")");
        assert!(w.has_screens());
        press(&mut w, Input::Func(Func::Exit));
        assert_eq!(text(&w), "x");
    }

    #[test]
    fn mac6c_more_marks_and_styles() {
        // a QuickMark around a block (as 6.x files have it): found and blocked
        let w = played("Type(\"ab\") BlockOn PosCharPrevious BookmarkCreate(\"QuickMark\") BlockOff PosDocBottom QuickmarkBlock");
        assert!(w.ed_ref().block_anchor.is_some());
        assert_eq!(crate::mac6c::plain(&w.ed_ref().block_els().unwrap()), "b");
        assert_eq!(run("ONNOTFOUND(N) Type(\"a\") QuickmarkBlock Type(\"x\")\nLABEL(N) Type(\"N\")"), "aN");
        // a heading style of the system, turned on
        assert_eq!(run("StyleSystemOn(Heading1Style!) Type(\"t\")"), "[Style On:Heading 1]t[Style Off:Heading 1]");
        // Enter Key Action: off and linked to another style
        let w = played("StyleCreate(\"S\";ParagraphStyle!) StyleEditBegin(\"S\") StyleLinkTo(Heading2Style!) StyleEditEnd(Save!)");
        let s = w.ed_ref().doc.styles.iter().find(|s| s.name == "S").unwrap();
        assert_eq!((s.enter, s.link.as_str()), (crate::doc::EnterAction::Off, "Heading 2"));
        assert!(w.ed_ref().doc.styles.iter().any(|s| s.name == "Heading 2"));
        // Return from Jump without a jump: nothing happens
        assert_eq!(run("Type(\"a\") HypertextReturnFrom Type(\"b\")"), "ab");
    }

    #[test]
    fn mac6c_more_settings() {
        let w = played("StylePersonalLibrary(\"mine.sty\") StyleDefaultSharedLibrary(\"ours.sty\") AttributeSizeRatios(Fine!;55) AttributeSizeRatios(SuperSubscript!;70)");
        let s = &w.settings;
        assert_eq!((s.style_library.as_deref(), s.style_library_shared.as_deref()), (Some(std::path::Path::new("mine.sty")), Some(std::path::Path::new("ours.sty"))));
        assert_eq!((s.font.ratios[0], s.font.ratios[5]), (55, 70));
        let w = played("MergeFieldDelimiter(Yes!;\";\") MergeRecordDelimiter(Yes!;\"[CR][LF]\") MergeFieldEncapsulateCharacter(No!;\"\") MergeStripCharacters(Yes!;\"#\")");
        let d = &w.settings.env.delim;
        assert_eq!((d.field.as_str(), d.record.as_str(), d.quote.as_str(), d.strip.as_str()), (";", "[CR][LF]", "", "#"));
        let w = played("PrinterFont(\"\";\"\";\"Arial\";11)");
        assert_eq!(w.settings.font.initial.as_ref().map(|f| (f.name.as_str(), f.size_cpt)), Some(("Arial", 1100)));
        let w = played("GraphicsFontsSelectBegin GraphicsFontsSelectMarkFont(\"Wingdings\";DRSUnmark!) GraphicsFontsSelectMarkFont(\"Symbol\";DRSUnmark!) GraphicsFontsSelectMarkFont(\"Symbol\";DRSMark!) GraphicsFontsSelectEnd(Save!)");
        assert_eq!(w.settings.font.hidden, ["Wingdings"]);
        let w = played("GraphicsFontsSelectBegin GraphicsFontsSelectMarkFont(\"Wingdings\";DRSUnmark!) GraphicsFontsSelectEnd(Cancel!) GraphicsFontsActivate(TrueType!;Yes!) FontMatchBegin FontMatchEnd(Save!) QuickListUpdate");
        assert!(w.settings.font.hidden.is_empty());
        // the case order of the next sort
        assert_eq!(run("Type(\"b\nB\na\nA\") SortCaseOrder(UppercaseFirst!) SortType(LineSort!) Sort(\"\";\"\")"), "A\na\nB\nb");
    }
}
