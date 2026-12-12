//! Product commands of the 6.x macro language (see `mac6c.rs`): the
//! graphics functions added after the first round: box dialogs and box
//! styles, border, fill and line styles, drop cap options, colours,
//! counters, bar codes, the Button Bar and framed windows.
//!
//! A box, a border and a line style being made live in `mac6c_gfx.rs`
//! (`BoxCreate` … `BoxEnd`); the commands here change that box or border
//! through its helpers.  A border style is made with the border of
//! `TextBorderCreate` (so the `Border…` commands of that group work on
//! it) and goes into the document's list at `BorderStyleEnd`; a fill
//! style waits here until `FillStyleEnd`.

use crate::counters::{CountOp, CounterDef, SYSTEM};
use crate::doc::{Code, El};
use crate::fmt::Fmt;
use crate::gbox::{CapOpts, CapW};
use crate::gfx::GBox;
use crate::linefill::{Deco, Done, Fill, FillKind};
use crate::mac6::Val;
use crate::mac6_vm::{Args, H, R, Stop, err, ok};
use crate::mac6c::headless;
use crate::mac6c_gfx::{border_deco, fill_of, pen_color, rgb_arg, shade_arg, shaded, with_border, with_gbox};
use crate::ui::{Screen, Wp};
use std::cell::RefCell;
use std::rc::Rc;

const BAD: &str = "Invalid parameter";

thread_local! {
    /// The border style between `BorderStyleCreate/Edit` and `BorderStyleEnd`:
    /// the style edited (None: a new one) and its name.
    static BSTY: RefCell<Option<(Option<String>, String)>> = const { RefCell::new(None) };
    /// The fill style between `FillStyleCreate/Edit` and `FillStyleEnd`.
    static FSTY: RefCell<Option<(Option<String>, String, Fill)>> = const { RefCell::new(None) };
}

/// (the border style being edited is a built-in one, for the box being made)
const BOX_OWN: &str = "\u{1}box";

fn show(wp: &mut Wp, s: Box<dyn Screen>) -> R {
    wp.push(s);
    ok()
}

/// Graphics styles are kept in the document only (no style libraries here).
fn doc_lib(a: &Args, i: usize) -> R {
    if a.int_or(i, 0) == 0 { ok() } else { err("Style libraries are not available") }
}

/// A name parameter: a text, not an enumeration.
fn name_arg(a: &Args, i: usize) -> Result<String, Stop> {
    match a.val(i) {
        Val::Str(s) if !s.trim().is_empty() => Ok(s.trim().to_string()),
        _ => err(BAD),
    }
}

/// Change the document (one step of Undo), then layout and view.
fn doc_edit(wp: &mut Wp, f: impl FnOnce(&mut crate::doc::Document)) -> R {
    let e = wp.ed();
    e.snapshot();
    f(&mut e.doc);
    e.dirty();
    wp.after_edit();
    ok()
}

/// Store `v` under `name` with `set` (what used the style follows); a
/// style edited under a new name is renamed in its place.
fn store_named<T: Copy>(wp: &mut Wp, list: fn(&mut crate::doc::Document) -> &mut Vec<(String, T)>, set: fn(&mut crate::doc::Document, &str, T), target: Option<String>, name: String, v: T) -> R {
    let taken = list(&mut wp.ed().doc).iter().any(|x| x.0.eq_ignore_ascii_case(&name) && !target.as_ref().is_some_and(|t| t.eq_ignore_ascii_case(&x.0)));
    if taken && target.is_some() {
        return err("There is a style of this name already");
    }
    doc_edit(wp, |d| match target {
        Some(t) => {
            set(d, &t, v);
            if let Some(x) = list(d).iter_mut().find(|x| x.0.eq_ignore_ascii_case(&t)) {
                x.0 = name;
            }
        }
        None => set(d, &name, v),
    })
}

// ------------------------------------------------------------------ boxes

/// The box being made (a copy).
fn cur_box() -> Result<GBox, Stop> {
    let mut out = None;
    with_gbox(|b| {
        out = Some(b.clone());
        ok()
    })?;
    Ok(out.unwrap())
}

/// A screen of the box editor on the box being made; what it gives goes back into it.
fn box_dlg(wp: &mut Wp, mk: impl FnOnce(&Wp, &GBox, Done<GBox>) -> Box<dyn Screen>) -> R {
    let b = cur_box()?;
    let done: Done<GBox> = Rc::new(|_, nb| {
        let _ = with_gbox(|b| {
            *b = nb;
            ok()
        });
    });
    let s = mk(wp, &b, done);
    show(wp, s)
}

/// Change the caption options of the box being made (from what it shows now).
fn box_cap(wp: &mut Wp, f: impl FnOnce(&mut CapOpts)) -> R {
    let b = cur_box()?;
    let e = wp.ed_ref();
    let base = crate::gbox::look(&e.doc, &b, &crate::gfx::opts_before(&e.doc.els, e.cursor, b.kind)).cap;
    with_gbox(|b| {
        let mut c = b.x.cap.unwrap_or(base);
        f(&mut c);
        b.x.cap = Some(c);
        ok()
    })
}

/// −1.0 … 1.0 of 6.x as the −100 … 100 of the picture's values.
fn level(a: &Args, i: usize) -> Result<i8, Stop> {
    let v = a.n(i);
    if !(-1.0..=1.0).contains(&v) {
        return err(BAD);
    }
    Ok((v * 100.0).round() as i8)
}

/// A box style by the parameter: a built-in one by its number, or a name.
fn box_style_name(a: &Args, i: usize) -> Result<String, Stop> {
    match a.val(i) {
        Val::Str(s) if !s.trim().is_empty() => Ok(s.trim().to_string()),
        Val::Num(n) => crate::gbox::builtin_names().get(n as usize).filter(|_| n >= 0.0).map(|s| s.to_string()).ok_or(Stop::Error(BAD.into())),
        _ => err(BAD),
    }
}

// ---------------------------------------------------------------- borders

fn deco_list(d: &mut crate::doc::Document) -> &mut Vec<(String, Deco)> {
    &mut d.deco_defs
}

fn fill_list(d: &mut crate::doc::Document) -> &mut Vec<(String, Fill)> {
    &mut d.fill_defs
}

/// Call a command of another group (the border being made lives there).
fn call(wp: &mut Wp, name: &str, v: Vec<Val>) -> R {
    let h = crate::mac6c::lookup(name).ok_or(Stop::Error(BAD.into()))?;
    h(wp, &Args { v, unit: 1200.0 })
}

/// The border being made (a copy).
fn cur_border() -> Result<Deco, Stop> {
    let mut out = None;
    with_border(|st| {
        out = Some(st.d);
        ok()
    })?;
    Ok(out.unwrap())
}

fn border_start(wp: &mut Wp, target: Option<String>, name: String, d: Option<Deco>) -> R {
    call(wp, "textbordercreate", vec![Val::Num(1.0)])?;
    if let Some(d) = d {
        with_border(|st| {
            st.d = d;
            ok()
        })?;
    }
    BSTY.with(|s| *s.borrow_mut() = Some((target, name)));
    ok()
}

/// The Customize screen on the border being made.
fn border_dlg(wp: &mut Wp) -> R {
    let d = cur_border()?;
    let s = crate::linefill::deco_screen(wp, "Customize Border", d, Rc::new(|_, nd| {
        let _ = with_border(|st| {
            st.d = nd;
            ok()
        });
    }));
    show(wp, s)
}

/// A border style by the parameter: a built-in one by its number, or a name
/// (the document's own, or one built in).
fn border_style(wp: &Wp, a: &Args, i: usize) -> Result<Deco, Stop> {
    match a.val(i) {
        Val::Num(n) => border_deco(n as i64).map(|x| x.0).ok_or(Stop::Error(BAD.into())),
        Val::Str(s) => crate::linefill::border_styles(&wp.ed_ref().doc).into_iter().find(|x| x.0.eq_ignore_ascii_case(s.trim())).map(|x| x.1).ok_or(Stop::Error("Border style not found".into())),
        _ => err(BAD),
    }
}

// ------------------------------------------------------------------ fills

fn with_fill(f: impl FnOnce(&mut Fill) -> R) -> R {
    FSTY.with(|s| match s.borrow_mut().as_mut() {
        Some(st) => f(&mut st.2),
        None => err("No fill style is being created or edited"),
    })
}

fn fill_style(wp: &Wp, a: &Args, i: usize) -> Result<Fill, Stop> {
    match a.val(i) {
        Val::Num(n) => fill_of(n as i64).map(Fill::gray).ok_or(Stop::Error(BAD.into())),
        Val::Str(s) => wp.ed_ref().doc.fill_defs.iter().find(|x| x.0.eq_ignore_ascii_case(s.trim())).map(|x| x.1).ok_or(Stop::Error("Fill style not found".into())),
        _ => err(BAD),
    }
}

// --------------------------------------------------------------- counters

/// A counter by the parameter: a system counter by its number, or a name.
fn counter_name(a: &Args, i: usize) -> Result<String, Stop> {
    match a.val(i) {
        Val::Str(s) if !crate::counters::clean_name(&s).is_empty() => Ok(crate::counters::clean_name(&s)),
        Val::Num(n) if (1.0..=5.0).contains(&n) => Ok(SYSTEM[n as usize - 1].to_string()),
        _ => err(BAD),
    }
}

/// The name as the document has it (a counter of its own, or a system counter).
fn counter_known(wp: &Wp, name: &str) -> Result<String, Stop> {
    if let Some(k) = crate::counters::system_idx(name) {
        return Ok(SYSTEM[k].to_string());
    }
    wp.ed_ref().doc.opts.counters.iter().find(|d| d.name.eq_ignore_ascii_case(name)).map(|d| d.name.clone()).ok_or(Stop::Error("Counter not found".into()))
}

fn method(a: &Args, i: usize) -> Result<u8, Stop> {
    match a.int(i) {
        n @ 0..=4 => Ok(n as u8),
        _ => err(BAD),
    }
}

fn counter_level(a: &Args, i: usize) -> Result<u8, Stop> {
    match a.int_or(i, 1) {
        n @ 1..=5 => Ok(n as u8),
        _ => err("A counter has 1 to 5 levels"),
    }
}

/// A counter code at the cursor, as the Counters screen puts it in.
fn counter_code(wp: &mut Wp, a: &Args, op: impl FnOnce(&Args) -> Result<CountOp, Stop>) -> R {
    let name = counter_known(wp, &counter_name(a, 0)?)?;
    let level = counter_level(a, 1)?;
    let op = op(a)?;
    wp.ed().insert_els(&[El::Code(Code::Fmt(Fmt::Counter { name, level, op }))]);
    wp.after_edit();
    ok()
}

/// Change the definition of a counter of the document's own.
fn edit_counter(wp: &mut Wp, name: &str, f: impl FnOnce(&mut CounterDef) -> R) -> R {
    if crate::counters::system_idx(name).is_some() {
        return err("The system counters cannot be changed here");
    }
    let Some(k) = wp.ed_ref().doc.opts.counters.iter().position(|d| d.name.eq_ignore_ascii_case(name)) else { return err("Counter not found") };
    let mut d = wp.ed_ref().doc.opts.counters[k].clone();
    f(&mut d)?;
    doc_edit(wp, |doc| doc.opts.counters[k] = d)
}

// ---------------------------------------------------------------- colours

/// A colour of a macro (0-255) as the percent a palette keeps.
fn pct255(a: &Args, i: usize) -> u8 {
    (a.n(i).clamp(0.0, 255.0) * 100.0 / 255.0).round() as u8
}

/// A palette of one's own (Standard cannot be changed).
fn own_palette(name: &str) -> Result<crate::palette::Pal, Stop> {
    if name.trim().is_empty() || name.trim().eq_ignore_ascii_case(crate::palette::STANDARD) {
        return err("The Standard palette cannot be changed");
    }
    crate::palette::load(name.trim()).ok_or(Stop::Error("Palette not found".into()))
}

/// (a file of the settings folder: not in a headless run, see `mac6c::settings_files`)
fn save_palette(p: &crate::palette::Pal) -> R {
    if !crate::mac6c::settings_files() {
        return ok();
    }
    crate::palette::save(p).map_err(|e| Stop::Error(format!("Palette not saved -- {e}")))?;
    ok()
}

fn palette_name(name: &str) -> Option<String> {
    crate::palette::names().into_iter().find(|n| n.eq_ignore_ascii_case(name.trim()))
}

fn set_palette(wp: &mut Wp, name: &str) {
    let n = if name.eq_ignore_ascii_case(crate::palette::STANDARD) { String::new() } else { name.to_string() };
    crate::setup::change(wp, |s| s.font.palette = n);
}

/// A colour scheme by the name shown: (name, `colors=` value).
fn scheme(name: &str) -> Result<(String, String), Stop> {
    crate::schemes::entries().into_iter().find(|e| e.0.eq_ignore_ascii_case(name.trim())).ok_or(Stop::Error("Color scheme not found".into()))
}

fn scheme_colors(wp: &Wp, key: &str) -> crate::colors::Custom {
    match key {
        "custom" => wp.settings.custom.clone(),
        k => crate::schemes::content(k).unwrap_or_default(),
    }
}

// ---------------------------------------------------------------- windows

/// A framed window of the document at a place and size of the screen.
fn window_place(wp: &mut Wp, x: Option<i32>, y: Option<i32>, w: Option<i32>, h: Option<i32>) -> R {
    if crate::frames::mode(wp, wp.cur) != crate::frames::Mode::Frame {
        crate::frames::frame(wp);
    }
    let Some((cx, cy, cw, ch)) = crate::frames::rect(wp, wp.cur) else { return err("The window cannot be placed") };
    let top = crate::frames::area(wp).0 as i32;
    let cur = wp.cur;
    crate::frames::place(wp, cur, x.unwrap_or(cx as i32), y.map_or(cy as i32 - top, |y| y - top), w.unwrap_or(cw as i32), h.unwrap_or(ch as i32));
    ok()
}

pub const CMDS: &[(&str, H)] = &[
    // ---- the box being made (BoxCreate / BoxEdit … BoxEnd)
    ("BoxImageBrightness", |_, a| {
        let v = level(a, 0)?;
        with_gbox(|b| {
            b.img.bright = v;
            ok()
        })
    }),
    ("BoxImageContrast", |_, a| {
        let v = level(a, 0)?;
        with_gbox(|b| {
            b.img.contrast = v;
            ok()
        })
    }),
    // (0 normal, 1 transparent, 2 white: the picture's fill)
    ("BoxImageFill", |_, a| {
        let Some(f) = (0..=2).contains(&a.int(0)).then_some(a.int(0) as u8) else { return err(BAD) };
        with_gbox(|b| {
            b.img.fill = f;
            ok()
        })
    }),
    ("BoxTextFlowContour", |_, _| with_gbox(|b| {
        b.x.contour = true;
        ok()
    })),
    ("BoxContentPosition", |_, a| {
        let h = match a.int(0) {
            0 => 1,
            2 => 2,
            3 => 3,
            _ => return err(BAD),
        };
        let v = match a.int(1) {
            1 => 1,
            2 => 2,
            4 => 3,
            _ => return err(BAD),
        };
        with_gbox(|b| {
            (b.x.ch, b.x.cv) = (h, v);
            ok()
        })
    }),
    // (the counter of a kind of box: 1 Figure … 5 Equation)
    ("BoxCounter", |_, a| {
        let n = a.int(0);
        if !(1..=5).contains(&n) {
            return err("A box counts with the counter of a kind of box");
        }
        with_gbox(|b| {
            b.x.counter = n as u8;
            ok()
        })
    }),
    // (the box counts with the counter of its own kind again)
    ("BoxResetCounter", |_, _| with_gbox(|b| {
        b.x.counter = 0;
        ok()
    })),
    ("BoxCaptionRotation", |wp, a| {
        let Some(r) = (0..=3).contains(&a.int(0)).then_some(a.int(0) as u16 * 90) else { return err(BAD) };
        box_cap(wp, |c| c.rot = r)
    }),
    ("BoxCaptionWidth", |wp, a| {
        let w = match a.val(0) {
            Val::Num(n) if n == 2.0 => CapW::Auto,
            _ => CapW::Set(a.wpu(0).max(240)),
        };
        box_cap(wp, |c| c.width = w)
    }),
    // ---- screens of the box editor, on the box being made
    ("BoxSizeDlg", |wp, _| box_dlg(wp, crate::gboxui::size_screen)),
    ("BoxBorderDlg", |wp, _| box_dlg(wp, |wp, b, d| crate::gboxui::border_screen(wp, b, None, d))),
    ("BoxCaptionOptionsDlg", |wp, _| box_dlg(wp, |wp, b, d| crate::gboxui::caption_screen(wp, b, None, d))),
    ("BoxContentOptionsDlg", |wp, _| box_dlg(wp, crate::gboxui::content_screen)),
    ("BoxImageSettingsDlg", |wp, _| box_dlg(wp, crate::gboxui::image_screen)),
    // (one screen here for every kind of attachment: Attach To and Position)
    ("BoxCharPositionDlg", |wp, _| box_dlg(wp, crate::gboxui::position_screen)),
    ("BoxPagePositionDlg", |wp, _| box_dlg(wp, crate::gboxui::position_screen)),
    ("BoxParagraphPositionDlg", |wp, _| box_dlg(wp, crate::gboxui::position_screen)),
    ("BoxExactPositionDlg", |wp, _| box_dlg(wp, crate::gboxui::position_screen)),
    // ---- box styles of the document
    ("BoxStyleCopy", |wp, a| {
        doc_lib(a, 1)?;
        doc_lib(a, 2)?;
        let from = box_style_name(a, 0)?;
        let to = name_arg(a, 3)?;
        let Some(s) = crate::gbox::find_style(&wp.ed_ref().doc.box_styles, &from) else { return err("Box style not found") };
        if !crate::gboxui::store_style(wp, None, crate::gbox::BoxStyle { name: to, ..s }) {
            return err("A box style needs a name of its own");
        }
        ok()
    }),
    ("BoxStyleDelete", |wp, a| {
        doc_lib(a, 1)?;
        let name = box_style_name(a, 0)?;
        if !wp.ed_ref().doc.box_styles.iter().any(|s| s.name.eq_ignore_ascii_case(&name)) {
            return err(if crate::gbox::builtin(&name).is_some() { "The box styles built in cannot be deleted" } else { "Box style not found" });
        }
        crate::gboxui::remove_style(wp, &name);
        ok()
    }),
    // (as Box Styles, Edit: the one style of the document, or the list of them)
    ("BoxStyleEditDlg", |wp, _| {
        let n: Vec<String> = wp.ed_ref().doc.box_styles.iter().map(|s| s.name.clone()).collect();
        let s = match n.len() {
            0 => crate::gboxui::style_edit_screen(wp, None, "Figure"),
            1 => crate::gboxui::style_edit_screen(wp, Some(&n[0]), ""),
            _ => crate::linefill::list_screen("Edit Box Style", n.clone(), 0, Rc::new(move |wp, k| {
                let s = crate::gboxui::style_edit_screen(wp, Some(&n[k]), "");
                wp.push(s);
            })),
        };
        show(wp, s)
    }),
    // ---- border styles of the document
    ("BorderStyleCreate", |wp, a| {
        doc_lib(a, 1)?;
        let name = name_arg(a, 0)?;
        border_start(wp, None, name, None)
    }),
    ("BorderStyleEdit", |wp, a| {
        doc_lib(a, 1)?;
        let Val::Str(name) = a.val(0) else {
            // a style built in, while a box is being made: the border of that box alone, from that style (as 6.2)
            let Some((d, _)) = crate::mac6c_gfx::border_deco(a.int(0)) else { return err(BAD) };
            if crate::mac6c_gfx::with_gbox(|_| ok()).is_err() {
                return err("The border styles built in cannot be changed");
            }
            return border_start(wp, Some(BOX_OWN.into()), BOX_OWN.into(), Some(d));
        };
        let Some((n, d)) = wp.ed_ref().doc.deco_defs.iter().find(|x| x.0.eq_ignore_ascii_case(name.trim())).cloned() else { return err("Border style not found") };
        border_start(wp, Some(n.clone()), n, Some(d))
    }),
    ("BorderStyleName", |_, a| {
        let name = name_arg(a, 0)?;
        BSTY.with(|s| match s.borrow_mut().as_mut() {
            Some(st) => {
                st.1 = name;
                ok()
            }
            None => err("No border style is being created or edited"),
        })
    }),
    ("BorderStyleEnd", |wp, a| {
        let Some((target, name)) = BSTY.with(|s| s.borrow_mut().take()) else { return err("No border style is being created or edited") };
        let d = cur_border();
        // (the border being made is done with)
        call(wp, "textborderend", vec![Val::Num(0.0)])?;
        let d = d?;
        if a.int_or(0, 1) == 0 {
            return ok();
        }
        if target.as_deref() == Some(BOX_OWN) {
            return crate::mac6c_gfx::with_gbox(|b| {
                b.x.deco = Some(d);
                ok()
            });
        }
        store_named(wp, deco_list, crate::linefill::set_deco_def, target, name, d)
    }),
    ("BorderStyleCopy", |wp, a| {
        doc_lib(a, 1)?;
        doc_lib(a, 2)?;
        let d = border_style(wp, a, 0)?;
        let to = name_arg(a, 3)?;
        doc_edit(wp, |doc| crate::linefill::set_deco_def(doc, &to, d))
    }),
    ("BorderStyleDelete", |wp, a| {
        doc_lib(a, 1)?;
        let Val::Str(name) = a.val(0) else { return err("The border styles built in cannot be deleted") };
        let Some(k) = wp.ed_ref().doc.deco_defs.iter().position(|x| x.0.eq_ignore_ascii_case(name.trim())) else { return err("Border style not found") };
        // (as the Border Styles list: in every text of the document, the
        // borders that use it keep their look)
        let name = wp.ed_ref().doc.deco_defs[k].0.clone();
        crate::border62::defs_event(wp, crate::linefill::DefEvent::DecoDeleted(name));
        ok()
    }),
    // (the border styles of the document: save the border being made under a name, delete one)
    ("BorderStyleDlg", |wp, _| {
        let d = cur_border().unwrap_or(Deco::plain(crate::linefill::SINGLE, 0));
        let s = crate::linefill_ui::border_named_screen("Border Styles of the Document", Rc::new(RefCell::new(d)));
        show(wp, s)
    }),
    ("BorderStyleEditDlg", |wp, _| {
        if BSTY.with(|s| s.borrow().is_none()) {
            return err("No border style is being created or edited");
        }
        border_dlg(wp)
    }),
    ("TextBorderCustomizeDlg", |wp, _| border_dlg(wp)),
    // ---- fill styles of the document
    // (a new fill style starts as a 10% shading)
    ("FillStyleCreate", |_, a| {
        doc_lib(a, 1)?;
        let name = name_arg(a, 0)?;
        FSTY.with(|s| *s.borrow_mut() = Some((None, name, Fill::gray(10))));
        ok()
    }),
    ("FillStyleEdit", |wp, a| {
        doc_lib(a, 1)?;
        let Val::Str(name) = a.val(0) else { return err("The fill styles built in cannot be changed") };
        let Some((n, f)) = wp.ed_ref().doc.fill_defs.iter().find(|x| x.0.eq_ignore_ascii_case(name.trim())).cloned() else { return err("Fill style not found") };
        FSTY.with(|s| *s.borrow_mut() = Some((Some(n.clone()), n, f)));
        ok()
    }),
    ("FillStyleName", |_, a| {
        let name = name_arg(a, 0)?;
        FSTY.with(|s| match s.borrow_mut().as_mut() {
            Some(st) => {
                st.1 = name;
                ok()
            }
            None => err("No fill style is being created or edited"),
        })
    }),
    ("FillStyleEnd", |wp, a| {
        let Some((target, name, f)) = FSTY.with(|s| s.borrow_mut().take()) else { return err("No fill style is being created or edited") };
        if a.int_or(0, 1) == 0 {
            return ok();
        }
        store_named(wp, fill_list, crate::linefill::set_fill_def, target, name, f)
    }),
    // (in front, behind: a colour by name or red, green, blue, and how much of it)
    ("FillColors", |_, a| {
        let fg = rgb_arg(a, 0)?.map(|c| shaded(c, shade_arg(a, 4)));
        let bg = rgb_arg(a, 5)?.map(|c| shaded(c, shade_arg(a, 9)));
        with_fill(|f| {
            if let Some(c) = fg {
                f.fg = pen_color(c);
                if f.kind == FillKind::None {
                    (f.kind, f.pct) = (FillKind::Shade, 100);
                }
            }
            if let Some(c) = bg {
                f.bg = (c != (255, 255, 255)).then_some(c);
            }
            ok()
        })
    }),
    // (the angle of a linear gradient; the centre and the steps are the program's own)
    ("FillSetGradient", |_, a| {
        let kind = match a.int(0) {
            0 => FillKind::Linear,
            1 => FillKind::Radial,
            2 => FillKind::Rect,
            _ => return err(BAD),
        };
        let angle = (a.n(1).round() as i32).rem_euclid(360) as i16;
        with_fill(|f| {
            (f.kind, f.pct, f.angle) = (kind, 100, angle);
            ok()
        })
    }),
    ("FillStyleCopy", |wp, a| {
        doc_lib(a, 1)?;
        doc_lib(a, 2)?;
        let f = fill_style(wp, a, 0)?;
        let to = name_arg(a, 3)?;
        doc_edit(wp, |doc| crate::linefill::set_fill_def(doc, &to, f))
    }),
    ("FillStyleDelete", |wp, a| {
        doc_lib(a, 1)?;
        let Val::Str(name) = a.val(0) else { return err("The fill styles built in cannot be deleted") };
        let Some(k) = wp.ed_ref().doc.fill_defs.iter().position(|x| x.0.eq_ignore_ascii_case(name.trim())) else { return err("Fill style not found") };
        doc_edit(wp, |doc| drop(doc.fill_defs.remove(k)))
    }),
    ("FillStyleDlg", |wp, _| {
        let f = FSTY.with(|s| s.borrow().as_ref().map(|st| st.2)).unwrap_or(Fill::gray(10));
        let s = crate::linefill_ui::named_screen("Fill Styles of the Document", Rc::new(RefCell::new(f)), |d| d.fill_defs.iter().map(|x| x.0.clone()).collect(), crate::linefill::set_fill_def, |d, k| drop(d.fill_defs.remove(k)));
        show(wp, s)
    }),
    ("FillStyleEditDlg", |wp, _| {
        let Some(f) = FSTY.with(|s| s.borrow().as_ref().map(|st| st.2)) else { return err("No fill style is being created or edited") };
        let s = crate::linefill::fill_screen(wp, "Edit Fill Style", f, Rc::new(|_, nf| {
            let _ = with_fill(|f| {
                *f = nf;
                ok()
            });
        }));
        show(wp, s)
    }),
    // ---- line styles of the document
    ("LineStyleCopy", |wp, a| {
        doc_lib(a, 1)?;
        doc_lib(a, 2)?;
        let Val::Str(from) = a.val(0) else { return err("The line styles built in cannot be copied") };
        let to = name_arg(a, 3)?;
        let defs = &wp.ed_ref().doc.line_defs;
        let Some(d) = defs.iter().find(|d| d.name.eq_ignore_ascii_case(from.trim())).cloned() else { return err("Line style not found") };
        if defs.iter().any(|d| d.name.eq_ignore_ascii_case(&to)) {
            return err("There is a line style of this name already");
        }
        crate::linefill::set_line_def(wp, None, crate::linefill::LineDef { name: to, ..d });
        ok()
    }),
    // ---- drop cap (its font is one of the options of the drop cap's definition)
    // (6.2: the box Drop Cap Font of 6.2, OK there sets the drop cap)
    ("DropCapFontDlg", |wp, _| show(wp, if crate::dlg::on() { crate::dropcap62::font_box_alone(wp) } else { crate::extras::drop_cap_form() })),
    // ---- counters
    ("CounterCreate", |wp, a| {
        let Val::Str(_) = a.val(0) else { return err("There is a system counter of this kind already") };
        let name = counter_name(a, 0)?;
        if crate::counters::system_idx(&name).is_some() || wp.ed_ref().doc.opts.counters.iter().any(|d| d.name.eq_ignore_ascii_case(&name)) {
            return err("There is a counter of this name already");
        }
        let mut methods = vec![];
        for i in 1..a.len() {
            match a.val(i) {
                Val::Arr(v) => {
                    for x in v.iter() {
                        methods.push(x.num() as i64);
                    }
                }
                v => methods.push(v.num() as i64),
            }
        }
        if methods.iter().any(|m| !(0..=4).contains(m)) || methods.len() > crate::counters::MAX_LEVELS {
            return err(BAD);
        }
        let mut methods: Vec<u8> = methods.into_iter().map(|m| m as u8).collect();
        if methods.is_empty() {
            methods.push(0);
        }
        doc_edit(wp, |doc| doc.opts.counters.push(CounterDef { name, methods }))
    }),
    ("CounterDelete", |wp, a| {
        let name = counter_name(a, 0)?;
        edit_counter(wp, &name, |_| ok())?;
        doc_edit(wp, |doc| doc.opts.counters.retain(|d| !d.name.eq_ignore_ascii_case(&name)))
    }),
    ("CounterDisplay", |wp, a| counter_code(wp, a, |_| Ok(CountOp::Disp))),
    ("CounterSetMethod", |wp, a| counter_code(wp, a, |a| method(a, 2).map(CountOp::Method))),
    // (the number of levels)
    ("CounterEditLevel", |wp, a| {
        let name = counter_name(a, 0)?;
        let n = counter_level(a, 1)? as usize;
        edit_counter(wp, &name, |d| {
            d.methods.resize(n, 0);
            ok()
        })
    }),
    ("CounterEditMethod", |wp, a| {
        let name = counter_name(a, 0)?;
        let m = method(a, 1)?;
        edit_counter(wp, &name, |d| {
            d.methods[0] = m;
            ok()
        })
    }),
    ("CounterEditLevelMethod", |wp, a| {
        let name = counter_name(a, 0)?;
        let lv = counter_level(a, 1)? as usize;
        let m = method(a, 2)?;
        edit_counter(wp, &name, |d| match d.methods.get_mut(lv - 1) {
            Some(x) => {
                *x = m;
                ok()
            }
            None => err("The counter has fewer levels"),
        })
    }),
    // (the codes of the counter follow its new name)
    ("CounterEditName", |wp, a| {
        let old = counter_known(wp, &name_arg(a, 0)?)?;
        let new = crate::counters::clean_name(&a.s(1));
        if new.is_empty() {
            return err(BAD);
        }
        if crate::counters::system_idx(&new).is_some() || wp.ed_ref().doc.opts.counters.iter().any(|d| d.name.eq_ignore_ascii_case(&new) && !d.name.eq_ignore_ascii_case(&old)) {
            return err("There is a counter of this name already");
        }
        edit_counter(wp, &old, |_| ok())?;
        doc_edit(wp, |doc| {
            for d in doc.opts.counters.iter_mut().filter(|d| d.name == old) {
                d.name = new.clone();
            }
            for el in doc.els.iter_mut() {
                if let El::Code(Code::Fmt(Fmt::Counter { name, .. })) = el {
                    if *name == old {
                        *name = new.clone();
                    }
                }
            }
        })
    }),
    ("CounterDlg", |wp, _| {
        let s = crate::counters::screen(wp);
        show(wp, s)
    }),
    ("CounterBoxNumberingDlg", |wp, _| {
        let s = crate::counters::screen_at(wp, SYSTEM[0], 1);
        show(wp, s)
    }),
    // ---- bar code, envelope
    ("BarcodeDlg", |wp, _| {
        let s = crate::barcode::prompt(wp, None);
        show(wp, s)
    }),
    // (the setting keeps 0 made from the address, 1 typed, 2 none)
    ("EnvelopeBarcodeSetup", |wp, a| {
        let v = match a.int(0) {
            0 => 1,
            1 => 0,
            2 => 2,
            _ => return err(BAD),
        };
        crate::setup::change(wp, |s| s.envelope_bar = v);
        ok()
    }),
    // ---- Button Bar
    ("ButtonBarSelect", |wp, a| {
        let want = a.s(0);
        let name = if want.trim().eq_ignore_ascii_case("Standard") || want.trim().is_empty() {
            String::new()
        } else {
            crate::bbar::own().into_iter().find(|n| n.eq_ignore_ascii_case(want.trim())).ok_or(Stop::Error("Button Bar not found".into()))?
        };
        crate::bbar::select(wp, &name);
        ok()
    }),
    ("ButtonBarPosition", |wp, a| {
        use crate::bbar::Pos;
        let p = match a.int(0) {
            0 => Pos::Left,
            1 => Pos::Top,
            3 => Pos::Right,
            4 => Pos::Bottom,
            _ => return err(BAD),
        };
        crate::setup::change(wp, |s| s.bars.pos = p);
        ok()
    }),
    // ---- windows
    ("FramedWindowSetup", |wp, a| {
        if a.on(0, true) {
            crate::frames::frame(wp);
        } else {
            crate::frames::maximize(wp);
        }
        ok()
    }),
    ("WindowFrame", |wp, _| {
        crate::frames::frame(wp);
        ok()
    }),
    ("WindowMinimize", |wp, _| {
        crate::frames::minimize(wp);
        ok()
    }),
    // (column and row of the screen where the window's frame begins)
    ("WindowMove", |wp, a| window_place(wp, Some(a.int(0) as i32), Some(a.int(1) as i32), None, None)),
    ("WindowSize", |wp, a| window_place(wp, Some(a.int(0) as i32), Some(a.int(1) as i32), Some(a.int(2) as i32), Some(a.int(3) as i32))),
    // ---- colour schemes of the screen
    ("ColorSchemeSelect", |wp, a| {
        let (_, key) = scheme(&a.s(0))?;
        crate::schemes::select(wp, &key);
        ok()
    }),
    // (a new scheme has the colours of the one in use, and is used)
    ("ColorSchemeCreate", |wp, a| {
        let key = wp.settings.colors.clone();
        let c = match key.as_str() {
            "custom" => wp.settings.custom.clone(),
            k if k.starts_with("scheme:") => wp.settings.scheme.clone(),
            k => crate::schemes::builtin(k).unwrap_or_default(),
        };
        if !crate::mac6c::settings_files() {
            return ok();
        }
        let Some(n) = crate::schemes::make(wp, &a.s(0), &c) else { return err("The color scheme was not created") };
        crate::schemes::select(wp, &format!("scheme:{n}"));
        ok()
    }),
    ("ColorSchemeCopy", |wp, a| {
        let (_, key) = scheme(&a.s(0))?;
        let c = scheme_colors(wp, &key);
        if !crate::mac6c::settings_files() {
            return ok();
        }
        match crate::schemes::make(wp, &a.s(1), &c) {
            Some(_) => ok(),
            None => err("The color scheme was not copied"),
        }
    }),
    // (only schemes of one's own; nothing is deleted in a headless run)
    ("ColorSchemeDelete", |wp, a| {
        let (name, key) = scheme(&a.s(0))?;
        if !key.starts_with("scheme:") {
            return err("Only color schemes of one's own can be deleted");
        }
        if !headless() {
            let _ = std::fs::remove_file(crate::schemes::file(&name));
            if wp.settings.colors == key {
                crate::schemes::select(wp, "her");
            }
        }
        ok()
    }),
    // ---- colour printing palettes
    ("ColorPaletteDlg", |wp, _| show(wp, crate::palette::list())),
    ("ColorPaletteCreate", |_, a| {
        let n = crate::palette::new_name(&a.s(0)).map_err(|e| Stop::Error(e.trim_start_matches("ERROR: ").into()))?;
        save_palette(&crate::palette::Pal { name: n, colors: crate::palette::standard().colors })
    }),
    ("ColorPaletteSelect", |wp, a| {
        let Some(n) = palette_name(&a.s(0)) else { return err("Palette not found") };
        set_palette(wp, &n);
        ok()
    }),
    // (nothing is deleted or renamed in a headless run)
    ("ColorPaletteDelete", |wp, a| {
        let p = own_palette(&a.s(0))?;
        if !headless() {
            let _ = std::fs::remove_file(crate::palette::file(&p.name));
            if wp.settings.font.palette.eq_ignore_ascii_case(&p.name) {
                set_palette(wp, "");
            }
        }
        ok()
    }),
    ("ColorPaletteRename", |wp, a| {
        let p = own_palette(&a.s(0))?;
        let n = crate::palette::new_name(&a.s(1)).map_err(|e| Stop::Error(e.trim_start_matches("ERROR: ").into()))?;
        if !headless() {
            std::fs::rename(crate::palette::file(&p.name), crate::palette::file(&n)).map_err(|e| Stop::Error(format!("Palette not renamed -- {e}")))?;
            if wp.settings.font.palette.eq_ignore_ascii_case(&p.name) {
                set_palette(wp, &n);
            }
        }
        ok()
    }),
    ("ColorAdd", |_, a| {
        let mut p = own_palette(&a.s(0))?;
        let name = a.s(5).trim().replace('=', "-");
        if name.is_empty() {
            return err(BAD);
        }
        if p.colors.iter().any(|c| c.name.eq_ignore_ascii_case(&name)) {
            return err("There is a color of this name already");
        }
        let c = crate::palette::Color { name, rgb: (pct255(a, 2), pct255(a, 3), pct255(a, 4)) };
        let at = if a.has(1) { (a.int(1).max(1) as usize - 1).min(p.colors.len()) } else { p.colors.len() };
        p.colors.insert(at, c);
        save_palette(&p)
    }),
    ("ColorDelete", |_, a| {
        let mut p = own_palette(&a.s(0))?;
        let Some(k) = p.colors.iter().position(|c| c.name.eq_ignore_ascii_case(a.s(1).trim())) else { return err("Color not found") };
        p.colors.remove(k);
        save_palette(&p)
    }),
    ("ColorModify", |_, a| {
        let mut p = own_palette(&a.s(0))?;
        let Some(k) = p.colors.iter().position(|c| c.name.eq_ignore_ascii_case(a.s(1).trim())) else { return err("Color not found") };
        let name = if a.has(5) && !a.s(5).trim().is_empty() { a.s(5).trim().replace('=', "-") } else { p.colors[k].name.clone() };
        if p.colors.iter().enumerate().any(|(j, c)| j != k && c.name.eq_ignore_ascii_case(&name)) {
            return err("There is a color of this name already");
        }
        p.colors[k] = crate::palette::Color { name, rgb: (pct255(a, 2), pct255(a, 3), pct255(a, 4)) };
        save_palette(&p)
    }),
    // (RGB or HLS; there is no CMYK here)
    ("ColorUnits", |wp, a| {
        let hls = match a.int(0) {
            0 => false,
            1 => true,
            _ => return err("Colors are shown as RGB or HLS"),
        };
        crate::setup::change(wp, |s| s.font.hls = hls);
        ok()
    }),
];

#[cfg(test)]
mod tests {
    use crate::doc::{Code, El};
    use crate::gfx::GBox;
    use crate::mac6_tests::{start, text, wp};
    use crate::ui::Wp;

    fn config() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    }

    fn go(src: &str) -> Wp {
        let mut w = wp();
        start(&mut w, src);
        assert!(!crate::mac6_vm::is_running(&w), "the macro still runs");
        if let Some(e) = crate::mac6_vm::last_error(&w) {
            panic!("macro error: {e}");
        }
        w
    }

    fn first_box(w: &Wp) -> GBox {
        w.ed_ref().doc.els.iter().find_map(|e| if let El::Code(Code::GBox(b)) = e { Some((**b).clone()) } else { None }).expect("a box")
    }

    #[test]
    fn mac6_gfx2_box_values() {
        let w = go("BoxCreate(FigureBox!) BoxImageBrightness(0.5) BoxImageContrast(-0.25) BoxImageFill(1) BoxTextFlowContour BoxContentPosition(Right!;Bottom!) BoxCounter(TableBoxCounter!) BoxCaptionRotation(Degrees90!) BoxCaptionWidth(2\") BoxEnd(Save!)");
        let b = first_box(&w);
        assert_eq!((b.img.bright, b.img.contrast, b.img.fill), (50, -25, 1));
        assert!(b.x.contour);
        assert_eq!((b.x.ch, b.x.cv, b.x.counter), (3, 3, 2));
        let c = b.x.cap.unwrap();
        assert_eq!((c.rot, c.width), (90, crate::gbox::CapW::Set(2400)));
        let w = go("BoxCreate(TextBox!) BoxCounter(UserBoxCounter!) BoxResetCounter BoxEnd(Save!)");
        assert_eq!(first_box(&w).x.counter, 0);
        // a screen of the box editor waits on the box being made
        let mut w = wp();
        start(&mut w, "BoxCreate(FigureBox!) BoxSizeDlg BoxEnd(Save!)");
        assert!(crate::mac6c::in_dialog(&w));
    }

    #[test]
    fn mac6_gfx2_box_styles() {
        let w = go("BoxStyleCopy(TextBox!;CurrentDoc!;CurrentDoc!;\"Note\") BoxStyleCopy(\"Note\";0;0;\"Aside\") BoxStyleDelete(\"Note\";CurrentDoc!)");
        let names: Vec<String> = w.ed_ref().doc.box_styles.iter().map(|s| s.name.clone()).collect();
        assert_eq!(names, vec!["Aside".to_string()]);
        assert_eq!(w.ed_ref().doc.box_styles[0].kind, crate::gfx::BoxKind::Text);
    }

    #[test]
    fn mac6_gfx2_border_and_fill_styles() {
        let w = go("BorderStyleCreate(\"Frame\") BorderTopLine(DoubleLine!) BorderStyleEnd(Save!) BorderStyleCopy(ThickBorder!;0;0;\"Heavy\") BorderStyleEdit(\"Frame\") BorderStyleName(\"Box Frame\") BorderStyleEnd(Save!) BorderStyleDelete(\"Heavy\";0)");
        let d = &w.ed_ref().doc.deco_defs;
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].0, "Box Frame");
        assert_eq!(d[0].1.sides[2].style, crate::linefill::DOUBLE);
        assert_eq!(d[0].1.sides[0].style, crate::linefill::SINGLE);
        let w = go("FillStyleCreate(\"Sky\") FillColors(\"\";0;0;255;100;\"\";255;255;255;100) FillStyleEnd(Save!) FillStyleCreate(\"Fade\") FillSetGradient(LinearGradient!;45;0;0;CalculateSteps!) FillStyleEnd(Save!) FillStyleCopy(Fill30!;0;0;\"Gray\") FillStyleDelete(\"Fade\";0) FillStyleEdit(\"Sky\") FillStyleName(\"Blue\") FillStyleEnd(Save!)");
        let f = &w.ed_ref().doc.fill_defs;
        let names: Vec<&str> = f.iter().map(|x| x.0.as_str()).collect();
        assert_eq!(names, vec!["Blue", "Gray"]);
        assert_eq!(f[0].1.fg, Some((0, 0, 255)));
        assert_eq!(f[1].1, crate::linefill::Fill::gray(30));
        let w = go("FillStyleCreate(\"Fade\") FillSetGradient(RadialGradient!;0) FillStyleEnd(Save!)");
        assert_eq!(w.ed_ref().doc.fill_defs[0].1.kind, crate::linefill::FillKind::Radial);
        // the line styles of the document
        let w = go("LineStyleCreate(\"Hair\") LineSegmentWidth(0.01\") LineStyleEnd(Save!) LineStyleCopy(\"Hair\";0;0;\"Hair 2\")");
        let names: Vec<&str> = w.ed_ref().doc.line_defs.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, vec!["Hair", "Hair 2"]);
    }

    #[test]
    fn mac6_gfx2_counters() {
        let w = go("CounterCreate(\"Steps\";{UpRoman!;LowLetter!}) CounterEditLevel(\"Steps\";3) CounterEditLevelMethod(\"Steps\";3;UpLetter!) CounterEditMethod(\"Steps\";Numbers!) CounterDisplay(\"Steps\";2) CounterSetMethod(FigureCounter!;1;LowRoman!) CounterEditName(\"Steps\";\"Stages\")");
        let c = &w.ed_ref().doc.opts.counters;
        assert_eq!(c.len(), 1);
        assert_eq!((c[0].name.as_str(), c[0].methods.clone()), ("Stages", vec![0, 1, 2]));
        assert_eq!(text(&w), "[Count Disp:Stages;Lev 2][Count Meth:Figure Box;Lev 1;Lowercase Roman]");
        let w = go("CounterCreate(\"A\") CounterDelete(\"A\")");
        assert!(w.ed_ref().doc.opts.counters.is_empty());
    }

    #[test]
    fn mac6_gfx2_settings() {
        config();
        let w = go("EnvelopeBarcodeSetup(AutomaticallyCreateBarcode!) ButtonBarPosition(Left!) ColorUnits(HLS!) FramedWindowSetup(On!) WindowSize(4;6;40;10) WindowMove(10;8)");
        assert_eq!(w.settings.envelope_bar, 0);
        assert_eq!(w.settings.bars.pos, crate::bbar::Pos::Left);
        assert!(w.settings.font.hls);
        assert_eq!(crate::frames::mode(&w, 0), crate::frames::Mode::Frame);
        assert_eq!(crate::frames::rect(&w, 0), Some((10, 8, 40, 10)));
        // a palette of one's own and its colours
        let _ = std::fs::remove_file(crate::palette::file("Mac6 Test Pal"));
        let w = go("ColorPaletteCreate(\"Mac6 Test Pal\") ColorAdd(\"Mac6 Test Pal\";1;255;0;0;\"Fire\") ColorModify(\"Mac6 Test Pal\";\"Fire\";0;255;0;\"Leaf\") ColorPaletteSelect(\"Mac6 Test Pal\")");
        let p = crate::palette::load("Mac6 Test Pal").unwrap();
        assert_eq!((p.colors[0].name.as_str(), p.colors[0].rgb), ("Leaf", (0, 100, 0)));
        assert_eq!(w.settings.font.palette, "Mac6 Test Pal");
        go("ColorDelete(\"Mac6 Test Pal\";\"Leaf\")");
        assert!(crate::palette::load("Mac6 Test Pal").unwrap().colors.iter().all(|c| c.name != "Leaf"));
        let _ = std::fs::remove_file(crate::palette::file("Mac6 Test Pal"));
        // colour schemes of the screen, the Button Bar
        let _ = std::fs::remove_file(crate::schemes::file("Mac6 Test Scheme"));
        let w = go("ButtonBarSelect(\"Standard\") ColorSchemeCreate(\"Mac6 Test Scheme\")");
        assert_eq!(w.settings.colors, "scheme:Mac6 Test Scheme");
        assert!(w.settings.button_bar && w.settings.bars.name.is_empty());
        let _ = std::fs::remove_file(crate::schemes::file("Mac6 Test Scheme"));
    }
}
