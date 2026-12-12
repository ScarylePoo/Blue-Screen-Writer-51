//! The options of a kind of graphics box in the 6.2 interface (Alt-F9,
//! B, B, 5 Options, then the kind): the `[Fig Opt]` code of 5.1 (and
//! `[Tbl Opt]`, `[Txt Opt]`, `[Usr Opt]`, `[Equ Opt]`), which 6.2 itself
//! does not have (there the box styles hold such settings), as a box in
//! the manner of 6.2's: the border lines of each side, the room outside
//! and inside them, the numbering of the captions, their style and
//! place, the least offset from the paragraph, the gray shading.  OK puts
//! the code in at the cursor, as 5.1's Options screen does on leaving.
//! The 5.1 interface keeps its screen (gfxui.rs).

use crate::doc::*;
use crate::gfx::{BORDER_NAMES, BoxKind, BoxOpts, NUM_NAMES};
use crate::ibox62::{Act, IBox, It, K, St};
use crate::ui::{Screen, Wp};
use std::cell::RefCell;
use std::rc::Rc;

/// The options of `kind` in force where the cursor is.
fn at_cursor(wp: &Wp, kind: BoxKind) -> BoxOpts {
    let e = wp.ed_ref();
    e.doc.els[..e.cursor.min(e.doc.els.len())]
        .iter()
        .rev()
        .find_map(|el| match el {
            El::Code(Code::BoxOpt(o)) if o.kind == kind => Some((**o).clone()),
            _ => None,
        })
        .unwrap_or_else(|| BoxOpts::default_for(kind))
}

fn measure(s: &str) -> Result<i32, String> {
    match parse_measure(s) {
        Some(v) if (0..=12_000).contains(&v) => Ok(v),
        Some(_) => Err("From 0\" to 10\"".into()),
        None => Err(format!("Not a measure: {s}")),
    }
}

fn borders(_: &BoxOpts) -> Vec<&'static str> {
    BORDER_NAMES.to_vec()
}
fn nums(_: &BoxOpts) -> Vec<&'static str> {
    NUM_NAMES.to_vec()
}

fn side(label: &'static str, row: usize, k: usize) -> It<BoxOpts> {
    let get: fn(&BoxOpts) -> usize = match k {
        0 => |o| o.border[0] as usize,
        1 => |o| o.border[1] as usize,
        2 => |o| o.border[2] as usize,
        _ => |o| o.border[3] as usize,
    };
    let set: fn(&mut BoxOpts, &Wp, usize) = match k {
        0 => |o, _, v| o.border[0] = v.min(6) as u8,
        1 => |o, _, v| o.border[1] = v.min(6) as u8,
        2 => |o, _, v| o.border[2] = v.min(6) as u8,
        _ => |o, _, v| o.border[3] = v.min(6) as u8,
    };
    It::new('\0', label, K::Drop { opts: borders, get, set, w: 11, field: None }, row, 4, 16)
}

fn space(label: &'static str, row: usize, inside: bool, k: usize) -> It<BoxOpts> {
    let get: fn(&BoxOpts, &Wp) -> String = match (inside, k) {
        (false, 0) => |o, _| fmt_inches(o.outside[0]),
        (false, 1) => |o, _| fmt_inches(o.outside[1]),
        (false, 2) => |o, _| fmt_inches(o.outside[2]),
        (false, _) => |o, _| fmt_inches(o.outside[3]),
        (true, 0) => |o, _| fmt_inches(o.inside[0]),
        (true, 1) => |o, _| fmt_inches(o.inside[1]),
        (true, 2) => |o, _| fmt_inches(o.inside[2]),
        (true, _) => |o, _| fmt_inches(o.inside[3]),
    };
    let set: fn(&mut BoxOpts, &Wp, &str) -> Result<(), String> = match (inside, k) {
        (false, 0) => |o, _, s| measure(s).map(|v| o.outside[0] = v),
        (false, 1) => |o, _, s| measure(s).map(|v| o.outside[1] = v),
        (false, 2) => |o, _, s| measure(s).map(|v| o.outside[2] = v),
        (false, _) => |o, _, s| measure(s).map(|v| o.outside[3] = v),
        (true, 0) => |o, _, s| measure(s).map(|v| o.inside[0] = v),
        (true, 1) => |o, _, s| measure(s).map(|v| o.inside[1] = v),
        (true, 2) => |o, _, s| measure(s).map(|v| o.inside[2] = v),
        (true, _) => |o, _, s| measure(s).map(|v| o.inside[3] = v),
    };
    It::new('\0', label, K::Num { get, set, spin: None, w: 8 }, row, 38, 54)
}

const CAPTION: [&str; 4] = ["Below Box, Outside", "Below Box, Inside", "Above Box, Outside", "Above Box, Inside"];

/// OK: the options in, as a code at the cursor: none when they are the
/// ones in force there already; an options code of the same kind right
/// before the cursor is replaced rather than another put beside it.
fn ok(wp: &mut Wp, st: &St<BoxOpts>) -> Act {
    let o = st.borrow().clone();
    if o == at_cursor(wp, o.kind) {
        return Act::Close;
    }
    let e = wp.ed();
    let at = e.cursor.min(e.doc.els.len());
    if at > 0 && matches!(&e.doc.els[at - 1], El::Code(Code::BoxOpt(x)) if x.kind == o.kind) {
        e.snapshot();
        e.doc.els[at - 1] = El::Code(Code::BoxOpt(Box::new(o)));
        e.dirty();
    } else {
        e.insert_code(Code::BoxOpt(Box::new(o)));
    }
    wp.after_edit();
    Act::Close
}

/// `Figure Box Options` (and the other kinds): the options of 5.1's
/// Options screen as a box of the 6.2 interface.
pub fn options_box(wp: &Wp, kind: BoxKind) -> Box<dyn Screen> {
    let st = Rc::new(RefCell::new(at_cursor(wp, kind)));
    let items = vec![
        It::new('1', "~Border Style", K::Group(vec![1, 2, 3, 4]), 2, 2, 0),
        side("~Left", 3, 0),
        side("~Right", 4, 1),
        side("~Top", 5, 2),
        side("~Bottom", 6, 3),
        It::new('2', "~Outside Border Space", K::Group(vec![6, 7, 8, 9]), 2, 36, 0).typing_first(),
        space("~Left:", 3, false, 0),
        space("~Right:", 4, false, 1),
        space("~Top:", 5, false, 2),
        space("~Bottom:", 6, false, 3),
        It::new('3', "~Inside Border Space", K::Group(vec![11, 12, 13, 14]), 8, 36, 0).typing_first(),
        space("~Left:", 9, true, 0),
        space("~Right:", 10, true, 1),
        space("~Top:", 11, true, 2),
        space("~Bottom:", 12, true, 3),
        It::new('4', "~First Level Numbering Method", K::Drop { opts: nums, get: |o| o.num1 as usize, set: |o, _, v| o.num1 = v.min(3) as u8, w: 14, field: None }, 14, 2, 38),
        It::new('5', "~Second Level Numbering Method", K::Drop { opts: nums, get: |o| o.num2 as usize, set: |o, _, v| o.num2 = v.min(3) as u8, w: 14, field: None }, 15, 2, 38),
        It::new(
            '6',
            "~Caption Number Style:",
            K::Num {
                get: |o: &BoxOpts, _: &Wp| o.cap_style.clone(),
                set: |o: &mut BoxOpts, _: &Wp, s: &str| {
                    o.cap_style = s.to_string();
                    Ok(())
                },
                spin: None,
                w: 28,
            },
            16,
            2,
            38,
        )
        .max(60),
        It::new(
            '7',
            "~Position of Caption",
            K::Drop {
                opts: |_| CAPTION.to_vec(),
                get: |o| (o.cap_pos.min(1) as usize) * 2 + usize::from(o.cap_inside),
                set: |o, _, v| {
                    o.cap_pos = (v / 2).min(1) as u8;
                    o.cap_inside = v % 2 == 1;
                },
                w: 18,
                field: None,
            },
            17,
            2,
            38,
        ),
        It::new('8', "~Minimum Offset from Paragraph:", K::Num { get: |o: &BoxOpts, _: &Wp| fmt_inches(o.min_offset), set: |o: &mut BoxOpts, _: &Wp, s: &str| measure(s).map(|v| o.min_offset = v), spin: None, w: 8 }, 18, 2, 38),
        It::new(
            '9',
            "~Gray Shading (% of Black):",
            K::Num {
                get: |o: &BoxOpts, _: &Wp| o.gray.to_string(),
                set: |o: &mut BoxOpts, _: &Wp, s: &str| match s.trim().trim_end_matches('%').trim().parse::<u32>() {
                    Ok(n) if n <= 100 => {
                        o.gray = n as u8;
                        Ok(())
                    }
                    _ => Err("From 0 to 100".into()),
                },
                spin: Some(|o: &mut BoxOpts, up: bool| o.gray = if up { (o.gray + 10).min(100) } else { o.gray.saturating_sub(10) }),
                w: 4,
            },
            19,
            2,
            38,
        ),
    ];
    let title = match kind {
        BoxKind::Figure => "Figure Box Options",
        BoxKind::Table => "Table Box Options",
        BoxKind::Text => "Text Box Options",
        BoxKind::User => "User Box Options",
        BoxKind::Equation => "Equation Box Options",
    };
    let mut b = IBox::new(title, 70, 23, st, items, vec![], ok).compared();
    b.bias = -1;
    Box::new(b)
}
