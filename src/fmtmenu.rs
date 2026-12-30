//! Shift-F8 Format: the Line, Page, Document and Other screens with all
//! their sub-screens (Line Numbering, Page Numbering, Page Number
//! Position, Paper Size/Type, Labels, Suppress, Printer Functions, Border
//! Options), the hyphenation prompt, Block Protect and the Home-key codes
//! (hard tabs, `[ISRt]`, `[/]`).

use crate::doc::*;
use crate::fmt::*;
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::menus::{Edit, Form, Item};
use crate::screens::*;
use crate::ui::{Outcome, Screen, Wp};
use std::cell::RefCell;
use std::rc::Rc;

fn yn(b: bool) -> String {
    if b { "Yes".into() } else { "No".into() }
}

fn is_yes(s: &str) -> bool {
    s.trim().to_lowercase().starts_with(['y', 'j'])
}

fn fs(wp: &Wp) -> crate::editor::FormatState {
    let e = wp.ed_ref();
    e.format_state_at(e.cursor)
}

fn fx(wp: &Wp) -> FmtState {
    let e = wp.ed_ref();
    state_at(&e.doc, e.cursor)
}

fn ins(wp: &mut Wp, f: Fmt) {
    wp.ed().insert_format(Code::Fmt(f));
}

fn item(key: char, label: &'static str, value: impl Fn(&Wp) -> Vec<String> + 'static, edit: Edit) -> Item {
    Item { key, labels: vec![label], value: Rc::new(value), edit }
}

fn item2(key: char, labels: Vec<&'static str>, value: impl Fn(&Wp) -> Vec<String> + 'static, edit: Edit) -> Item {
    Item { key, labels, value: Rc::new(value), edit }
}

fn fields(f: impl Fn(&mut Wp, Vec<String>) + 'static) -> Edit {
    Edit::Fields(Rc::new(f))
}

fn parse_pct(s: &str) -> Option<u32> {
    s.trim().trim_end_matches('%').trim().parse().ok()
}

/// A Form that does something when it is left (F7, Enter, 0) — used for
/// screens whose settings become one code, like Line Numbering.
pub struct FormOnClose {
    form: Box<Form>,
    on_close: Option<Box<dyn FnOnce(&mut Wp)>>,
}

impl FormOnClose {
    pub fn new(form: Box<Form>, f: impl FnOnce(&mut Wp) + 'static) -> Box<FormOnClose> {
        Box::new(FormOnClose { form, on_close: Some(Box::new(f)) })
    }
}

thread_local! {
    /// `left_by_exit`.
    static BY_EXIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// For what a `FormOnClose` does on closing: was the form left by one of
/// its own keys (Exit, Enter, 0, Space), not backed out of with Esc or
/// by a key that is no choice?
pub fn left_by_exit() -> bool {
    BY_EXIT.with(|c| c.get())
}

impl FormOnClose {
    /// The form closed (`out`) other than by Cancel: what it does on closing.
    fn after(&mut self, wp: &mut Wp, out: Outcome, cancel: bool) -> Outcome {
        if matches!(out, Outcome::Close | Outcome::CloseAll) && !cancel && !self.form.cancelled() {
            if let Some(f) = self.on_close.take() {
                f(wp);
                wp.after_edit();
            }
        }
        out
    }
}

impl Screen for FormOnClose {
    fn full_screen(&self) -> bool {
        // (6.x: a box over the document)
        self.form.full_screen()
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let out = self.form.input(wp, i);
        // (6.x, a box with Cancel: Esc is Cancel too; and Enter or Space on
        // the Cancel button: the form says how it was left)
        let cancel = matches!(i, Input::Func(Func::Cancel)) || (matches!(i, Input::Func(Func::Esc)) && crate::dlg::on() && self.form.cancel.is_some());
        BY_EXIT.with(|c| c.set(matches!(i, Input::Func(Func::Exit | Func::Enter) | Input::Char('0' | ' '))));
        let out = self.after(wp, out, cancel);
        BY_EXIT.with(|c| c.set(false));
        out
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        let out = self.form.mouse_select(wp, n, double);
        self.after(wp, out, false)
    }
    fn ok_parent(&self) -> bool {
        self.form.ok_parent()
    }
    fn closing(&mut self, wp: &mut Wp) {
        self.after(wp, Outcome::Close, false);
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.form.draw(wp, g)
    }
}

// =================================================================== Line

pub fn format_line() -> Box<dyn Screen> {
    let items = vec![
        // (5.1 marks the y, measured; H is Line Height)
        item('1', "H~yphenation", |wp| vec![yn(fs(wp).hyph)], Edit::YesNo(Rc::new(|wp, y| wp.ed().insert_format(Code::Hyphenation(y))))),
        item2(
            '2',
            vec!["Hyphenation ~Zone -  Left", "                     Right"],
            |wp| {
                let z = fx(wp).hzone;
                vec![format!("{}%", z.0), format!("{}%", z.1)]
            },
            fields(|wp, v| {
                let z = fx(wp).hzone;
                let l = parse_pct(&v[0]).unwrap_or(z.0 as u32).min(100) as u8;
                let r = parse_pct(&v[1]).unwrap_or(z.1 as u32).min(100) as u8;
                if (l, r) != z {
                    ins(wp, Fmt::HZone { left: l, right: r });
                }
            }),
        ),
        item(
            '3',
            "~Justification",
            |wp| vec![fs(wp).just.name().into()],
            Edit::Choice(
                // (Full, All Lines is from 6.x)
                if crate::dlg::extras() { vec!["Left", "Center", "Right", "Full", "Full, ~All Lines"] } else { vec!["Left", "Center", "Right", "Full"] },
                Rc::new(|wp, k| {
                    let j = [Justify::Left, Justify::Center, Justify::Right, Justify::Full, Justify::FullAll][k];
                    wp.ed().insert_format(Code::Just(j));
                }),
            ),
        ),
        item(
            '4',
            "Line ~Height",
            |wp| vec![fx(wp).ln_height.map(fmt_inches).unwrap_or_else(|| "Auto".into())],
            Edit::Choice(
                vec!["Auto", "Fixed"],
                Rc::new(|wp, k| {
                    if k == 0 {
                        ins(wp, Fmt::LnHeight(None));
                    } else {
                        let f = fs(wp);
                        let cur = fx(wp).ln_height.unwrap_or(crate::layout::auto_line_height(wp.ed_ref().metrics(), &f.font).max(1));
                        wp.push(Prompt::new("", &fmt_inches(cur), |wp, s| {
                            if let Some(h) = s.and_then(|s| parse_measure(&s)).filter(|h| *h > 0) {
                                ins(wp, Fmt::LnHeight(Some(h)));
                                wp.after_edit();
                            }
                            None
                        }));
                    }
                }),
            ),
        ),
        item(
            '5',
            "Line ~Numbering",
            |wp| vec![yn(fx(wp).ln_num.is_some())],
            Edit::Sub(Rc::new(|_| {
                YesNo::new("Line Numbering?", false, |wp, y| {
                    if !y {
                        if fx(wp).ln_num.is_some() {
                            ins(wp, Fmt::LnNum(None));
                            wp.after_edit();
                        }
                        return None;
                    }
                    Some(line_numbering(wp))
                })
            })),
        ),
        item(
            '6',
            "Line ~Spacing",
            |wp| {
                let s = fs(wp).spacing;
                vec![if s % 100 == 0 { format!("{}", s / 100) } else { format!("{}", s as f64 / 100.0) }]
            },
            fields(|wp, v| {
                if let Ok(x) = v[0].trim().replace(',', ".").parse::<f64>() {
                    if x > 0.0 && x < 100.0 {
                        wp.ed().insert_format(Code::LineSpacing((x * 100.0).round() as u32));
                    }
                }
            }),
        ),
        item2(
            '7',
            vec!["~Margins - Left", "            Right"],
            |wp| {
                let f = fs(wp);
                vec![fmt_inches(f.left), fmt_inches(f.right)]
            },
            fields(|wp, v| {
                let f = fs(wp);
                let l = parse_measure(&v[0]).unwrap_or(f.left);
                let r = parse_measure(&v[1]).unwrap_or(f.right);
                if (l, r) != (f.left, f.right) {
                    wp.ed().insert_format(Code::LRMargin { left: l, right: r });
                }
            }),
        ),
        item('8', "~Tab Set", |wp| vec![crate::reveal::tabs_text(&fs(wp).tabs)], Edit::Sub(Rc::new(|wp| Box::new(crate::tabset::TabRuler::new(wp))))),
        widow_item('9', "~Widow/Orphan Protection"),
        // not in 5.1: a box around paragraphs (borders.rs)
        item('B', "Paragraph ~Borders", |_| vec![], Edit::Sub(Rc::new(|wp| crate::borders::form(wp, false)))),
        // not in 5.1: margins, first line indent and spacing of paragraphs
        // (6.x has them in its Margins box)
        item('P', "~Paragraph Margins", |_| vec![], Edit::Sub(Rc::new(|_| para_margins()))),
    ];
    // 6.x: 1 Tab Set, 2 Justification, 3 Line Spacing, 4 Line Numbering,
    // 5 Paragraph Borders, 6 Hyphenation, 7 Hyphenation Zone, 8 Line Height
    // (Widow/Orphan is in Other Format there)
    if crate::dlg::on() {
        // (the left and right margins are in Margin Format there, as in 6.2)
        let items: Vec<Item> = items.into_iter().filter(|it| it.key != '9' && it.key != 'P' && it.key != '7').collect();
        let items = crate::menus::rekey(items, &[('8', '1'), ('3', '2'), ('6', '3'), ('5', '4'), ('B', '5'), ('1', '6'), ('2', '7'), ('4', '8')]);
        // (the labels of 6.2; the zone under a heading of its own)
        let mut items = crate::menus::relabel(items, &[('1', "~Tab Set..."), ('3', "Line ~Spacing:"), ('4', "Line ~Numbering..."), ('5', "Paragraph ~Borders..."), ('6', "H~yphenation")]);
        for it in items.iter_mut() {
            match it.key {
                '4' => it.value = Rc::new(|wp| vec![(if fx(wp).ln_num.is_some() { "On" } else { "Off" }).into()]),
                // (6.2: `10  %`, the number in a field of three)
                '7' => {
                    it.value = Rc::new(|wp| {
                        let z = fx(wp).hzone;
                        vec![format!("{:<3} %", z.0), format!("{:<3} %", z.1)]
                    });
                    headed(it, vec!["Hyphenation ~Zone", "  ~Left:", "  ~Right:"]);
                }
                // (6.2: `( ) Fixed:`, the height after it)
                '8' => {
                    if let Edit::Choice(_, f) = &it.edit {
                        it.edit = Edit::Choice(vec!["~Auto", "~Fixed:"], f.clone());
                    }
                }
                // (6.2: `1.0`, with a spinner)
                '3' => {
                    it.value = Rc::new(|wp| {
                        let s = fs(wp).spacing;
                        vec![if s % 10 == 0 { format!("{:.1}", s as f64 / 100.0) } else { format!("{:.2}", s as f64 / 100.0) }]
                    })
                }
                _ => {}
            }
        }
        let mut form = Form::new("Line Format", items);
        form.headings = true;
        form.spin = vec![('3', 0.1)];
        return crate::fmtbox62::ok_cancel(form);
    }
    Form::new("Format: Line", items)
}

/// An item of several values given a first line of its own, without a
/// value (`Form::headings`): `labels`, the heading first.
fn headed(it: &mut Item, labels: Vec<&'static str>) {
    let v = it.value.clone();
    it.value = Rc::new(move |wp| std::iter::once(String::new()).chain(v(wp)).collect());
    if let Edit::Fields(f) = &it.edit {
        let f = f.clone();
        it.edit = Edit::Fields(Rc::new(move |wp, v| f(wp, v.into_iter().skip(1).collect())));
    }
    it.labels = labels;
}

fn widow_item(key: char, label: &'static str) -> Item {
    item(key, label, |wp| vec![yn(fs(wp).widow)], Edit::YesNo(Rc::new(|wp, y| wp.ed().insert_format(Code::WidowOrphan(y)))))
}

/// 6.x, Shift-F8, 2 Margins: the four margins of the document in one box
/// (the same codes as Line 7 and Page 5 make).
pub fn format_margins() -> Box<dyn Screen> {
    let lr = |left: bool| {
        fields(move |wp: &mut Wp, v: Vec<String>| {
            let f = fs(wp);
            let Some(m) = parse_measure(&v[0]) else { return };
            let (l, r) = if left { (m, f.right) } else { (f.left, m) };
            if (l, r) != (f.left, f.right) {
                wp.ed().insert_format(Code::LRMargin { left: l, right: r });
            }
        })
    };
    let tb = |top: bool| {
        fields(move |wp: &mut Wp, v: Vec<String>| {
            let f = fs(wp);
            let Some(m) = parse_measure(&v[0]) else { return };
            let (t, b) = if top { (m, f.bottom) } else { (f.top, m) };
            if (t, b) != (f.top, f.bottom) {
                wp.ed().insert_format(Code::TBMargin { top: t, bottom: b });
            }
        })
    };
    let items = vec![
        item('1', "~Left Margin", |wp| vec![fmt_inches(fs(wp).left)], lr(true)),
        item('2', "~Right Margin", |wp| vec![fmt_inches(fs(wp).right)], lr(false)),
        item('3', "~Top Margin", |wp| vec![fmt_inches(fs(wp).top)], tb(true)),
        item('4', "~Bottom Margin", |wp| vec![fmt_inches(fs(wp).bottom)], tb(false)),
    ];
    let items: Vec<Item> = items.into_iter().chain(para_items(['5', '6', '7', '8'])).collect();
    // (6.2: a colon after each label)
    let items = if crate::dlg::on() {
        crate::menus::relabel(
            items,
            &[('1', "~Left Margin:"), ('2', "~Right Margin:"), ('3', "~Top Margin:"), ('4', "~Bottom Margin:"), ('5', "L~eft Margin Adjustment:"), ('6', "R~ight Margin Adjustment:"), ('7', "~First Line Indent:"), ('8', "~Paragraph Spacing:")],
        )
    } else {
        items
    };
    let mut form = Form::new("Margin Format", items);
    if crate::dlg::on() {
        // (6.2: Paragraph Spacing with a spinner)
        form.spin = vec![('8', 0.1)];
        return crate::fmtbox62::ok_cancel(form);
    }
    form
}

/// A paragraph format code: it stands at the start of the paragraph the
/// cursor is in (in place of the one of its kind that is there).
pub(crate) fn ins_para(wp: &mut Wp, f: Fmt) {
    let e = wp.ed();
    let els = &e.doc.els;
    let cur = e.cursor.min(els.len());
    let start = (0..cur).rev().find(|&i| matches!(els[i], El::Code(Code::HRt | Code::HPg | Code::Cell | Code::Row | Code::TblDef { .. } | Code::TblOff | Code::ColOn | Code::ColOff))).map_or(0, |i| i + 1);
    let lead = els[start..].iter().take_while(|x| crate::editor::is_invisible(x)).count();
    let old = (start..start + lead).find(|&i| matches!(&els[i], El::Code(Code::Fmt(x)) if x.same_kind(&f)));
    // (a new one after the paragraph codes there: they stand in the order they were set)
    let at = start + els[start..start + lead].iter().take_while(|x| matches!(x, El::Code(Code::Fmt(Fmt::ParaLeft(_) | Fmt::ParaRight(_) | Fmt::FirstIndent(_) | Fmt::ParaSpacing(_))))).count();
    e.snapshot();
    match old {
        Some(i) => e.doc.els[i] = El::Code(Code::Fmt(f)),
        None => {
            e.doc.els.insert(at, El::Code(Code::Fmt(f)));
            if cur >= at {
                e.cursor = cur + 1;
            }
        }
    }
    e.dirty();
}

/// Left Margin Adjustment, Right Margin Adjustment, First Line Indent and
/// Paragraph Spacing, on the four keys given.
fn para_items(keys: [char; 4]) -> Vec<Item> {
    let adj = |get: fn(&FmtState) -> i32, make: fn(i32) -> Fmt| {
        fields(move |wp: &mut Wp, v: Vec<String>| {
            let Some(m) = parse_signed(&v[0]) else { return };
            if m != get(&fx(wp)) && m.abs() <= 26400 {
                ins_para(wp, make(m));
            }
        })
    };
    vec![
        item(keys[0], "L~eft Margin Adjustment", |wp| vec![fmt_inches(fx(wp).par_left)], adj(|s| s.par_left, Fmt::ParaLeft)),
        item(keys[1], "R~ight Margin Adjustment", |wp| vec![fmt_inches(fx(wp).par_right)], adj(|s| s.par_right, Fmt::ParaRight)),
        item(keys[2], "~First Line Indent", |wp| vec![fmt_inches(fx(wp).first_indent)], adj(|s| s.first_indent, Fmt::FirstIndent)),
        item(
            keys[3],
            "~Paragraph Spacing",
            |wp| vec![hundredths(fx(wp).par_spacing)],
            fields(|wp, v| {
                if let Ok(x) = v[0].trim().replace(',', ".").parse::<f64>() {
                    let s = (x * 100.0).round() as i64;
                    if (50..=2000).contains(&s) && s as u32 != fx(wp).par_spacing {
                        ins_para(wp, Fmt::ParaSpacing(s as u32));
                    }
                }
            }),
        ),
    ]
}

/// A measure that may be negative (`-0.25"`).
fn parse_signed(s: &str) -> Option<i32> {
    let t = s.trim();
    match t.strip_prefix('-') {
        Some(r) => parse_measure(r).map(|v| -v),
        None => parse_measure(t),
    }
}

/// The paragraph margins as a screen of their own (5.1: Format, Line, P;
/// a double click on one of their codes).
pub fn para_margins() -> Box<dyn Screen> {
    if crate::dlg::on() {
        return format_margins();
    }
    Form::new("Format: Paragraph Margins", para_items(['1', '2', '3', '4']))
}

/// 6.x, Shift-F8, 5: headers, footers and watermarks in one box.
/// (fmtbox62.rs: the lists Headers, Footers, Watermarks as 6.2 has them)
pub fn format_header_footer() -> Box<dyn Screen> {
    crate::fmtbox62::hfw_box()
}

pub(crate) fn line_numbering(wp: &Wp) -> Box<dyn Screen> {
    let st = Rc::new(RefCell::new(fx(wp).ln_num.unwrap_or_default()));
    let s = st.clone();
    let get = move |f: fn(&LineNum) -> String| {
        let s = s.clone();
        move |_: &Wp| vec![f(&s.borrow())]
    };
    let set = |st: &Rc<RefCell<LineNum>>, f: fn(&mut LineNum, &str)| {
        let st = st.clone();
        fields(move |_, v| f(&mut st.borrow_mut(), &v[0]))
    };
    let s1 = st.clone();
    let s5 = st.clone();
    let items = vec![
        item('1', "~Count Blank Lines", get(|n| yn(n.count_blank)), Edit::YesNo(Rc::new(move |_, y| s1.borrow_mut().count_blank = y))),
        item('2', crate::dlg::by_ui("~Number Every n Lines, where n is", "Number ~Every n Lines, where n is"), get(|n| n.every.to_string()), set(&st, |n, v| n.every = v.trim().parse().unwrap_or(n.every).max(1))),
        item('3', "~Position of Number from Left Edge", get(|n| fmt_inches(n.pos)), set(&st, |n, v| n.pos = parse_measure(v).unwrap_or(n.pos).max(0))),
        item('4', "~Starting Number", get(|n| n.start.to_string()), set(&st, |n, v| n.start = v.trim().parse().unwrap_or(n.start))),
        item('5', "~Restart Numbering on Each Page", get(|n| yn(n.restart)), Edit::YesNo(Rc::new(move |_, y| s5.borrow_mut().restart = y))),
    ];
    let st2 = st.clone();
    // 6.x: 2 Starting Line Number, 4 Numbering Interval, 6 Position of
    // Number, 7 Restart Numbering on Each Page, 8 Count Blank Lines
    let form = if crate::dlg::on() {
        Form::new("Line Numbering Format", crate::menus::rekey(items, &[('4', '2'), ('2', '4'), ('3', '6'), ('5', '7'), ('1', '8')]))
    } else {
        Form::new("Format: Line Numbering", items)
    };
    FormOnClose::new(form, move |wp| {
        let n = st2.borrow().clone();
        ins(wp, Fmt::LnNum(Some(n)));
    })
}

// =================================================================== Page

/// Format, Page, Page Numbering, Insert Page Number (6.2: Ctrl-P): the
/// number of the page, in the Page Number Style, at the cursor.
pub fn insert_page_number(wp: &mut Wp) {
    let style = fx(wp).pgnum_style;
    wp.ed().insert_code(Code::Fmt(Fmt::InsertPgNum(style)));
    wp.after_edit();
}

/// Beside 3 Headers and 4 Footers of Format: Page, as 5.1 shows them: the
/// headers (`base` 0), footers (2) or watermarks (4) in force at the cursor, A before B,
/// "HA Every page, HB Even pages"; a discontinued one is not named.
pub(crate) fn headfoot_state(wp: &Wp, base: u8) -> String {
    let e = wp.ed_ref();
    let mut occ = [None, None];
    for x in e.doc.initial_codes.iter().chain(&e.doc.els[..e.cursor.min(e.doc.els.len())]) {
        if let El::Code(Code::HeadFoot { which, occ: o, .. }) = x {
            if (base..base + 2).contains(which) {
                occ[(which - base) as usize] = (*o != Occurrence::Discontinue).then_some(*o);
            }
        }
    }
    let names = match base {
        0 => ["HA", "HB"],
        2 => ["FA", "FB"],
        _ => ["WA", "WB"],
    };
    occ.iter().zip(names).filter_map(|(o, n)| o.map(|o| format!("{n} {}", o.name()))).collect::<Vec<_>>().join(", ")
}

/// An item of a Format menu that does nothing where it was opened, as in
/// 5.1: Headers and Footers (and Watermarks) of Format: Page in Initial
/// Codes, in a footnote or endnote, in a header or footer.
pub fn ignored_here(wp: &Wp, title: &str, key: char) -> bool {
    title == "Format: Page" && matches!(key, '3' | '4' | 'W') && crate::subedit::current(wp).is_some_and(|s| s.takes_no_headers())
}

pub fn format_page() -> Box<dyn Screen> {
    let items = vec![
        item(
            '1',
            "~Center Page (top to bottom)",
            |wp| {
                let e = wp.ed_ref();
                let li = e.layout.line_of(e.cursor);
                let pg = e.layout.lines[li].page;
                let on = e.layout.lines.iter().filter(|l| l.page == pg).any(|l| (l.start..l.end).any(|k| matches!(e.doc.els.get(k), Some(El::Code(Code::CenterPage)))));
                vec![yn(on)]
            },
            Edit::YesNo(Rc::new(|wp, y| {
                if y {
                    wp.ed().insert_format(Code::CenterPage)
                }
            })),
        ),
        item('2', crate::dlg::by_ui("F~orce Odd/Even Page", "~Force Odd/Even Page"), |_| vec![], Edit::Choice(vec!["Odd", "Even"], Rc::new(|wp, k| ins(wp, Fmt::Force { odd: k == 0 })))),
        item('3', "~Headers", |wp| vec![headfoot_state(wp, 0)], Edit::Sub(Rc::new(|_| crate::subedit::headfoot_menu(0)))),
        item('4', "~Footers", |wp| vec![headfoot_state(wp, 2)], Edit::Sub(Rc::new(|_| crate::subedit::headfoot_menu(2)))),
        item2(
            '5',
            vec!["~Margins - Top", "            Bottom"],
            |wp| {
                let f = fs(wp);
                vec![fmt_inches(f.top), fmt_inches(f.bottom)]
            },
            fields(|wp, v| {
                let f = fs(wp);
                let t = parse_measure(&v[0]).unwrap_or(f.top);
                let b = parse_measure(&v[1]).unwrap_or(f.bottom);
                if (t, b) != (f.top, f.bottom) {
                    wp.ed().insert_format(Code::TBMargin { top: t, bottom: b });
                }
            }),
        ),
        item('6', "Page ~Numbering", |_| vec![], Edit::Sub(Rc::new(|_| page_numbering()))),
        item2(
            '7',
            vec!["Paper ~Size", "      Type"],
            |wp| {
                let (w, h, ty) = cur_paper(wp);
                vec![format!("{} x {}", fmt_inches(w), fmt_inches(h)), ty]
            },
            Edit::Sub(Rc::new(|wp| Box::new(PaperList::new(wp)))),
        ),
        item('8', "S~uppress (this page only)", |_| vec![], Edit::Sub(Rc::new(|_| suppress_form()))),
        // not in 5.1: text printed behind the body text
        item('W', "~Watermarks", |wp| vec![headfoot_state(wp, 4)], Edit::Sub(Rc::new(|_| crate::subedit::headfoot_menu(4)))),
        // from 6.x: every page centred until it is switched off; the
        // room between headers, footers and the text
        item(
            'G',
            "Center Pa~ges",
            |wp| vec![yn(fx(wp).center_pages)],
            Edit::YesNo(Rc::new(|wp, y| {
                if y != fx(wp).center_pages {
                    ins(wp, Fmt::CenterPages(y))
                }
            })),
        ),
        item('T', "Header/Foo~ter Distance", |_| vec![], Edit::Sub(Rc::new(|_| hf_distance()))),
        item('E', "~Envelope", |_| vec![], Edit::Action(Rc::new(crate::envelope::menu))),
        item('B', "Page ~Borders", |_| vec![], Edit::Sub(Rc::new(|wp| crate::borders::form(wp, true)))),
        // from 6.x (pagex.rs)
        item(
            'V',
            "Subdi~vide Page (Columns x Rows)",
            |wp| {
                let (c, r) = fx(wp).subdiv.unwrap_or((1, 1));
                vec![format!("{c} x {r}")]
            },
            fields(|wp, v| {
                // "2 x 1", "2,1", "2 1"; one number alone is the columns
                let old = fx(wp).subdiv;
                let mut nums = v[0].split(|c: char| !c.is_ascii_digit()).filter_map(|x| x.parse::<u32>().ok());
                let Some(c) = nums.next() else { return };
                let (c, r) = (c.clamp(1, 32), nums.next().unwrap_or(1).clamp(1, 32));
                let new = ((c, r) != (1, 1)).then_some((c, r));
                if new != old {
                    crate::pagex::put_page_code(wp, Fmt::Subdivide(new));
                }
            }),
        ),
        item(
            'L',
            "Doub~le-sided Printing",
            |wp| vec![crate::pagex::DUPLEX[fx(wp).duplex.min(2) as usize].into()],
            Edit::Choice(crate::pagex::DUPLEX.to_vec(), Rc::new(|wp, k| crate::pagex::put_page_code(wp, Fmt::Duplex(k as u8)))),
        ),
        item('D', "~Delay Codes", |_| vec![], Edit::Action(Rc::new(crate::pagex::delay_menu))),
    ];
    // 6.x: 1 Page Numbering, 2 Center Page, 4 Paper Size/Type, 7 Envelope,
    // 9 Suppress, F Force Page, B Page Borders, 6 Subdivide Page,
    // 8 Double-sided Printing, D Delay Codes (3 and 5 are things this
    // program has elsewhere)
    if crate::dlg::on() {
        // 5 Labels: the label definitions of Paper Size/Type alone
        let mut items = items;
        items.push(item('A', "~Labels...", |_| vec![], Edit::Sub(Rc::new(|wp| Box::new(PaperList::labels(wp))))));
        // (Headers, Footers, Watermarks and the top and bottom margins are
        // in Format 5 and 2 of the 6.x box, as in 6.2: not here, so that
        // the box keeps 6.2's frames on a screen of 25 lines)
        let items: Vec<Item> = items.into_iter().filter(|it| !matches!(it.key, 'T' | '3' | '4' | '5' | 'W')).collect();
        let items = crate::menus::rekey(items, &[('A', '5'), ('G', '3'), ('6', '1'), ('1', '2'), ('7', '4'), ('E', '7'), ('8', '9'), ('2', 'F'), ('B', 'B'), ('V', '6'), ('L', '8'), ('D', 'D')]);
        // (the two Center choices stand in the frame Center Page (Top to Bottom))
        let items = crate::menus::relabel(
            items,
            &[
                ('1', "Page ~Numbering..."),
                ('2', "Center ~Current Page"),
                ('3', "Center Pa~ges"),
                ('4', "Paper ~Size/Type..."),
                ('7', "~Envelope..."),
                ('8', "D~ouble-sided Printing"),
                ('9', "S~uppress... (Page Numbering, Headers, etc.)"),
                ('D', "~Delay Codes..."),
                ('B', "Page ~Borders..."),
            ],
        );
        // (6.2 has D. Delay Codes before B. Page Borders)
        let mut items = items;
        if let (Some(b), Some(d)) = (items.iter().position(|it| it.key == 'B'), items.iter().position(|it| it.key == 'D')) {
            items.swap(b, d);
        }
        // (the values and controls of 6.2: fmtbox62.rs)
        for it in items.iter_mut() {
            match it.key {
                '1' => it.value = pos_item('1', "").value.clone(),
                '4' => {
                    it.labels = vec!["Paper ~Size/Type..."];
                    it.value = Rc::new(|wp| {
                        let (w, h, ty) = cur_paper(wp);
                        vec![format!("{} ({})", ty.trim_end_matches(" - Wide"), if w > h { "Landscape" } else { "Portrait" })]
                    });
                }
                'F' => crate::fmtbox62::force_item(it),
                '6' => crate::fmtbox62::subdivide_item(it),
                _ => {}
            }
        }
        crate::fmtbox62::center_items(&mut items);
        return crate::fmtbox62::ok_cancel(Form::new("Page Format", items));
    }
    Form::new("Format: Page", items)
}

fn cur_paper(wp: &Wp) -> (i32, i32, String) {
    match fx(wp).paper {
        Some(p) => {
            let ty = if p.landscape() { format!("{} - Wide", p.ty) } else { p.ty.clone() };
            (p.w, p.h, ty)
        }
        None => {
            let i = &wp.ed_ref().doc.init;
            (i.page_width, i.page_height, if i.page_width > i.page_height { "Standard - Wide".into() } else { "Standard".into() })
        }
    }
}

/// The four numbers of page numbering where the cursor is.
fn nums_at(wp: &Wp) -> (crate::fmt::NumState, u32) {
    let e = wp.ed_ref();
    let page_of = |k: usize| e.layout.lines[e.layout.line_of(k)].page;
    (crate::fmt::NumState::at(&e.doc, e.cursor, page_of), page_of(e.cursor))
}

/// What the Set box of one number holds until it is left.
#[derive(Default)]
struct SetNum {
    number: Option<String>,
    method: Option<NumMethod>,
    inc: bool,
    dec: bool,
    disp: bool,
}

/// Page Numbering, Page Number / Secondary Page Number / Chapter /
/// Volume: a new number, how it is written, one more or one less, and
/// the number shown in the text.
pub(crate) fn set_number(which: u8) -> Box<dyn Screen> {
    let st = Rc::new(RefCell::new(SetNum::default()));
    let (s1, s2, s3, s4, s5, s6) = (st.clone(), st.clone(), st.clone(), st.clone(), st.clone(), st.clone());
    let (g1, g2, g3, g4) = (st.clone(), st.clone(), st.clone(), st.clone());
    let items = vec![
        item(
            '1',
            "New ~Number",
            move |wp| {
                let (ns, page) = nums_at(wp);
                vec![g1.borrow().number.clone().unwrap_or_else(|| g1.borrow().method.unwrap_or(ns.meth[which as usize]).text(ns.num(which, page)))]
            },
            fields(move |_, v| s1.borrow_mut().number = Some(v[0].trim().to_string()).filter(|s| !s.is_empty())),
        ),
        item(
            '2',
            "Numbering ~Method",
            move |wp| vec![g2.borrow().method.unwrap_or(nums_at(wp).0.meth[which as usize]).name().to_string()],
            Edit::Choice(NumMethod::ALL.iter().map(|m| m.name()).collect(), Rc::new(move |_, k| s2.borrow_mut().method = Some(NumMethod::from_index(k)))),
        ),
        item('3', "~Increment Number", move |_| vec![yn(g3.borrow().inc)], Edit::YesNo(Rc::new(move |_, y| s3.borrow_mut().inc = y))),
        item('4', "~Decrement Number", move |_| vec![yn(g4.borrow().dec)], Edit::YesNo(Rc::new(move |_, y| s4.borrow_mut().dec = y))),
        item('5', "Dis~play in Document", move |_| vec![yn(s6.borrow().disp)], Edit::YesNo(Rc::new(move |_, y| s5.borrow_mut().disp = y))),
    ];
    // (6.2's letters: Dec~rement, ~Display)
    let items = if crate::dlg::on() { crate::menus::relabel(items, &[('4', "Dec~rement Number"), ('5', "~Display in Document")]) } else { items };
    let title = if crate::dlg::on() { format!("Set {}", NUM_NAME[which as usize]) } else { format!("Format: {}", NUM_NAME[which as usize]) };
    let mut form = Form::new(&title, items);
    // (the numbers of 6.x: 5.1 has no such screen, a key that is no choice
    // changes nothing)
    form.strays_kept = true;
    FormOnClose::new(form, move |wp| {
        let s = st.borrow();
        let (ns, _) = nums_at(wp);
        let cur = ns.meth[which as usize];
        let typed = s.number.as_deref().and_then(|t| NumMethod::parse(t, s.method.unwrap_or(cur)));
        // (a number typed in letters or roman numerals says the method too)
        let method = s.method.or(typed.map(|t| t.1).filter(|m| *m != NumMethod::Numbers)).unwrap_or(cur);
        match typed {
            Some((n, _)) if which == 0 => {
                let n = n.max(1);
                match method {
                    NumMethod::Numbers => wp.ed().insert_format(Code::PageNumber(n)),
                    NumMethod::LowerRoman => ins(wp, Fmt::PgNumRoman(n)),
                    m => {
                        wp.ed().insert_format(Code::PageNumber(n));
                        ins(wp, Fmt::PgNum { which, op: NumOp::Method(m) });
                    }
                }
            }
            Some((n, _)) => {
                ins(wp, Fmt::PgNum { which, op: NumOp::Set(n.max(1)) });
                if method != cur {
                    ins(wp, Fmt::PgNum { which, op: NumOp::Method(method) });
                }
            }
            None if method != cur => ins(wp, Fmt::PgNum { which, op: NumOp::Method(method) }),
            None => {}
        }
        if s.inc {
            wp.ed().insert_code(Code::Fmt(Fmt::PgNum { which, op: NumOp::Inc }));
        }
        if s.dec {
            wp.ed().insert_code(Code::Fmt(Fmt::PgNum { which, op: NumOp::Dec }));
        }
        if s.disp {
            wp.ed().insert_code(Code::Fmt(Fmt::PgNum { which, op: NumOp::Disp }));
        }
    })
}

/// The Page Number Format as typed (`^B`, `[page #]`, `[chpt #]` …).
fn set_format(wp: &mut Wp, typed: &str) {
    let s = crate::fmt::parse_format(typed);
    if !s.is_empty() && s != fx(wp).pgnum_style {
        ins(wp, Fmt::PgNumStyle(s));
    }
}

fn pos_item(key: char, label: &'static str) -> Item {
    item(
        key,
        label,
        |wp| {
            let e = wp.ed_ref();
            let mut p = 0;
            for el in e.doc.initial_codes.iter().chain(e.doc.els[..e.cursor.min(e.doc.els.len())].iter()) {
                if let El::Code(Code::PageNumberPos(x)) = el {
                    p = *x;
                }
            }
            vec![if p == 0 { if crate::dlg::on() { "None".into() } else { "No page numbering".into() } } else { crate::reveal::page_num_pos_name(p).into() }]
        },
        Edit::Sub(Rc::new(|_| Box::new(PagePos))),
    )
}

pub(crate) fn page_numbering() -> Box<dyn Screen> {
    let num = |key: char, label: &'static str, which: u8| {
        item(
            key,
            label,
            move |wp| {
                let (ns, page) = nums_at(wp);
                vec![ns.text(which, page)]
            },
            Edit::Sub(Rc::new(move |_| set_number(which))),
        )
    };
    // 6.x: 1 Page Number Position, 2 Page Number, 3 Secondary Page
    // Number, 4 Chapter, 5 Volume, 6 Page Number Format, 7 Insert
    // Formatted Page Number
    if crate::dlg::on() {
        let items = vec![
            pos_item('1', "Page Number ~Position..."),
            num('2', "Page ~Number...", 0),
            num('3', "~Secondary Page Number...", 1),
            num('4', "~Chapter...", 2),
            num('5', "~Volume...", 3),
            item('6', "Page Number ~Format", |wp| vec![crate::fmt::format_text(&fx(wp).pgnum_style)], fields(|wp, v| set_format(wp, &v[0]))),
            item('7', "~Insert Formatted Page Number", |_| vec![], Edit::Action(Rc::new(insert_page_number))),
        ];
        return Form::new("Page Numbering", items);
    }
    let items = vec![
        item(
            '1',
            "~New Page Number",
            |wp| {
                let (ns, page) = nums_at(wp);
                vec![ns.text(0, page)]
            },
            fields(|wp, v| {
                let s = v[0].trim();
                if let Ok(n) = s.parse::<u32>() {
                    wp.ed().insert_format(Code::PageNumber(n.max(1)));
                } else if let Some(n) = parse_roman(s) {
                    ins(wp, Fmt::PgNumRoman(n));
                }
            }),
        ),
        item('2', "Page Number ~Style", |wp| vec![caret_text(&fx(wp).pgnum_style)], fields(|wp, v| set_format(wp, &v[0]))),
        item('3', "~Insert Page Number", |_| vec![], Edit::Action(Rc::new(insert_page_number))),
        pos_item('4', "Page Number ~Position"),
        // from 6.x: letters and capital roman numerals, one more, one
        // less, the number in the text; three more numbers
        num('M', "Numbering ~Method and More", 0),
        num('E', "S~econdary Page Number", 1),
        num('C', "~Chapter Number", 2),
        num('V', "~Volume Number", 3),
    ];
    Form::new("Format: Page Numbering", items)
}

/// The room between a header and the text below it, the text and a
/// footer below it (6.x: Header/Footer/Watermark, Space Below Header,
/// Space Above Footer).
fn hf_items(keys: [char; 2]) -> Vec<Item> {
    let one = |key: char, label: &'static str, footer: bool| {
        item(
            key,
            label,
            move |wp| vec![fmt_inches(fx(wp).hf_sep[footer as usize])],
            fields(move |wp, v| {
                if let Some(d) = parse_measure(&v[0]).filter(|d| (0..=12000).contains(d) && *d != fx(wp).hf_sep[footer as usize]) {
                    ins(wp, Fmt::HfSep { footer, dist: d });
                }
            }),
        )
    };
    vec![one(keys[0], "Space ~Below Header", false), one(keys[1], "Space ~Above Footer", true)]
}

pub fn hf_distance() -> Box<dyn Screen> {
    Form::new(if crate::dlg::on() { "Header/Footer Distance" } else { "Format: Header/Footer Distance" }, hf_items(['1', '2']))
}

/// Format: Page Number Position — the picture of the nine positions.
struct PagePos;

impl Screen for PagePos {
    fn full_screen(&self) -> bool {
        true
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            Input::Char(c @ ('1'..='9' | 'n' | 'N')) => {
                let d = c.to_digit(10).unwrap_or(9) as u8;
                wp.ed().insert_format(Code::PageNumberPos(if d == 9 { 0 } else { d }));
                wp.after_edit();
                Outcome::Close
            }
            Input::Func(Func::Exit) => Outcome::CloseAll,
            Input::Char('0') | Input::Func(Func::Enter | Func::Cancel | Func::Esc) => Outcome::Close,
            // (5.1: Space goes back too)
            Input::Char(' ') if !crate::dlg::on() => Outcome::Close,
            _ => Outcome::Keep,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let st = wp.theme.normal;
        g.clear(st);
        let rows = [
            "Format: Page Number Position",
            "",
            "",
            "      Every Page               Alternating Pages",
            "     ┌───────────┐        ┌───────────┐ ┌───────────┐",
            "     │ 1   2   3 │        │ 4         │ │         4 │",
            "     │           │        │           │ │           │",
            "     │           │        │           │ │           │",
            "     │           │        │ Even      │ │       Odd │",
            "     │           │        │           │ │           │",
            "     │           │        │           │ │           │",
            "     │ 5   6   7 │        │ 8         │ │         8 │",
            "     └───────────┘        └───────────┘ └───────────┘",
            "",
            "",
        ];
        // (the numbers, the title and the captions bold, as 5.1 has them)
        let hi = wp.theme.bold;
        for (r, t) in rows.iter().enumerate() {
            g.text(0, r, t, st);
            for (c, ch) in t.chars().enumerate().filter(|x| x.1.is_ascii_digit()) {
                g.put(c, r, ch, hi);
            }
            for (c, ch) in t.chars().enumerate().filter(|x| x.1.is_ascii_alphabetic() || x.1 == ':') {
                g.put(c, r, ch, wp.strong());
            }
        }
        let c = g.text_key(5, 15, '9', st, hi);
        g.text_mn(c, 15, "~No Page Numbers", st, hi);
        for (d, c, r) in [('1', 7, 5), ('2', 11, 5), ('3', 15, 5), ('4', 27, 5), ('5', 7, 11), ('6', 11, 11), ('7', 15, 11), ('8', 27, 11), ('9', 5, 15)] {
            wp.hit(r, c, c + 1, crate::ui::HitAction::Input(Input::Char(d)));
        }
        g.text(0, 18, "Selection: ", wp.strong());
        g.text(11, 18, "0", wp.strong());
        g.cursor = Some((11, 18));
    }
}

pub(crate) fn suppress_form() -> Box<dyn Screen> {
    let bits = Rc::new(RefCell::new(0u8));
    let opt = |key: char, label: &'static str, mask: u8, bits: &Rc<RefCell<u8>>| {
        let b1 = bits.clone();
        let b2 = bits.clone();
        item(
            key,
            label,
            move |_| vec![yn(*b1.borrow() & mask == mask)],
            Edit::YesNo(Rc::new(move |_, y| {
                let mut b = b2.borrow_mut();
                if y {
                    *b |= mask
                } else {
                    *b &= !mask
                }
            })),
        )
    };
    let all = SUP_PGNUM | 4 | 8 | 0x10 | 0x20 | if crate::dlg::extras() { SUP_WM_A | SUP_WM_B } else { 0 };
    let items = vec![
        opt('1', "Suppress ~All Page Numbering, Headers and Footers", all, &bits),
        opt('2', "~Suppress Headers and Footers", 4 | 8 | 0x10 | 0x20, &bits),
        opt('3', "Print Page Number at ~Bottom Center", SUP_PG_BC, &bits),
        opt('4', "Suppress ~Page Numbering", SUP_PGNUM, &bits),
        // (the letters 5.1 marks, measured)
        opt('5', "Suppress ~Header A", 4, &bits),
        opt('6', "Suppress H~eader B", 8, &bits),
        opt('7', "Suppress ~Footer A", 0x10, &bits),
        opt('8', "Suppress F~ooter B", 0x20, &bits),
        // from 6.x
        opt('W', "Suppress ~Watermark A", SUP_WM_A, &bits),
        opt('M', "Suppress Water~mark B", SUP_WM_B, &bits),
    ];
    // 6.x: 1 Header A, 2 Header B, 3 Footer A, 4 Footer B, 7 Page
    // Numbering, 8 Print Page Number at Bottom Center (Suppress All is a
    // button there: a letter here)
    let (title, items) = if crate::dlg::on() {
        let items = crate::menus::rekey(items, &[('1', 'A'), ('2', 'H'), ('3', '8'), ('4', '7'), ('5', '1'), ('6', '2'), ('7', '3'), ('8', '4'), ('W', '5'), ('M', '6')]);
        let labels = [
            ('1', "Header A"),
            ('2', "Header B"),
            ('3', "Footer A"),
            ('4', "Footer B"),
            ('5', "~Watermark A"),
            ('6', "Water~mark B"),
            ('7', "~Page Numbering"),
            ('8', "Print Page ~Number at Bottom Center"),
            ('A', "Suppress ~All"),
            ('H', "Suppress ~Headers and Footers"),
        ];
        ("Suppress (This Page Only)", crate::menus::relabel(items, &labels))
    } else {
        ("Format: Suppress (this page only)", items)
    };
    let mut f = Form::new(title, items);
    f.value_col = 62;
    FormOnClose::new(f, move |wp| {
        let b = *bits.borrow();
        if b != 0 {
            wp.ed().insert_format(Code::Suppress(b));
        }
    })
}

// ------------------------------------------------------- Paper Size/Type

/// Format: Paper Size/Type — the list of paper definitions.
pub struct PaperList {
    sel: usize,
    /// 6.x interface, Page Format, Labels: the label definitions alone
    labels: bool,
    /// 6.x interface: the list (0), the choices, Close
    focus: crate::dlg::Focus,
}

#[path = "paper62.rs"]
mod paper62;

impl PaperList {
    pub fn new(wp: &Wp) -> PaperList {
        let defs = load_papers();
        let (w, h, _) = cur_paper(wp);
        let sel = defs.iter().position(|d| d.paper.w == w && d.paper.h == h).unwrap_or(0);
        PaperList { sel, labels: false, focus: crate::dlg::Focus::new(0) }
    }

    pub(crate) fn labels(wp: &Wp) -> PaperList {
        let defs = crate::labeldefs::all_defs();
        let cur = fx(wp).paper;
        let sel = defs.iter().filter(|d| d.paper.labels.is_some()).position(|d| Some(&d.paper) == cur.as_ref()).unwrap_or(0);
        PaperList { sel, labels: true, focus: crate::dlg::Focus::new(0) }
    }

    /// The definitions of the list (Labels: the user's, then the ready-made
    /// sheets, which start at `load_papers().len()`).
    fn list(&self) -> Vec<PaperDef> {
        if self.labels { crate::labeldefs::all_defs() } else { load_papers() }
    }

    /// The definitions the list shows, as indexes of all of them.
    fn shown(&self, defs: &[PaperDef]) -> Vec<usize> {
        (0..defs.len()).filter(|k| !self.labels || defs[*k].paper.labels.is_some()).collect()
    }
}

fn paper_line(d: &PaperDef) -> String {
    let size = format!("{} x {}", fmt_inches(d.paper.w), fmt_inches(d.paper.h));
    let lab = match &d.paper.labels {
        Some(l) => format!("{} x {}", l.cols, l.rows),
        None => String::new(),
    };
    let name: String = d.name.chars().take(30).collect();
    format!("{name:<31}{size:<18}{:<14}{lab}", d.paper.ty.chars().take(13).collect::<String>())
}

/// Insert the code for a paper definition.
pub fn select_paper(wp: &mut Wp, p: &Paper) {
    ins(wp, Fmt::Paper(p.clone()));
    // A paper set before any text is also the document's page size.
    let e = wp.ed();
    if !e.doc.els[..e.cursor.min(e.doc.els.len())].iter().any(|x| x.is_char()) && p.labels.is_none() {
        e.doc.init.page_width = p.w;
        e.doc.init.page_height = p.h;
    }
    e.relayout();
}

impl Screen for PaperList {
    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.sel = n.min(self.shown(&self.list()).len().saturating_sub(1));
        self.focus = crate::dlg::Focus::new(0);
        if double { self.input(wp, &Input::Char('1')) } else { Outcome::Keep }
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // (6.x: Tab and Enter on the place with the focus)
        if crate::dlg::on() {
            match self.focus62(i) {
                Some(None) => return Outcome::Keep,
                Some(Some(k)) => return self.input(wp, &k),
                None => {}
            }
        }
        // the 6.x interface numbers the choices its own way
        let key62;
        let i = if crate::dlg::on() {
            match paper62::key(i, self.labels) {
                Some(k) => {
                    key62 = k;
                    &key62
                }
                None => return Outcome::Keep,
            }
        } else {
            i
        };
        let mut defs = self.list();
        // (the ready-made label sheets come after the user's definitions)
        let nuser = if self.labels { load_papers().len() } else { defs.len() };
        let shown = self.shown(&defs);
        let n = shown.len();
        self.sel = self.sel.min(n.saturating_sub(1));
        let cur = shown.get(self.sel).copied();
        let labels = self.labels;
        match i {
            Input::Func(Func::Down) => self.sel = (self.sel + 1).min(n.saturating_sub(1)),
            Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
            Input::Char('1') | Input::Char('s') | Input::Char('S') | Input::Func(Func::Enter) => {
                if let Some(d) = cur.and_then(|k| defs.get(k)) {
                    let p = d.paper.clone();
                    select_paper(wp, &p);
                    wp.after_edit();
                }
                return Outcome::Close;
            }
            Input::Char('2') | Input::Char('a') | Input::Char('A') if labels => return Outcome::Push(paper_size_pick(wp, "Labels".into())),
            Input::Char('2') | Input::Char('a') | Input::Char('A') => {
                return Outcome::Push(paper_type_pick(Rc::new(|wp, ty: String| Some(paper_size_pick(wp, ty)))));
            }
            Input::Char('3') | Input::Char('c') | Input::Char('C') => {
                if let Some((k, d)) = cur.filter(|k| *k < nuser).and_then(|k| Some((k, defs.get(k).cloned()?))) {
                    defs.truncate(nuser);
                    defs.insert(k + 1, d);
                    save_papers(&defs);
                }
            }
            Input::Char('4') | Input::Char('d') | Input::Char('D') => {
                if cur.is_some_and(|k| k >= nuser) {
                    wp.flash("A built-in label sheet cannot be deleted; Edit makes a copy of it");
                } else if let Some(k) = cur.filter(|_| nuser > 1) {
                    return Outcome::Push(YesNo::new("Delete paper definition?", false, move |_wp, y| {
                        if y {
                            let mut v = load_papers();
                            if k < v.len() {
                                let gone = v.remove(k);
                                save_papers(&v);
                                crate::labeldefs::forget_handling(&gone.name);
                            }
                        }
                        None
                    }));
                }
            }
            Input::Char('5') | Input::Char('e') | Input::Char('E') => {
                if let Some(k) = cur {
                    // a ready-made sheet is not changed: the user's copy of it is
                    let k = if k >= nuser {
                        let mut v = load_papers();
                        v.push(defs[k].clone());
                        save_papers(&v);
                        self.sel = v.iter().filter(|d| d.paper.labels.is_some()).count().saturating_sub(1);
                        v.len() - 1
                    } else {
                        k
                    };
                    return Outcome::Push(if labels { paper62::label_edit(k) } else { paper_edit(k) });
                }
            }
            Input::Char(paper62::LABELS_OFF) => {
                paper62::labels_off(wp);
                return Outcome::Close;
            }
            Input::Char('n') | Input::Char('N') => {
                return Outcome::Push(Prompt::new("(Name Search)", "", move |wp, s| {
                    if let Some(s) = s {
                        let lc = s.to_lowercase();
                        if let Some(k) = defs.iter().position(|d| (!labels || d.paper.labels.is_some()) && d.name.to_lowercase().starts_with(&lc)) {
                            let p = defs[k].paper.clone();
                            select_paper(wp, &p);
                            wp.after_edit();
                            wp.close_menus();
                        }
                    }
                    None
                }));
            }
            Input::Func(Func::Exit) => return Outcome::CloseAll,
            Input::Char('0') | Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            // (5.1: Space goes back too; the 6.x keys never reach here as a Space)
            Input::Char(' ') if !crate::dlg::on() => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if crate::dlg::on() && g.rows >= 18 {
            return self.draw62(wp, g);
        }
        // definitions may have been edited in a sub-screen
        let defs = load_papers();
        let st = wp.theme.normal;
        g.clear(st);
        g.text(0, 0, "Format: Paper Size/Type", wp.strong());
        g.text(0, 2, "Paper type and Orientation     Paper Size        Type          Labels", wp.strong());
        let top = 3;
        let room = g.rows.saturating_sub(top + 2);
        let first = self.sel.saturating_sub(room.saturating_sub(1));
        for (r, (k, d)) in defs.iter().enumerate().skip(first).take(room).enumerate() {
            let s = paper_line(d);
            g.text(0, top + r, &s, if k == self.sel { wp.theme.block } else { st });
            wp.hit(top + r, 0, g.cols, crate::ui::HitAction::Select(k));
        }
        let c = g.text_menu(0, g.rows - 1, "1 ~Select; 2 ~Add; 3 ~Copy; 4 ~Delete; 5 ~Edit; N ~Name Search: ", st, wp.theme.bold);
        g.text(c, g.rows - 1, "1", wp.strong());
        g.cursor = Some((c, g.rows - 1));
    }
}

type TyNext = Rc<dyn Fn(&mut Wp, String) -> Next>;

/// A numbered full-screen pick list (Format: Paper Type / Paper Size).
struct PickList {
    title: String,
    rows: Vec<(char, String)>,
    on_pick: Rc<dyn Fn(&mut Wp, usize) -> Next>,
    /// 6.x interface: the row with the focus (None: Cancel has it)
    pick: Option<usize>,
}

impl PickList {
    /// The rows with `~` before their letter (5.1).
    fn letters(&self) -> Vec<String> {
        // (a size: the letter from its name, not from the measures behind it)
        let name = |t: &'_ str| t.find("  ").unwrap_or(t.len());
        let t: Vec<&str> = self.rows.iter().map(|r| &r.1[..name(&r.1)]).collect();
        crate::menus::choice_letters(&t).into_iter().zip(&self.rows).map(|(l, r)| l + &r.1[name(&r.1)..]).collect()
    }
}

impl Screen for PickList {
    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if crate::dlg::on() {
            if let Some(k) = self.focus62(i) {
                return k.map_or(Outcome::Keep, |k| self.input(wp, &k));
            }
        }
        match i {
            Input::Char(c) => {
                let lc = c.to_ascii_lowercase();
                if let Some(k) = self.rows.iter().position(|r| r.0 == lc).or_else(|| self.letters().iter().position(|l| !crate::dlg::on() && crate::dlg::mnemonic(l) == Some(lc))) {
                    let f = self.on_pick.clone();
                    return match f(wp, k) {
                        Some(n) => Outcome::Replace(n),
                        None => Outcome::Close,
                    };
                }
                // (5.1: Space goes back too)
                if lc == '0' || (lc == ' ' && !crate::dlg::on()) {
                    return Outcome::Close;
                }
                Outcome::Keep
            }
            Input::Func(Func::Exit) => Outcome::CloseAll,
            Input::Func(Func::Cancel | Func::Esc | Func::Enter) => Outcome::Close,
            _ => Outcome::Keep,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if crate::dlg::on() {
            return self.draw62(wp, g);
        }
        let st = wp.theme.normal;
        g.clear(st);
        g.text(0, 0, &self.title, wp.strong());
        let letters = self.letters();
        for (k, (key, _)) in self.rows.iter().enumerate() {
            let r = 2 + 2 * k;
            if r + 2 >= g.rows {
                break;
            }
            let c = g.text_key(5, r, key.to_ascii_uppercase(), st, wp.theme.bold);
            g.text_mn(c, r, &letters[k], st, wp.theme.bold);
            wp.hit(r, 5, 60, crate::ui::HitAction::Input(Input::Char(*key)));
        }
        let c = g.text(0, g.rows - 1, "Selection: ", wp.strong());
        g.text(c, g.rows - 1, "0", wp.strong());
        g.cursor = Some((c, g.rows - 1));
    }
}

const PAPER_TYPES: [&str; 9] = ["Standard", "Bond", "Letterhead", "Labels", "Envelope", "Transparency", "Cardstock", "[ALL OTHERS]", "Other"];

/// The types with the letters 5.1 has for them where they are not the
/// first ones (measured).
fn paper_types() -> [&'static str; 9] {
    let mut t = PAPER_TYPES;
    if !crate::dlg::on() {
        (t[2], t[7]) = ("Letter~head", "[~ALL OTHERS]");
    }
    t
}

fn paper_type_pick(then: TyNext) -> Box<dyn Screen> {
    let rows = paper_types().iter().enumerate().map(|(k, t)| ((b'1' + k as u8) as char, t.to_string())).collect();
    Box::new(PickList {
        title: "Format: Paper Type".into(),
        rows,
        pick: None,
        on_pick: Rc::new(move |wp, k| {
            let then = then.clone();
            if k == 8 {
                return Some(Prompt::new("Other form type: ", "", move |wp, s| {
                    let s = s.filter(|s| !s.trim().is_empty())?;
                    then(wp, s.trim().to_string())
                }) as Box<dyn Screen>);
            }
            then(wp, PAPER_TYPES[k].to_string())
        }),
    })
}

const SIZES: [(&str, f64, f64, bool); 9] = [
    ("Standard                  (8.5\" x 11\")", 8.5, 11.0, false),
    ("Standard Landscape        (11\" x 8.5\")", 11.0, 8.5, false),
    ("Legal                     (8.5\" x 14\")", 8.5, 14.0, false),
    ("Legal Landscape           (14\" x 8.5\")", 14.0, 8.5, false),
    ("Envelope                  (9.5\" x 4\")", 9.5, 4.0, false),
    ("Half Sheet                (5.5\" x 8.5\")", 5.5, 8.5, false),
    ("US Government             (8\" x 11\")", 8.0, 11.0, false),
    ("A4                        (210mm x 297mm)", 210.0, 297.0, true),
    ("A4 Landscape              (297mm x 210mm)", 297.0, 210.0, true),
];

fn paper_size_pick(_wp: &mut Wp, ty: String) -> Box<dyn Screen> {
    let mut rows: Vec<(char, String)> = SIZES.iter().enumerate().map(|(k, s)| ((b'1' + k as u8) as char, s.0.to_string())).collect();
    rows.push(('o', "Other".into()));
    Box::new(PickList {
        title: "Format: Paper Size                 Width  Height".into(),
        rows,
        pick: None,
        on_pick: Rc::new(move |wp, k| {
            let ty = ty.clone();
            let add = move |wp: &mut Wp, w: i32, h: i32| -> Next {
                let mut v = load_papers();
                let name = format!("{ty}{}", if w > h { " Landscape" } else { "" });
                let labels = (ty == "Labels").then(Labels::default);
                v.push(PaperDef { name, paper: Paper { w, h, ty: ty.clone(), labels } });
                save_papers(&v);
                let _ = wp;
                Some(paper_edit(v.len() - 1))
            };
            if k == 9 {
                return Some(Prompt::new("Width: ", "8.5\"", move |_wp, s| {
                    let w = s.and_then(|s| parse_measure(&s)).filter(|w| *w > 0)?;
                    Some(Prompt::new("Height: ", "11\"", move |wp, s| {
                        let h = s.and_then(|s| parse_measure(&s)).filter(|h| *h > 0)?;
                        add(wp, w, h)
                    }) as Box<dyn Screen>)
                }) as Box<dyn Screen>);
            }
            let (_, a, b, metric) = SIZES[k];
            let (w, h) = if metric { (mm(a), mm(b)) } else { ((a * 1200.0) as i32, (b * 1200.0) as i32) };
            add(wp, w, h)
        }),
    })
}

/// Format: Edit Paper Definition for list entry `k`.
fn paper_edit(k: usize) -> Box<dyn Screen> {
    let v = load_papers();
    let def = Rc::new(RefCell::new(v.get(k).cloned().unwrap_or_else(|| default_papers().remove(0))));
    let d1 = def.clone();
    let d2 = def.clone();
    let d3 = def.clone();
    let d4 = def.clone();
    let d5 = def.clone();
    let d6 = def.clone();
    let d7 = def.clone();
    let old_name = def.borrow().name.clone();
    let feed = Rc::new(RefCell::new(crate::labeldefs::handling(&old_name)));
    let [prompt_it, loc_it] = feed_items(&feed);
    let mut items = vec![
        item(
            '1',
            "Paper ~Size",
            move |_| {
                let d = d1.borrow();
                vec![format!("{} x {}", fmt_inches(d.paper.w), fmt_inches(d.paper.h))]
            },
            fields(move |_, v| {
                let mut d = d2.borrow_mut();
                let s = v[0].to_lowercase();
                if let Some((a, b)) = s.split_once('x') {
                    if let (Some(w), Some(h)) = (parse_measure(a), parse_measure(b)) {
                        if w > 0 && h > 0 {
                            d.paper.w = w;
                            d.paper.h = h;
                        }
                    }
                }
            }),
        ),
        item(
            '2',
            "Paper ~Type",
            move |_| vec![d3.borrow().paper.ty.clone()],
            Edit::Choice(
                paper_types()[..8].to_vec(),
                Rc::new(move |_, k| {
                    d4.borrow_mut().paper.ty = PAPER_TYPES[k].into();
                }),
            ),
        ),
        item(
            '8',
            crate::dlg::by_ui("L~abels", "~Labels"),
            move |_| vec![yn(d5.borrow().paper.labels.is_some())],
            Edit::Sub(Rc::new(move |_| {
                let d = d6.clone();
                let has = d.borrow().paper.labels.is_some();
                YesNo::new("Labels?", has, move |_, y| {
                    if !y {
                        d.borrow_mut().paper.labels = None;
                        return None;
                    }
                    Some(labels_form(d.clone()))
                })
            })),
        ),
        item(
            'N',
            "~Name",
            {
                let d = def.clone();
                move |_| vec![d.borrow().name.clone()]
            },
            fields(move |_, v| {
                if !v[0].trim().is_empty() {
                    d7.borrow_mut().name = v[0].trim().to_string();
                }
            }),
        ),
    ];
    // 5.1's own numbers: 4 Prompt to Load, 5 Location
    items.insert(2, prompt_it);
    items.insert(3, loc_it);
    // 6.x: 1 Paper Name, 2 Paper Type, 3 Paper Size, 4 Paper Location,
    // 5 Prompt to Load (6 and 7 are for a printer)
    let form = if crate::dlg::on() {
        let items = crate::menus::rekey(items, &[('N', '1'), ('2', '2'), ('1', '3'), ('5', '4'), ('4', '5'), ('8', 'L')]);
        Form::new("Edit Paper Size/Type", crate::menus::relabel(items, &[('1', "Paper ~Name"), ('4', "Paper L~ocation")]))
    } else {
        Form::new("Format: Edit Paper Definition", items)
    };
    FormOnClose::new(form, move |_| {
        let mut v = load_papers();
        let d = def.borrow().clone();
        let name = d.name.clone();
        if k < v.len() {
            v[k] = d;
        } else {
            v.push(d);
        }
        save_papers(&v);
        crate::labeldefs::keep_handling(&old_name, &name, *feed.borrow());
    })
}

/// Prompt to Load (5.1: 4) and Location (5.1: 5) of a paper definition.
fn feed_items(feed: &Rc<RefCell<crate::labeldefs::Handling>>) -> [Item; 2] {
    let (a, b, c) = (feed.clone(), feed.clone(), feed.clone());
    [
        item('4', crate::dlg::by_ui("P~rompt to Load", "~Prompt to Load"), move |_| vec![yn(a.borrow().prompt)], Edit::YesNo(Rc::new(move |_, y| b.borrow_mut().prompt = y))),
        item('5', crate::dlg::by_ui("~Location", "L~ocation"), move |_| vec![c.borrow().location_text()], Edit::Sub(Rc::new({
            let f = feed.clone();
            move |_| location_pick(f.clone())
        }))),
    ]
}

/// Location: 1 Continuous, 2 Bin Number (then which bin), 3 Manual.
fn location_pick(feed: Rc<RefCell<crate::labeldefs::Handling>>) -> Box<dyn Screen> {
    let rows = crate::labeldefs::LOCATIONS.iter().enumerate().map(|(k, t)| ((b'1' + k as u8) as char, t.to_string())).collect();
    Box::new(PickList {
        title: "Format: Location".into(),
        rows,
        pick: None,
        on_pick: Rc::new(move |_, k| {
            if k == 1 {
                let f = feed.clone();
                let bin = f.borrow().bin.max(1);
                return Some(Prompt::new("Bin number: ", &bin.to_string(), move |_, s| {
                    let n = s.and_then(|s| s.trim().parse::<u8>().ok()).filter(|n| *n > 0)?;
                    let mut h = f.borrow_mut();
                    (h.location, h.bin) = (1, n);
                    None
                }) as Box<dyn Screen>);
            }
            feed.borrow_mut().location = k as u8;
            None
        }),
    })
}

/// Printer Info of a label definition (6.x): Location and Prompt to Load
/// (kept when it closes, also when F7 leaves the menus from here).
fn printer_info(feed: &Rc<RefCell<crate::labeldefs::Handling>>, def: &Rc<RefCell<PaperDef>>) -> Box<dyn Screen> {
    let [p, l] = feed_items(feed);
    let items = crate::menus::rekey(vec![p, l], &[('5', '1'), ('4', '2')]);
    let (f, d) = (feed.clone(), def.clone());
    FormOnClose::new(Form::new("Labels Printer Info", crate::menus::relabel(items, &[('1', "~Location")])), move |_| {
        crate::labeldefs::set_handling(&d.borrow().name, *f.borrow());
    })
}

fn labels_form(def: Rc<RefCell<PaperDef>>) -> Box<dyn Screen> {
    labels_form_with(def, vec![])
}

/// The label form; `extra`: items of the 6.x box with their own keys
/// (1 Label Description, 2 Label Paper Size, I Printer Info).
fn labels_form_with(def: Rc<RefCell<PaperDef>>, extra: Vec<Item>) -> Box<dyn Screen> {
    let lab = Rc::new(RefCell::new(def.borrow().paper.labels.clone().unwrap_or_default()));
    type G = fn(&Labels) -> Vec<String>;
    type S = fn(&mut Labels, &[String]);
    let mk = |key: char, labels: Vec<&'static str>, g: G, s: S, lab: &Rc<RefCell<Labels>>| {
        let a = lab.clone();
        let b = lab.clone();
        item2(key, labels, move |_| g(&a.borrow()), fields(move |_, v| s(&mut b.borrow_mut(), &v)))
    };
    let m = |v: &[String], i: usize, d: i32| v.get(i).and_then(|s| parse_measure(s)).unwrap_or(d);
    let _ = m;
    let items = vec![
        mk(
            '1',
            vec!["Label ~Size", "               Width", "               Height"],
            |l| vec![String::new(), fmt_inches(l.w), fmt_inches(l.h)],
            |l, v| {
                l.w = v.get(1).and_then(|s| parse_measure(s)).unwrap_or(l.w).max(120);
                l.h = v.get(2).and_then(|s| parse_measure(s)).unwrap_or(l.h).max(120);
            },
            &lab,
        ),
        mk(
            '2',
            vec!["~Number of Labels", "               Columns", "               Rows"],
            |l| vec![String::new(), l.cols.to_string(), l.rows.to_string()],
            |l, v| {
                l.cols = v.get(1).and_then(|s| s.trim().parse().ok()).unwrap_or(l.cols).max(1);
                l.rows = v.get(2).and_then(|s| s.trim().parse().ok()).unwrap_or(l.rows).max(1);
            },
            &lab,
        ),
        mk(
            '3',
            vec![crate::dlg::by_ui("Top Left ~Corner", "~Top Left Corner"), "               Top", "               Left"],
            |l| vec![String::new(), fmt_inches(l.top), fmt_inches(l.left)],
            |l, v| {
                l.top = v.get(1).and_then(|s| parse_measure(s)).unwrap_or(l.top);
                l.left = v.get(2).and_then(|s| parse_measure(s)).unwrap_or(l.left);
            },
            &lab,
        ),
        mk(
            '4',
            vec!["~Distance Between Labels", "               Column", "               Row"],
            |l| vec![String::new(), fmt_inches(l.gap_col), fmt_inches(l.gap_row)],
            |l, v| {
                l.gap_col = v.get(1).and_then(|s| parse_measure(s)).unwrap_or(l.gap_col);
                l.gap_row = v.get(2).and_then(|s| parse_measure(s)).unwrap_or(l.gap_row);
            },
            &lab,
        ),
        mk(
            '5',
            vec!["Label ~Margins", "               Left", "               Right", "               Top", "               Bottom"],
            |l| vec![String::new(), fmt_inches(l.ml), fmt_inches(l.mr), fmt_inches(l.mt), fmt_inches(l.mb)],
            |l, v| {
                l.ml = v.get(1).and_then(|s| parse_measure(s)).unwrap_or(l.ml);
                l.mr = v.get(2).and_then(|s| parse_measure(s)).unwrap_or(l.mr);
                l.mt = v.get(3).and_then(|s| parse_measure(s)).unwrap_or(l.mt);
                l.mb = v.get(4).and_then(|s| parse_measure(s)).unwrap_or(l.mb);
            },
            &lab,
        ),
    ];
    // 6.x: 3 Label Size, 4 Number of Labels, 5 Top Left Corner, 6 Distance
    // Between Labels, 7 Label Margins (1 and 2, the description and the
    // paper, come in `extra` when the list of labels edits a definition)
    let form = if crate::dlg::on() {
        let mut items = crate::menus::rekey(items, &[('1', '3'), ('2', '4'), ('3', '5'), ('4', '6'), ('5', '7')]);
        items.extend(extra);
        items.sort_by_key(|it| (!it.key.is_ascii_digit(), it.key));
        Form::new("Edit Label", items)
    } else {
        Form::new("Format: Labels", items)
    };
    FormOnClose::new(form, move |_| {
        let mut d = def.borrow_mut();
        d.paper.labels = Some(lab.borrow().clone());
        d.paper.ty = "Labels".into();
    })
}

// =============================================================== Document

pub fn format_document() -> Box<dyn Screen> {
    let items = vec![
        item2(
            '1',
            vec!["~Display Pitch - Automatic", "                Width"],
            |wp| {
                let o = &wp.ed_ref().doc.opts;
                vec![yn(o.pitch_auto), fmt_inches(o.pitch)]
            },
            fields(|wp, v| {
                let e = wp.ed();
                e.doc.opts.pitch_auto = is_yes(&v[0]);
                if let Some(p) = parse_measure(&v[1]).filter(|p| *p > 0) {
                    e.doc.opts.pitch = p;
                }
                e.modified = true;
            }),
        ),
        item('2', "Initial ~Codes", |_| vec![], Edit::Sub(Rc::new(|wp| crate::subedit::as_screen(wp, crate::subedit::edit_initial_codes)))),
        item(
            '3',
            "Initial Base ~Font",
            |wp| {
                let f = &wp.ed_ref().doc.init.font;
                vec![format!("{} {}pt", f.name, f.size_cpt as f64 / 100.0)]
            },
            Edit::Sub(Rc::new(|wp| {
                // 6.2: for the document or for all new documents
                if crate::dlg::on() {
                    return crate::fontsetup::initial_font(wp);
                }
                let cur = wp.ed_ref().doc.init.font.clone();
                let mut l = crate::fonts::FontList::new(cur);
                l.set_initial = true;
                Box::new(l)
            })),
        ),
        item(
            '4',
            "~Redline Method",
            |wp| vec![wp.ed_ref().doc.opts.redline_name().into()],
            Edit::Choice(
                // (Right is from 6.x)
                if crate::dlg::extras() { vec!["Printer Dependent", "Left", "Alternating", "Right"] } else { vec!["Printer Dependent", "Left", "Alternating"] },
                Rc::new(|wp, k| {
                    let e = wp.ed();
                    e.doc.opts.redline = k as u8;
                    e.modified = true;
                    // 5.1 asks for the character of a margin method (6.x
                    // has a field of its own for it)
                    if k > 0 && !crate::dlg::on() {
                        let cur = e.doc.opts.redline_char.to_string();
                        wp.push(Prompt::new("Redline character: ", &cur, |wp, s| {
                            if let Some(s) = s {
                                set_redline_char(wp, &s);
                            }
                            None
                        }));
                    }
                }),
            ),
        ),
        item('5', "~Summary", |_| vec![], Edit::Sub(Rc::new(|wp| crate::summary62::open(wp)))),
    ];
    // 6.x: 1 Document Initial Codes, 2 Initial Codes Setup (5.1 has it in
    // Setup, Initial Settings), 3 Initial Font, 4 Summary, 5 Redline
    // Method, 7 Display Pitch, 8 Baseline Placement (5.1: Other, Printer
    // Functions)
    if crate::dlg::on() {
        let mut items = items;
        items.push(item(
            'x',
            "Initial Codes Se~tup...",
            |wp| vec![format!("{} code(s)", wp.settings.initial_code_els().len())],
            Edit::Sub(Rc::new(|wp| crate::subedit::as_screen(wp, crate::setup::edit_initial_codes))),
        ));
        items.push(baseline_item('y'));
        items.push(item('r', "Red~line Character:", |wp| vec![wp.ed_ref().doc.opts.redline_char.to_string()], fields(|wp, v| set_redline_char(wp, &v[0]))));
        let items = crate::menus::rekey(items, &[('2', '1'), ('x', '2'), ('3', '3'), ('5', '4'), ('4', '5'), ('r', '6'), ('1', '7'), ('y', '8')]);
        let items = crate::menus::relabel(
            items,
            &[('1', "Document Initial ~Codes..."), ('3', "Initial ~Font..."), ('4', "~Summary..."), ('7', "~Display Pitch - Automatic")],
        );
        // (5 Redline Method: a drop-down with the four methods of 6.2)
        let mut items = items;
        for it in items.iter_mut() {
            match it.key {
                '5' => {
                    it.value = Rc::new(|wp| vec![crate::fmtbox62::dropdown(wp.ed_ref().doc.opts.redline_name(), 18)]);
                    if let Edit::Choice(_, f) = &it.edit {
                        it.edit = Edit::Choice(vec!["~Printer Dependent", "~Left", "~Alternating", "~Right"], f.clone());
                    }
                }
                // (6.2 shows no value after these two)
                '2' | '3' => it.value = Rc::new(|_| vec![]),
                // (7 Display Pitch: the width typed, Automatic and Manual
                // as radio buttons under it, P)
                '7' => {
                    it.labels = vec!["~Display Pitch:"];
                    it.value = Rc::new(|wp| vec![fmt_inches(wp.ed_ref().doc.opts.pitch)]);
                    it.edit = fields(|wp, v| {
                        if let Some(p) = parse_measure(&v[0]).filter(|p| *p > 0) {
                            let e = wp.ed();
                            if e.doc.opts.pitch != p {
                                e.doc.opts.pitch = p;
                                e.modified = true;
                            }
                        }
                    });
                }
                '8' => it.labels = vec!["~Baseline Placement for Typesetters", "(First Baseline at Top Margin)"],
                _ => {}
            }
        }
        items.push(item(
            'P',
            "Pitch",
            |wp| vec![(if wp.ed_ref().doc.opts.pitch_auto { "Automatic" } else { "Manual" }).into()],
            Edit::Choice(
                vec!["~Automatic", "~Manual"],
                Rc::new(|wp, k| {
                    let e = wp.ed();
                    if e.doc.opts.pitch_auto != (k == 0) {
                        e.doc.opts.pitch_auto = k == 0;
                        e.modified = true;
                    }
                }),
            ),
        ));
        return crate::fmtbox62::ok_cancel(Form::new("Document Format", items));
    }
    // (5.1: the values at column 35, Width under Display Pitch at 25)
    let mut f = Form::new("Format: Document", items);
    f.value_col = 35;
    f
}

/// The redline character typed (its first character; none: the bar).
fn set_redline_char(wp: &mut Wp, s: &str) {
    let c = s.trim().chars().next().unwrap_or('|');
    let e = wp.ed();
    if e.doc.opts.redline_char != c {
        e.doc.opts.redline_char = c;
        e.modified = true;
    }
}

// ================================================================== Other

pub fn format_other() -> Box<dyn Screen> {
    let items = vec![
        item('1', "~Advance", |_| vec![], Edit::Sub(Rc::new(|_| advance_menu()))),
        item(
            '2',
            "~Conditional End of Page",
            |_| vec![],
            Edit::Sub(Rc::new(|_| {
                Prompt::new("Number of Lines to Keep Together: ", "", |wp, s| {
                    if let Some(n) = s.and_then(|s| s.trim().parse::<u32>().ok()).filter(|n| *n > 0) {
                        wp.ed().insert_code(Code::Fmt(Fmt::CndlEop(n)));
                        wp.after_edit();
                    }
                    None
                })
            })),
        ),
        item2(
            '3',
            vec!["~Decimal/Align Character", "    Thousands' Separator"],
            |wp| {
                let s = fx(wp);
                vec![s.dec.to_string(), s.thou.to_string()]
            },
            fields(|wp, v| set_dec_align(wp, v[0].trim().chars().next(), v[1].chars().next())),
        ),
        item(
            '4',
            "~Language",
            |wp| vec![fx(wp).lang],
            fields(|wp, v| {
                let l: String = v[0].trim().chars().filter(|c| c.is_ascii_alphabetic()).take(2).collect::<String>().to_ascii_uppercase();
                if l.len() == 2 && l != fx(wp).lang {
                    ins(wp, Fmt::Lang(l));
                }
            }),
        ),
        item('5', "~Overstrike", |_| vec![], Edit::Sub(Rc::new(|_| overstrike_menu()))),
        item('6', "~Printer Functions", |_| vec![], Edit::Sub(Rc::new(|_| printer_functions()))),
        item2(
            '7',
            vec!["~Underline - Spaces", "            Tabs"],
            |wp| {
                let u = fx(wp).undrln;
                vec![yn(u.0), yn(u.1)]
            },
            fields(|wp, v| {
                let u = fx(wp).undrln;
                let n = (is_yes(&v[0]), is_yes(&v[1]));
                if n != u {
                    ins(wp, Fmt::Undrln { spaces: n.0, tabs: n.1 });
                }
            }),
        ),
        item('8', "~Border Options", |_| vec![], Edit::Sub(Rc::new(|wp| border_options(wp)))),
        // not in 5.1: ends a [Center], [Flsh Rgt] or tab alignment here
        item(
            'E',
            "~End Centering/Alignment",
            |_| vec![],
            Edit::Action(Rc::new(|wp| {
                wp.ed().insert_code(Code::Fmt(Fmt::EndCenter));
                wp.after_edit();
            })),
        ),
        // not in 5.1 (6.x has it in Character Format)
        dot_leader_item('T', "Do~t Leader Character"),
        // not in 5.1: a POSTNET bar code at the cursor (barcode.rs)
        item('R', "Ba~r Code", |_| vec![], Edit::Sub(Rc::new(|wp| crate::barcode::prompt(wp, None)))),
        // not in 5.1: counters and the name of the file (counters.rs)
        item('N', "Cou~nters", |_| vec![], Edit::Sub(Rc::new(|wp| crate::counters::screen(wp)))),
        item('F', "Insert ~Filename", |_| vec![], Edit::Sub(Rc::new(|_| crate::counters::filename_menu()))),
    ];
    // 6.x: 2 Conditional End of Page, 3 Widow/Orphan Protect, 5 Insert
    // Filename, 6 Advance, 7 Language, 8 Bar Code, 9 Printer Functions;
    // Decimal/Align Character, Overstrike and Counters are in Character
    // Format there, and what 6.x has in other places keeps a letter
    if crate::dlg::on() {
        let mut items: Vec<Item> = items.into_iter().filter(|it| it.key != '3' && it.key != '5' && it.key != 'T' && it.key != 'N').collect();
        items.push(widow_item('x', "~Widow/Orphan Protect"));
        // (Border Options, not in 6.2's box: O, as B is Block Protect)
        let items = crate::menus::rekey(items, &[('2', '2'), ('x', '3'), ('E', '4'), ('F', '5'), ('1', '6'), ('4', '7'), ('R', '8'), ('6', '9'), ('8', 'O')]);
        let items = crate::menus::relabel(items, &[('5', "Insert ~Filename..."), ('6', "~Advance..."), ('7', "~Language..."), ('8', "Ba~r Code..."), ('9', "~Printer Functions..."), ('O', "Border ~Options")]);
        // (6.2: 1 Block Protect, 2 and 4 check boxes, Language by its name
        // and chosen from a list)
        let mut items: Vec<Item> = items;
        for it in items.iter_mut() {
            match it.key {
                '2' => {
                    it.labels = vec!["~Conditional End of Page", "Number of Lines to Keep Together:"];
                    it.value = Rc::new(|wp| match code_before(wp, |f| matches!(f, Fmt::CndlEop(_))).and_then(|i| fmt_at(wp, i)) {
                        Some(Fmt::CndlEop(n)) => vec!["Yes".into(), n.to_string()],
                        _ => vec!["No".into(), "0".into()],
                    });
                    it.edit = fields(|wp, v| {
                        let n = v.get(1).and_then(|s| s.trim().parse::<u32>().ok());
                        let Some(n) = n else { return };
                        let at = code_before(wp, |f| matches!(f, Fmt::CndlEop(_)));
                        if at.and_then(|i| fmt_at(wp, i)) == Some(Fmt::CndlEop(n)) || (n == 0 && at.is_none()) {
                            return;
                        }
                        if let Some(i) = at {
                            remove_el(wp, i);
                        }
                        if n > 0 {
                            wp.ed().insert_code(Code::Fmt(Fmt::CndlEop(n)));
                        }
                    });
                }
                '4' => {
                    it.labels = vec!["~End Centering/Alignment"];
                    it.value = Rc::new(|wp| vec![yn(code_before(wp, |f| *f == Fmt::EndCenter).is_some())]);
                    it.edit = Edit::YesNo(Rc::new(|wp, y| match code_before(wp, |f| *f == Fmt::EndCenter) {
                        Some(i) if !y => remove_el(wp, i),
                        None if y => wp.ed().insert_code(Code::Fmt(Fmt::EndCenter)),
                        _ => {}
                    }));
                }
                '7' => {
                    it.value = Rc::new(|wp| vec![lang_name62(&fx(wp).lang)]);
                    it.edit = Edit::Sub(Rc::new(|wp| {
                        let langs = crate::spell::langs();
                        let cur = fx(wp).lang;
                        let names: Vec<String> = langs.iter().map(|l| format!("{:<30}{}", lang_name62(l.code), l.code)).collect();
                        let at = langs.iter().position(|l| l.code == cur).unwrap_or(0);
                        crate::linefill_ui::list_screen(
                            "Select Language",
                            names,
                            at,
                            Rc::new(|wp, k| {
                                if let Some(l) = crate::spell::langs().get(k) {
                                    if l.code != fx(wp).lang {
                                        ins(wp, Fmt::Lang(l.code.into()));
                                    }
                                }
                            }),
                        )
                    }));
                }
                _ => {}
            }
        }
        items.push(item(
            '1',
            "~Block Protect",
            |wp| vec![yn(protected_at(wp).is_some())],
            Edit::YesNo(Rc::new(|wp, y| {
                if !y {
                    if let Some((a, b)) = protected_at(wp) {
                        remove_el(wp, b);
                        remove_el(wp, a);
                    }
                    return;
                }
                match wp.ed_ref().block_range() {
                    Some((s, e)) if protected_at(wp).is_none() => {
                        let ed = wp.ed();
                        ed.block_anchor = None;
                        ed.cursor = e;
                        ed.insert_code(Code::Fmt(Fmt::BlockPro(false)));
                        ed.cursor = s;
                        ed.insert_code(Code::Fmt(Fmt::BlockPro(true)));
                    }
                    Some(_) => {}
                    None => wp.flash("Block the text to protect first"),
                }
            })),
        ));
        items.sort_by_key(|it| (!it.key.is_ascii_digit(), it.key));
        let mut form = Form::new("Other Format", items);
        form.checks = vec!['2'];
        return crate::fmtbox62::ok_cancel(form);
    }
    Form::new("Format: Other", items)
}

/// The index of the first format code of the kind `is` among the codes
/// right before the cursor (none: a character comes first).
fn code_before(wp: &Wp, is: impl Fn(&Fmt) -> bool) -> Option<usize> {
    let e = wp.ed_ref();
    let mut i = e.cursor.min(e.doc.els.len());
    while i > 0 {
        i -= 1;
        match &e.doc.els[i] {
            El::Code(Code::Fmt(f)) if is(f) => return Some(i),
            El::Code(Code::Fmt(_)) => {}
            _ => return None,
        }
    }
    None
}

/// The format code at `i` of the document.
fn fmt_at(wp: &Wp, i: usize) -> Option<Fmt> {
    match wp.ed_ref().doc.els.get(i) {
        Some(El::Code(Code::Fmt(f))) => Some(f.clone()),
        _ => None,
    }
}

/// Take out the element at `i` (the cursor keeps its place in the text).
fn remove_el(wp: &mut Wp, i: usize) {
    let e = wp.ed();
    if i < e.doc.els.len() {
        // (a step for Undo of its own, also without the box's OK around it)
        e.snapshot();
        e.doc.els.remove(i);
        if i < e.cursor {
            e.cursor -= 1;
        }
        e.dirty();
    }
}

/// The `[Block Pro:On]` and `[Block Pro:Off]` around the cursor, if it
/// stands in a protected block.
fn protected_at(wp: &Wp) -> Option<(usize, usize)> {
    let e = wp.ed_ref();
    let els = &e.doc.els;
    let cur = e.cursor.min(els.len());
    let on = (0..cur).rev().find_map(|i| match els[i] {
        El::Code(Code::Fmt(Fmt::BlockPro(b))) => Some((i, b)),
        _ => None,
    })?;
    if !on.1 {
        return None;
    }
    let off = (cur..els.len()).find(|&i| matches!(els[i], El::Code(Code::Fmt(Fmt::BlockPro(_)))))?;
    matches!(els[off], El::Code(Code::Fmt(Fmt::BlockPro(false)))).then_some((on.0, off))
}

/// The name 6.2 gives the language of a code (`US`: English - U.S.); a
/// language 6.2 does not have keeps the name this program gives it.
pub(crate) fn lang_name62(code: &str) -> String {
    let n = match code {
        "US" => "English - U.S.",
        "UK" => "English - U.K.",
        "OZ" => "English - Australia",
        "CE" => "English - Canada",
        "DE" => "German - National",
        "SD" => "German - Switzerland",
        "FR" => "French - National",
        "CF" => "French - Canada",
        "IT" => "Italian",
        "ES" => "Spanish",
        "RU" => "Russian",
        "NL" => "Dutch",
        "DK" => "Danish",
        "SV" => "Swedish",
        "NO" => "Norwegian",
        "SU" => "Finnish",
        "PO" => "Portuguese - Portugal",
        "BR" => "Portuguese - Brazil",
        "CZ" => "Czech",
        "PL" => "Polish",
        "GR" => "Greek",
        "MA" => "Hungarian",
        "TR" => "Turkish",
        "CA" => "Catalan",
        "AF" => "Afrikaans",
        "HR" => "Croatian",
        _ => return crate::spell::langs().iter().find(|l| l.code == code).map_or_else(|| code.to_string(), |l| l.name.to_string()),
    };
    n.into()
}

/// Dot Leader Character: the character and the spaces between two.
fn dot_leader_item(key: char, label: &'static str) -> Item {
    item2(
        key,
        vec![label, "    Spaces Between Dots"],
        |wp| {
            let (c, n) = fx(wp).dot_leader.unwrap_or(crate::layout::DOTS);
            vec![c.to_string(), n.to_string()]
        },
        fields(|wp, v| {
            let old = fx(wp).dot_leader.unwrap_or(crate::layout::DOTS);
            let ch = v[0].trim().chars().next().unwrap_or(old.0);
            let spaces = v[1].trim().parse::<u8>().unwrap_or(old.1).min(20);
            if (ch, spaces) != old {
                ins(wp, Fmt::DotLeader { ch, spaces });
            }
        }),
    )
}

/// A new decimal/align character or thousands' separator at the cursor.
fn set_dec_align(wp: &mut Wp, dec: Option<char>, thou: Option<char>) {
    let s = fx(wp);
    let (d, t) = (dec.unwrap_or(s.dec), thou.unwrap_or(s.thou));
    if (d, t) != (s.dec, s.thou) {
        ins(wp, Fmt::DecAlign { dec: d, thou: t });
    }
}

/// 6.x, Shift-F8, 6 Character: what 5.1 has under Other (Decimal/Align
/// Character, Overstrike) and under Font (Drop Cap), with 6.x's numbers.
pub fn format_character() -> Box<dyn Screen> {
    let over = |k: usize| Edit::Action(Rc::new(move |wp: &mut Wp| {
        if let Some(s) = overstrike_do(wp, k) {
            wp.push(s);
        }
    }));
    let items = vec![
        item('1', "~Decimal/Align Character", |wp| vec![fx(wp).dec.to_string()], fields(|wp, v| set_dec_align(wp, v[0].trim().chars().next(), None))),
        item('2', "~Thousands Separator", |wp| vec![fx(wp).thou.to_string()], fields(|wp, v| set_dec_align(wp, None, v[0].chars().next()))),
        dot_leader_item('3', "Dot ~Leader Character"),
        item('4', "~Counters...",|_| vec![], Edit::Sub(Rc::new(|wp| crate::counters::screen(wp)))),
        item('5', "Create ~Overstrike...", |_| vec![], over(0)),
        item('6', "~Edit Overstrike...", |_| vec![], over(1)),
        item('V', "Con~vert Overstrike to a Character", |_| vec![], over(2)),
        // (a box over this one: In Text, In Margin, OK of its Edit come back here, as in 6.2)
        item('8', "Dro~p Cap...", |_| vec![], Edit::Sub(Rc::new(|wp| crate::extras::drop_cap_screen(wp)))),
    ];
    if crate::dlg::on() {
        // (the labels of 6.2: a colon after each; 3 a heading over its two values)
        let mut items = crate::menus::relabel(items, &[('1', "~Decimal/Align Character:"), ('2', "~Thousands Separator:")]);
        for it in items.iter_mut().filter(|it| it.key == '3') {
            headed(it, vec!["Dot ~Leader Character", "   Character:", "   Spaces Between Dots:"]);
        }
        // (6.2: 7 Special Codes, before 8 Drop Cap; V, this program's own,
        // stays with the overstrikes)
        let at = items.iter().position(|it| it.key == '8').unwrap_or(items.len());
        items.insert(at, item('7', "Spec~ial Codes...", |_| vec![], Edit::Sub(Rc::new(crate::spcodes62::open))));
        let mut form = Form::new("Character Format", items);
        form.headings = true;
        // (the values in the column of 6.2)
        form.value_col62 = Some(32);
        return crate::fmtbox62::ok_cancel(form);
    }
    Form::new("Character Format", items)
}

pub(crate) fn advance_menu() -> Box<dyn Screen> {
    // 6.x: 1 Left, 2 Right, 3 From Left Edge of Page, 4 Up, 5 Down, 6 From Top of Page
    let items: [&str; 6] = if crate::dlg::on() {
        ["~Up from Cursor", "~Down from Cursor", "From ~Top of Page", "~Left from Cursor", "~Right from Cursor", "From Left ~Edge of Page"]
    } else {
        ["~Up", "~Down", "L~ine", "~Left", "~Right", "~Position"]
    };
    MenuLine::new(&items, |_wp, k| {
        let (a, label) = [
            (Adv::Up, "Adv. up "),
            (Adv::Down, "Adv. down "),
            (Adv::ToLine, "Adv. to line "),
            (Adv::Left, "Adv. left "),
            (Adv::Right, "Adv. right "),
            (Adv::ToPos, "Adv. to position "),
        ][k];
        Some(Prompt::new(label, "0\"", move |wp, s| {
            if let Some(v) = s.and_then(|s| parse_measure(&s)) {
                wp.ed().insert_code(Code::Fmt(Fmt::Adv(a, v.abs())));
                wp.after_edit();
            }
            None
        }) as Box<dyn Screen>)
    })
    .prefix("Advance: ")
    .keys62("456123")
}

fn overstrike_menu() -> Box<dyn Screen> {
    // (behind 5.1's two: an overstrike as the one character Unicode has for it)
    let items: &[&str] = if crate::dlg::extras() { &["~Create", "~Edit", "Con~vert to a single character"] } else { &["~Create", "~Edit"] };
    MenuLine::new(items, overstrike_do)
}

/// Overstrike: 0 Create, 1 Edit (the next one, or the one before the
/// cursor), 2 Convert to a single character.
pub(crate) fn overstrike_do(wp: &mut Wp, k: usize) -> Option<Box<dyn Screen>> {
    crate::ovrstk::menu_do(wp, k)
}

/// "Expanded to" as typed: a number from 1000 on, or 0, is no limit, as
/// in 5.1 (measured; the field there takes digits only, here the word
/// `Unlimited` or its first letters do the same).
fn expand_limit(s: &str) -> Option<u16> {
    let t = s.trim().to_lowercase();
    if !t.is_empty() && "unlimited".starts_with(&t) {
        return Some(0);
    }
    match parse_pct(&t)? {
        0 | 1000.. => Some(0),
        x => Some(x.max(100) as u16),
    }
}

fn spacing_parse(s: &str, cur: Spacing) -> Spacing {
    let t = s.trim().to_lowercase();
    if t.starts_with('n') {
        Spacing::Normal
    } else if t.starts_with('o') {
        Spacing::Optimal
    } else {
        // (`80% of Optimal`, as the field shows it)
        parse_pct(t.split("of").next().unwrap_or(&t)).map(|p| Spacing::Percent(p.clamp(50, 250) as u16)).unwrap_or(cur)
    }
}

/// The pitch (characters to the inch) of the spaces of the font at the
/// cursor.
fn space_pitch(wp: &Wp) -> f64 {
    let e = wp.ed_ref();
    let font = e.doc.els[..e.cursor.min(e.doc.els.len())].iter().rev().find_map(|x| if let El::Code(Code::Font(f)) = x { Some(f.clone()) } else { None }).unwrap_or_else(|| e.doc.init.font.clone());
    1200.0 / (e.metrics().width(&font, font.size_cpt, ' ').max(1) as f64)
}

/// Word Spacing and Letter Spacing as 5.1 asks for them: a menu line for
/// the one, then (`word`: what was chosen there) for the other; 3 asks for
/// the percentage, 4 for a pitch, which is kept as the percentage it
/// comes to, rounded up (measured in 5.1: 15 pitch in a 10 pitch font is
/// 67 %, 12 pitch 84 %).  The digit offered is the setting in force.
fn spacing_line(wp: &Wp, word: Option<Spacing>) -> Box<dyn Screen> {
    let now = fx(wp).wrd_ltr;
    let cur = if word.is_none() { now.0 } else { now.1 };
    let pitch = space_pitch(wp);
    let done = move |wp: &mut Wp, v: Spacing| -> Next {
        match word {
            None => Some(spacing_line(wp, Some(v))),
            Some(w) => {
                if (w, v) != fx(wp).wrd_ltr {
                    ins(wp, Fmt::WrdLtr { word: w, letter: v });
                    wp.after_edit();
                }
                None
            }
        }
    };
    let mut line = MenuLine::new(&["~Normal", "~Optimal", "~Percent of Optimal", "~Set Pitch"], move |wp, k| match k {
        0 => done(wp, Spacing::Normal),
        1 => done(wp, Spacing::Optimal),
        2 => {
            let shown = if let Spacing::Percent(p) = cur { p.to_string() } else { "0".into() };
            Some(Prompt::new("Percent of Optimal: ", &shown, move |wp, s| {
                let v = s.and_then(|s| parse_pct(&s)).filter(|p| *p > 0).map_or(cur, |p| Spacing::Percent(p.clamp(50, 250) as u16));
                done(wp, v)
            }) as Box<dyn Screen>)
        }
        _ => {
            let at = match cur {
                Spacing::Percent(p) => pitch * 100.0 / p.max(1) as f64,
                _ => pitch,
            };
            let shown = format!("{at:.2}").trim_end_matches('0').trim_end_matches('.').to_string();
            Some(Prompt::new("Pitch: ", &shown, move |wp, s| {
                let typed = s.and_then(|s| s.trim().parse::<f64>().ok()).filter(|p| *p > 0.0 && (*p - at).abs() > 0.005);
                let v = typed.map_or(cur, |p| Spacing::Percent(((100.0 * pitch / p - 1e-6).ceil() as u32).clamp(50, 250) as u16));
                done(wp, v)
            }) as Box<dyn Screen>)
        }
    });
    line.prefix = if word.is_none() { "Word Spacing: " } else { "Letter Spacing: " }.into();
    line.default = match cur {
        Spacing::Normal => "1",
        Spacing::Optimal => "2",
        _ => "3",
    }
    .into();
    line
}

pub(crate) fn printer_functions() -> Box<dyn Screen> {
    let items = vec![
        item('1', "~Kerning", |wp| vec![yn(fx(wp).kern)], Edit::YesNo(Rc::new(|wp, y| ins(wp, Fmt::Kern(y))))),
        item(
            '2',
            "~Printer Command",
            |_| vec![],
            Edit::Sub(Rc::new(|_| {
                MenuLine::new(&["~Command", "~Filename"], |_wp, k| {
                    Some(Prompt::new(if k == 0 { "Command: " } else { "Document name: " }, "", move |wp, s| {
                        let s = s.filter(|s| !s.is_empty())?;
                        let v = if k == 1 { format!("File={s}") } else { s };
                        wp.ed().insert_code(Code::Fmt(Fmt::PtrCmnd(v)));
                        wp.after_edit();
                        None
                    }) as Box<dyn Screen>)
                })
            })),
        ),
        item2(
            '3',
            vec!["~Word Spacing", "    Letter Spacing"],
            |wp| {
                let s = fx(wp).wrd_ltr;
                vec![s.0.shown(), s.1.shown()]
            },
            // (5.1: two menu lines, Word Spacing and then Letter Spacing;
            // 6.x: the fields of its box)
            if crate::dlg::on() {
                fields(|wp, v| {
                    let s = fx(wp).wrd_ltr;
                    let n = (spacing_parse(&v[0], s.0), spacing_parse(&v[1], s.1));
                    if n != s {
                        ins(wp, Fmt::WrdLtr { word: n.0, letter: n.1 });
                    }
                })
            } else {
                Edit::Sub(Rc::new(|wp| spacing_line(wp, None)))
            },
        ),
        item2(
            '4',
            vec!["Word Spacing ~Justification Limits", "      Compressed to (0% - 100%)", "      Expanded to (100% - unlimited)"],
            |wp| {
                let j = fx(wp).just_lim;
                // (0: no limit; 5.1 writes the word)
                vec![String::new(), format!("{}%", j.0), if j.1 == 0 { "Unlimited".into() } else { format!("{}%", j.1) }]
            },
            fields(|wp, v| {
                let j = fx(wp).just_lim;
                let c = parse_pct(&v[1]).map(|x| x.min(100) as u16).unwrap_or(j.0);
                let e = expand_limit(&v[2]).unwrap_or(j.1);
                if (c, e) != j {
                    ins(wp, Fmt::JustLim { compress: c, expand: e });
                }
            }),
        ),
        baseline_item('5'),
        item2(
            '6',
            vec!["~Leading Adjustment", "      Primary   - [SRt]", "      Secondary - [HRt]"],
            |wp| {
                let l = fx(wp).leading;
                vec![String::new(), fmt_inches(l.0), fmt_inches(l.1)]
            },
            fields(|wp, v| {
                let l = fx(wp).leading;
                let p = parse_measure(&v[1]).unwrap_or(l.0);
                let s = parse_measure(&v[2]).unwrap_or(l.1);
                if (p, s) != l {
                    ins(wp, Fmt::LeadingAdj { primary: p, secondary: s });
                }
            }),
        ),
    ];
    // 6.x: 1 Word Spacing Justification Limits, 3 Kerning, 4 Leading
    // Adjustment, 5 Printer Commands, 6 Word Spacing and Letterspacing
    // (Baseline Placement is in Document Format there)
    let (title, items) = if crate::dlg::on() {
        let mut items: Vec<Item> = items.into_iter().filter(|it| it.key != '5').collect();
        // 2 Binding Offset: 6.2 has it here, not in the Print box (5.1: Shift-F7, B)
        items.push(item(
            'O',
            "~Binding Offset (Add to Margin)",
            |wp| vec![fmt_inches(crate::pagex::binding(&wp.ed_ref().doc))],
            fields(|wp, v| {
                if let Some(w) = parse_measure(&v[0]) {
                    crate::pagex::set_binding(wp, w.clamp(0, 4800));
                }
            }),
        ));
        ("Printer Functions", crate::menus::rekey(items, &[('4', '1'), ('O', '2'), ('1', '3'), ('6', '4'), ('2', '5'), ('3', '6')]))
    } else {
        ("Format: Printer Functions", items)
    };
    let mut f = Form::new(title, items);
    f.value_col = 50;
    // (5.1: 4 and 6 have a line of their own name over their two values;
    // typing starts on the first value, not on that line)
    f.headings = !crate::dlg::on();
    f
}

fn baseline_item(key: char) -> Item {
    item2(
        key,
        vec!["~Baseline Placement for Typesetters", "      (First baseline at top margin)"],
        |wp| vec![yn(fx(wp).bline)],
        Edit::YesNo(Rc::new(|wp, y| ins(wp, Fmt::Bline(y)))),
    )
}

pub(crate) fn border_options(wp: &Wp) -> Box<dyn Screen> {
    let v = Rc::new(RefCell::new(fx(wp).brdr));
    // (key, labels, value slots: (index, is_percent))
    let spec: [(char, Vec<&'static str>, Vec<(usize, bool)>); 6] = [
        ('1', vec!["~Single -       Width", "                   Shading"], vec![(0, false), (1, true)]),
        ('2', vec!["~Double -       Width", "                   Shading", "                   Spacing Between"], vec![(2, false), (3, true), (4, false)]),
        ('3', vec!["D~ashed -       Width", "                   Shading", "                   Dash Spacing", "                   Dash Length"], vec![(5, false), (6, true), (7, false), (8, false)]),
        ('4', vec!["D~otted -       Width", "                   Shading", "                   Dot Spacing"], vec![(9, false), (10, true), (11, false)]),
        ('5', vec!["~Thick -        Width", "                   Shading"], vec![(12, false), (13, true)]),
        ('6', vec!["~Extra Thick -  Width", "                   Shading"], vec![(14, false), (15, true)]),
    ];
    let mut items = vec![];
    for (key, labels, slots) in spec {
        let a = v.clone();
        let b = v.clone();
        let s1 = slots.clone();
        items.push(item2(
            key,
            labels,
            move |_| {
                let v = a.borrow();
                s1.iter().map(|&(i, pct)| if pct { format!("{}%", v.get(i).copied().unwrap_or(100)) } else { fmt_inches(v.get(i).copied().unwrap_or(0)) }).collect()
            },
            fields(move |_, vals| {
                let mut v = b.borrow_mut();
                for (k, &(i, pct)) in slots.iter().enumerate() {
                    if i >= v.len() {
                        continue;
                    }
                    let s = vals.get(k).map(|s| s.as_str()).unwrap_or("");
                    if pct {
                        if let Some(p) = parse_pct(s) {
                            v[i] = p.min(100) as i32;
                        }
                    } else if let Some(m) = parse_measure(s) {
                        v[i] = m.max(0);
                    }
                }
            }),
        ));
    }
    let orig = v.borrow().clone();
    FormOnClose::new(Form::new(if crate::dlg::on() { "Border Options" } else { "Format: Border Options" }, items), move |wp| {
        let n = v.borrow().clone();
        if n != orig {
            ins(wp, Fmt::BrdrOpt(n));
        }
    })
}

// ============================================================ edit screen

/// Shift-F8 with Block on: `Protect block? No (Yes)`.  Returns true when
/// handled.
pub fn block_protect(wp: &mut Wp) -> bool {
    if wp.ed_ref().block_anchor.is_none() {
        return false;
    }
    wp.push(YesNo::new("Protect block?", false, |wp, y| {
        if y {
            if let Some((s, e)) = wp.ed().block_range() {
                let ed = wp.ed();
                ed.block_anchor = None;
                ed.cursor = e;
                ed.insert_code(Code::Fmt(Fmt::BlockPro(false)));
                ed.cursor = s;
                ed.insert_code(Code::Fmt(Fmt::BlockPro(true)));
                wp.after_edit();
            }
        }
        None
    }));
    true
}

/// Home followed by a key: hard tabs, `[ISRt]`, `[/]`.
pub fn home_code(f: Func) -> Option<Code> {
    Some(Code::Fmt(match f {
        Func::Tab => Fmt::HardTab(TabKind::Left),
        Func::Center => Fmt::HardTab(TabKind::Center),
        Func::FlushRight => Fmt::HardTab(TabKind::Right),
        Func::TabAlign => Fmt::HardTab(TabKind::Decimal),
        Func::Enter => Fmt::ISRt,
        _ => return None,
    }))
}

/// Ctrl-F6 Tab Align: `[Dec Tab]` and the status message.
pub fn tab_align(wp: &mut Wp) {
    let dec = fx(wp).dec;
    wp.ed().insert_code(Code::Fmt(Fmt::DecTab));
    wp.flash(&format!("Align char = {dec}"));
}

/// The language code in effect at the cursor, if a `[Lang]` code set one.
pub fn doc_lang_at_cursor(wp: &Wp) -> Option<String> {
    let e = wp.ed_ref();
    let lang = |c: &Code| match c {
        Code::Fmt(Fmt::Lang(x)) => Some(x.clone()),
        _ => None,
    };
    // (the last one in front of the cursor, else the last of the initial codes)
    crate::layout::rfind_code(&e.doc.els, e.cursor, crate::layout::K_LANG, lang).or_else(|| e.doc.initial_codes.iter().rev().find_map(|el| el.code().and_then(lang)))
}

/// German month/day names for the date: from `[Lang]` when present,
/// otherwise from Setup.
pub fn german_dates(wp: &Wp) -> bool {
    match doc_lang_at_cursor(wp) {
        Some(l) => l == "DE" || l == "SD",
        None => wp.german_dates(),
    }
}

// ------------------------------------------------------ hyphenation prompt

/// After an edit: if layout wants the user to place a hyphen in a word
/// before the cursor, ask (`Position hyphen; Press ESC  Überset-zung`).
pub fn maybe_ask_hyph(wp: &mut Wp) {
    if wp.has_screens() || crate::hyph::prompt_mode() == 0 {
        return;
    }
    let e = wp.ed_ref();
    let cur = e.cursor;
    let Some(&(a, we, sug)) = e.layout.hyph_ask.iter().find(|x| x.1 < cur) else { return };
    if we > e.doc.els.len() {
        return;
    }
    let letters: Vec<usize> = (a..we).filter(|&k| e.doc.els[k].is_char()).collect();
    if letters.len() < 2 {
        return;
    }
    let pos = letters.iter().position(|&k| k == sug).unwrap_or(letters.len() / 2).clamp(1, letters.len() - 1);
    if wp.settings.beep[1] {
        crate::sys::beep();
    }
    wp.push(Box::new(HyphPrompt { a, letters, pos }));
}

pub(crate) struct HyphPrompt {
    pub(crate) a: usize,
    pub(crate) letters: Vec<usize>,
    /// break before letters[pos]
    pub(crate) pos: usize,
}

impl HyphPrompt {
    fn hyphenate(&self, wp: &mut Wp) {
        let at = self.letters[self.pos];
        let e = wp.ed();
        let cur = e.cursor;
        e.cursor = at;
        e.insert_code(Code::SoftHyphen);
        e.cursor = if cur >= at { cur + 1 } else { cur };
    }
    fn cancel(&self, wp: &mut Wp) {
        let e = wp.ed();
        let cur = e.cursor;
        e.cursor = self.a;
        e.insert_code(Code::Fmt(Fmt::CancelHyph));
        e.cursor = if cur >= self.a { cur + 1 } else { cur };
    }
}

impl Screen for HyphPrompt {
    fn keeps_help_key(&self) -> bool {
        true
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let alt = wp.alternate_keys;
        let done = match i {
            Input::Func(Func::Left) => {
                self.pos = (self.pos - 1).max(1);
                None
            }
            Input::Func(Func::Right) => {
                self.pos = (self.pos + 1).min(self.letters.len() - 1);
                None
            }
            Input::Func(Func::Esc) | Input::Func(Func::Enter) => Some(true),
            // with the alternate keyboard the Esc key sends Cancel
            Input::Func(Func::Cancel) => Some(alt),
            Input::Func(Func::Help) if alt => Some(false),
            Input::Char('/') | Input::Func(Func::Exit) => Some(false),
            _ => None,
        };
        match done {
            Some(true) => self.hyphenate(wp),
            Some(false) => self.cancel(wp),
            None => return Outcome::Keep,
        }
        wp.after_edit();
        Outcome::Close
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let row = g.rows - 1;
        let st = wp.theme.normal;
        g.fill_row(row, 0, g.cols, ' ', st);
        // (5.1: one space, the line bold, measured; 6.2 interface as before)
        let hi = wp.strong();
        let c = g.text(0, row, if crate::dlg::on() { "Position hyphen; Press ESC  " } else { "Position hyphen; Press ESC " }, hi);
        let e = wp.ed_ref();
        let mut word = String::new();
        let mut cur = c;
        for (k, &el) in self.letters.iter().enumerate() {
            if k == self.pos {
                cur = c + word.chars().count();
                word.push('-');
            }
            if let El::Ch(ch) = e.doc.els[el] {
                word.push(ch);
            }
        }
        g.text(c, row, &word, hi);
        g.cursor = Some((cur, row));
    }
}
