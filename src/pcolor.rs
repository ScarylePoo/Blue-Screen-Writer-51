//! Ctrl-F8 Font, 5 Print Color: the `[Color:Red]` code.  The text behind
//! it is printed in that colour (View Document, printer, PDF, .docx) and
//! shown in the nearest of the screen's 16 colours.
//!
//! On the edit screen the colour changes only the letters of text that
//! has no attribute: bold, underlined … text keeps the colours of its
//! attribute (Setup: Colors), which there say more than the print colour.
//! Black, the colour every document starts with, changes nothing.

use crate::doc::*;
use crate::fmt::Fmt;
use crate::grid::{Rgb, Style, pal};
use crate::menus::{Edit, Form, Item};
use crate::ui::{Screen, Wp};
use std::rc::Rc;

/// The colours of 5.1's Print Color screen: name, red, green, blue (%).
pub const COLORS: [(&str, u8, u8, u8); 11] = [
    ("Black", 0, 0, 0),
    ("White", 100, 100, 100),
    ("Red", 67, 0, 0),
    ("Green", 0, 67, 0),
    ("Blue", 0, 0, 67),
    ("Yellow", 67, 67, 0),
    ("Magenta", 67, 0, 67),
    ("Cyan", 0, 67, 67),
    ("Orange", 67, 25, 0),
    ("Gray", 50, 50, 50),
    ("Brown", 67, 33, 0),
];

/// `Red`, or `50%,20%,10%` for a mixture without a name.
pub fn name(r: u8, g: u8, b: u8) -> String {
    match COLORS.iter().find(|c| (c.1, c.2, c.3) == (r, g, b)) {
        Some(c) => c.0.into(),
        None => format!("{r}%,{g}%,{b}%"),
    }
}

/// Percent → `0xRRGGBB`.
pub fn rgb(r: u8, g: u8, b: u8) -> u32 {
    let v = |p: u8| (p.min(100) as u32 * 255 + 50) / 100;
    v(r) << 16 | v(g) << 8 | v(b)
}

/// `0xRRGGBB` → the percentages (a named colour when one is that near).
pub fn from_rgb(c: u32) -> (u8, u8, u8) {
    let p = |v: u32| ((v & 255) * 100 + 127) / 255;
    let (r, g, b) = (p(c >> 16) as u8, p(c >> 8) as u8, p(c) as u8);
    let near = |x: u8, y: u8| x.abs_diff(y) <= 1;
    match COLORS.iter().find(|k| near(k.1, r) && near(k.2, g) && near(k.3, b)) {
        Some(k) => (k.1, k.2, k.3),
        None => (r, g, b),
    }
}

/// `RRGGBB` as Word writes a colour.
pub fn hex(c: u32) -> String {
    format!("{:06X}", c & 0xFF_FFFF)
}

/// The screen colour for print colour `c`: the nearest of the 16, but
/// never the background's own.
pub fn screen_fg(c: u32, bg: Rgb) -> Rgb {
    let d = |a: u32, b: u32| {
        let ch = |x: u32, s: u32| ((x >> s) & 255) as i32;
        [16, 8, 0].iter().map(|&s| (ch(a, s) - ch(b, s)).pow(2)).sum::<i32>()
    };
    let mut all: Vec<Rgb> = pal::ALL.to_vec();
    all.sort_by_key(|p| d(p.0, c));
    all.into_iter().find(|p| *p != bg).unwrap_or(pal::LGRAY)
}

/// The style of a character on the edit screen: text without an
/// attribute takes the print colour, everything else stays.
pub fn on_screen(st: Style, attrs: AttrSet, color: u32, normal: Style) -> Style {
    if color == 0 || !attrs.is_empty() || st.fg != normal.fg || st.bg != normal.bg {
        return st;
    }
    Style { fg: screen_fg(color, st.bg), ..st }
}

thread_local! {
    /// Where the print colour changes in the document drawn last: (layout
    /// number, first element with the colour, colour).
    static CHANGES: std::cell::RefCell<(u64, Vec<(usize, u32)>)> = const { std::cell::RefCell::new((u64::MAX, Vec::new())) };
}

/// The print colour of the elements `from..to` of the editor's document:
/// a function from element index to colour (None: all black).  Found once
/// per layout.
pub fn colors_for(e: &crate::editor::Editor, from: usize, to: usize) -> Option<Vec<(usize, u32)>> {
    CHANGES.with(|c| {
        let mut c = c.borrow_mut();
        if c.0 != e.layout_gen {
            let mut v = vec![];
            let mut cur = 0u32;
            for el in &e.doc.initial_codes {
                if let El::Code(Code::Fmt(Fmt::Color(r, g, b))) = el {
                    cur = rgb(*r, *g, *b);
                }
            }
            if cur != 0 {
                v.push((0, cur));
            }
            // (a long text: from the codes the layout lists, when it is
            // the layout of the text as it is)
            match e.code_places(crate::layout::K_COLOR) {
                Some(at) => {
                    for k in at {
                        if let Some(El::Code(Code::Fmt(Fmt::Color(r, g, b)))) = e.doc.els.get(k) {
                            v.push((k, rgb(*r, *g, *b)));
                        }
                    }
                }
                None => {
                    for (k, el) in e.doc.els.iter().enumerate() {
                        if let El::Code(Code::Fmt(Fmt::Color(r, g, b))) = el {
                            v.push((k, rgb(*r, *g, *b)));
                        }
                    }
                }
            }
            *c = (e.layout_gen, v);
        }
        if c.1.is_empty() {
            return None;
        }
        // the change in effect at `from`, and those inside the range
        let a = c.1.partition_point(|x| x.0 <= from).saturating_sub(1);
        let b = c.1.partition_point(|x| x.0 < to);
        let part: Vec<(usize, u32)> = c.1[a..b.max(a)].to_vec();
        if part.iter().all(|x| x.1 == 0) { None } else { Some(part) }
    })
}

/// The colour of element `el` in a list from [`colors_for`].
pub fn color_of(part: &[(usize, u32)], el: usize) -> u32 {
    let k = part.partition_point(|x| x.0 <= el);
    if k == 0 { 0 } else { part[k - 1].1 }
}

fn insert(wp: &mut Wp, r: u8, g: u8, b: u8) {
    wp.ed().insert_format(Code::Fmt(Fmt::Color(r, g, b)));
    wp.after_edit();
}

/// The print colour in force at the cursor (red, green, blue in percent).
pub(crate) fn current(wp: &Wp) -> (u8, u8, u8) {
    let e = wp.ed_ref();
    let mut cur = (0, 0, 0);
    for el in e.doc.initial_codes.iter().chain(e.doc.els[..e.cursor.min(e.doc.els.len())].iter()) {
        if let El::Code(Code::Fmt(Fmt::Color(r, g, b))) = el {
            cur = (*r, *g, *b);
        }
    }
    cur
}

/// The Print Color screen: 5.1's eleven colours with their mixture, and
/// Other: red, green and blue in percent (it shows the current colour).
pub fn screen(wp: &Wp) -> Box<dyn Screen> {
    // a Color Printing Palette of one's own: its colours (palette.rs)
    if let Some(s) = crate::palette::pick(wp) {
        return s;
    }
    form()
}

/// The screen of the Standard palette.
pub fn form() -> Box<dyn Screen> {
    const LABELS: [&str; 11] = ["Blac~k", "~White", "~Red", "~Green", "~Blue", "~Yellow", "~Magenta", "~Cyan", "Orang~e", "Gr~ay", "Brow~n"];
    const KEYS: [char; 11] = ['1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'N'];
    let mix = |r: u8, g: u8, b: u8| format!("{r:>4}%  {g:>4}%  {b:>4}%");
    let mut items: Vec<Item> = COLORS
        .iter()
        .enumerate()
        .map(|(k, &(_, r, g, b))| Item {
            key: KEYS[k],
            labels: vec![LABELS[k]],
            value: Rc::new(move |_| vec![mix(r, g, b)]),
            edit: Edit::Action(Rc::new(move |wp| insert(wp, r, g, b))),
        })
        .collect();
    items.push(Item {
        key: 'O',
        labels: vec!["~Other      Red", "            Green", "            Blue"],
        value: Rc::new(|wp| {
            let (r, g, b) = current(wp);
            vec![format!("{r}%"), format!("{g}%"), format!("{b}%")]
        }),
        edit: Edit::Fields(Rc::new(|wp, v| {
            let cur = current(wp);
            let p = |s: &str, d: u8| s.trim().trim_end_matches('%').trim().parse::<u32>().map_or(d, |x| x.min(100) as u8);
            let new = (p(&v[0], cur.0), p(&v[1], cur.1), p(&v[2], cur.2));
            if new != cur {
                insert(wp, new.0, new.1, new.2);
            }
        })),
    });
    let mut f = Form::new("Print Color", items);
    f.value_col = 30;
    f
}

/// The Font menu of the 6.x bar: Print Color.
pub fn open(wp: &mut Wp) {
    let s = screen(wp);
    wp.push(s);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::{Func, Input};
    use crate::layout::{MonoMetrics, layout};

    fn code(r: u8, g: u8, b: u8) -> El {
        El::Code(Code::Fmt(Fmt::Color(r, g, b)))
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    #[test]
    fn names_and_values() {
        assert_eq!(crate::reveal::code_text(&Code::Fmt(Fmt::Color(67, 0, 0))), "[Color:Red]");
        assert_eq!(crate::reveal::code_text(&Code::Fmt(Fmt::Color(50, 20, 10))), "[Color:50%,20%,10%]");
        assert_eq!(rgb(67, 0, 0), 0xAB0000);
        assert_eq!(rgb(100, 100, 100), 0xFFFFFF);
        assert_eq!(from_rgb(0xAB0000), (67, 0, 0));
        assert_eq!(from_rgb(0xFF0000), (100, 0, 0));
        assert_eq!(from_rgb(rgb(50, 20, 10)), (50, 20, 10));
        // through the stream of our own files
        let c = Code::Fmt(Fmt::Color(67, 25, 0));
        assert_eq!(crate::stream::str_to_code(&crate::stream::code_to_str(&c)), Some(c));
    }

    /// (The 6.2 interface: Color... of the Font box is the box Color
    /// Selection, tested in dlg_font.rs.)
    #[test]
    fn the_menu_makes_the_code() {
        {
            let boxes = false;
            let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
            crate::dlg::set(boxes);
            let mut wp = Wp::new(80, 25);
            keys(&mut wp, "ab");
            // Ctrl-F8, 5 Print Color (6.x: Color..., C in the Font box), 3 Red
            wp.input(Input::Func(Func::Font));
            keys(&mut wp, if boxes { "c" } else { "5" });
            let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
            wp.draw(&mut g);
            let s: String = (0..25).flat_map(|r| (0..80).map(move |c| (c, r))).map(|(c, r)| g.get(c, r).unwrap().ch).collect();
            assert!(s.contains("Print Color") && s.contains("Orange") && s.contains("Other"), "{s}");
            keys(&mut wp, "3");
            assert!(!wp.has_screens());
            assert_eq!(wp.ed_ref().doc.els[2], code(67, 0, 0));
            // a second colour at the same place takes the first one's place
            wp.input(Input::Func(Func::Font));
            keys(&mut wp, if boxes { "ca" } else { "5a" });
            assert_eq!(wp.ed_ref().doc.els[2..], [code(50, 50, 50)]);
            // O Other: 10 %, 20 %, 30 %
            keys(&mut wp, "c");
            wp.input(Input::Func(Func::Font));
            keys(&mut wp, if boxes { "co10" } else { "5o10" });
            wp.input(Input::Func(Func::Enter));
            keys(&mut wp, "20");
            wp.input(Input::Func(Func::Enter));
            keys(&mut wp, "30");
            wp.input(Input::Func(Func::Enter));
            wp.input(Input::Func(Func::Exit));
            assert_eq!(wp.ed_ref().doc.els.last(), Some(&code(10, 20, 30)));
            crate::dlg::set(false);
        }
    }

    #[test]
    fn printed_and_shown_in_colour() {
        let mut d = Document::from_text("ab");
        d.els.insert(1, code(67, 0, 0));
        d.els.push(El::Code(Code::AttrOn(Attr::Bold)));
        d.els.push(El::Ch('c'));
        d.els.push(El::Code(Code::AttrOff(Attr::Bold)));
        d.els.push(code(0, 0, 0));
        d.els.push(El::Ch('d'));
        let m = MonoMetrics;
        let l = layout(&d, &m);
        let pages = crate::page::build_pages(&d, &l, &m);
        let ink: Vec<(String, u32)> = pages[0].runs.iter().map(|r| (r.text.iter().collect(), r.color)).collect();
        assert_eq!(ink, vec![("a".into(), 0), ("b".into(), 0xAB0000), ("c".into(), 0xAB0000), ("d".into(), 0)]);
        // the edit screen: plain text in the nearest colour, bold as bold
        let mut wp = Wp::new(80, 25);
        wp.ed().set_els(d.els.clone());
        let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        let row = wp.doc_top();
        let cell = |c: usize| *g.get(c + 10, row).unwrap();
        let th = wp.theme_for(wp.cur);
        assert_eq!((cell(0).ch, cell(0).fg), ('a', th.normal.fg));
        assert_eq!((cell(1).ch, cell(1).fg, cell(1).bg), ('b', pal::RED, th.normal.bg));
        assert_eq!((cell(2).ch, cell(2).fg), ('c', th.for_attrs(AttrSet(Attr::Bold.bit())).fg));
        assert_eq!((cell(3).ch, cell(3).fg), ('d', th.normal.fg));
        // blue text on the blue screen: the next nearest colour
        assert_eq!(screen_fg(rgb(0, 0, 67), pal::BLUE), pal::LBLUE);
        assert_eq!(screen_fg(rgb(67, 25, 0), pal::BLUE), pal::BROWN);
        assert_eq!(screen_fg(rgb(100, 100, 100), pal::BLUE), pal::WHITE);
    }

    #[test]
    fn colour_in_a_docx_both_ways() {
        let mut d = Document::from_text("plain red green\n");
        d.els.insert(6, code(67, 0, 0));
        d.els.insert(11, code(10, 60, 20));
        // our own file: exactly the codes
        let r = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
        assert_eq!(r.els, d.els);
        // as Word reads it: w:color on the runs; and a .docx from Word
        // gives the codes
        let (xml, f) = crate::docx::tests::as_foreign(&d);
        assert!(xml.contains("<w:color w:val=\"AB0000\"/>") && xml.contains("<w:color w:val=\"1A9933\"/>"), "{xml}");
        let codes: Vec<&El> = f.els.iter().filter(|e| matches!(e, El::Code(Code::Fmt(Fmt::Color(..))))).collect();
        assert_eq!(codes, vec![&code(67, 0, 0), &code(10, 60, 20)]);
        assert_eq!(f.plain_text(0, f.len()).trim_end(), "plain red green");
        let k = f.els.iter().position(|e| *e == code(67, 0, 0)).unwrap();
        assert_eq!(f.plain_text(0, k), "plain ");
    }
}
