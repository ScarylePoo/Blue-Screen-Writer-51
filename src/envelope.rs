//! Envelope (from 6.x): an envelope for the letter on the screen, added to
//! the document as its last page.  Size, return address, mailing address —
//! the mailing address is found in the letter (or is the blocked text).

use crate::doc::*;
use crate::fmt::{Fmt, Paper};
use crate::menus::{Edit, Form, Item};
use crate::screens::{MenuLine, Prompt};
use crate::ui::{Screen, Wp};
use std::cell::RefCell;
use std::rc::Rc;

/// Name, width and height in 1/1200".
pub const SIZES: [(&str, i32, i32); 5] = [
    ("#10 (9.5\" x 4.13\")", 11400, 4950),
    ("#9 (8.88\" x 3.88\")", 10650, 4650),
    ("6 3/4 (6.5\" x 3.63\")", 7800, 4350),
    ("DL (220 x 110 mm)", 10394, 5197),
    ("C5 (229 x 162 mm)", 10819, 7654),
];

/// The address in a letter: the first group of three to six short lines
/// that follow each other (a single blank line may sit above it).
pub fn guess_address(text: &str) -> String {
    let lines: Vec<&str> = text.lines().take(60).collect();
    let short = |l: &str| !l.trim().is_empty() && l.trim().chars().count() <= 45;
    let mut i = 0;
    while i < lines.len() {
        if short(lines[i]) {
            let mut j = i;
            while j < lines.len() && short(lines[j]) {
                j += 1;
            }
            if (3..=6).contains(&(j - i)) {
                return lines[i..j].iter().map(|l| l.trim()).collect::<Vec<_>>().join("\n");
            }
            i = j;
        } else {
            i += 1;
        }
    }
    String::new()
}

/// The codes and text of the envelope page.
pub fn envelope_els(size: usize, ret: &str, mail: &str) -> Vec<El> {
    let (_, w, h) = SIZES[size.min(SIZES.len() - 1)];
    page_els(&Env::new(w, h), ret, mail)
}

/// An envelope: its size, where its two addresses start (across and down
/// from the top left corner) and the digits of the bar code above the
/// mailing address; 1/1200".
#[derive(Clone, Debug, PartialEq)]
pub struct Env {
    pub w: i32,
    pub h: i32,
    pub ret: (i32, i32),
    pub mail: (i32, i32),
    pub bar: Option<String>,
}

impl Env {
    /// The return address in the top left corner; the mailing address two
    /// fifths in from the left, a little above the middle.
    pub fn new(w: i32, h: i32) -> Env {
        Env { w, h, ret: (300, 300), mail: (w * 2 / 5, 300 + (h * 9 / 20 - 300) / 200 * 200), bar: None }
    }
}

/// The page of an envelope: the return address in the margins of its
/// position, the mailing address from an advance to its line (the blank
/// lines before it only show the gap on the screen).
pub fn page_els(env: &Env, ret: &str, mail: &str) -> Vec<El> {
    let (w, h) = (env.w, env.h);
    let code = |c: Code| El::Code(c);
    let mut v = vec![
        code(Code::HPg),
        code(Code::Fmt(Fmt::Paper(Paper { w, h, ty: "Envelope".into(), labels: None }))),
        code(Code::TBMargin { top: env.ret.1.clamp(0, h / 2), bottom: 300 }),
        code(Code::LRMargin { left: env.ret.0.clamp(0, w / 2), right: 300 }),
        code(Code::Just(Justify::Left)),
    ];
    let lines = |v: &mut Vec<El>, s: &str| {
        for l in s.lines() {
            v.extend(l.trim_end().chars().map(El::Ch));
            v.push(El::Code(Code::HRt));
        }
    };
    lines(&mut v, ret);
    let used = ret.lines().count() as i32;
    let down = ((env.mail.1 - env.ret.1) / 200 - used).max(1);
    for _ in 0..down {
        v.push(code(Code::HRt));
    }
    v.push(code(Code::LRMargin { left: env.mail.0.clamp(0, w - 1200), right: 300 }));
    if env.mail != Env::new(w, h).mail {
        v.push(code(Code::Fmt(Fmt::Adv(crate::fmt::Adv::ToLine, env.mail.1.clamp(0, h - 300)))));
    }
    if let Some(d) = &env.bar {
        v.push(code(Code::Fmt(Fmt::BarCode(d.clone()))));
        v.push(code(Code::HRt));
    }
    lines(&mut v, mail);
    if matches!(v.last(), Some(El::Code(Code::HRt))) {
        v.pop();
    }
    v
}

/// The sizes: those above and the ones of one's own (settings).
pub fn sizes(wp: &Wp) -> Vec<(String, i32, i32)> {
    let mut v: Vec<(String, i32, i32)> = SIZES.iter().map(|s| (s.0.to_string(), s.1, s.2)).collect();
    for s in wp.settings.envelope_sizes.split('|') {
        if let [n, w, h] = s.split(';').collect::<Vec<_>>()[..] {
            if let (Ok(w), Ok(h)) = (w.parse(), h.parse()) {
                v.push((n.to_string(), w, h));
            }
        }
    }
    v
}

/// The envelope being made in the Envelope box.
#[derive(Clone, Default)]
struct Draft {
    size: usize,
    ret: String,
    mail: String,
    omit: bool,
    save: bool,
    bar: String,
    /// Address positions typed in Setup (return, mailing).
    pos: Option<((i32, i32), (i32, i32))>,
}

thread_local! {
    static DRAFT: RefCell<Draft> = RefCell::new(Draft::default());
}

fn draft() -> Draft {
    DRAFT.with(|d| d.borrow().clone())
}

fn change(f: impl FnOnce(&mut Draft)) {
    DRAFT.with(|d| f(&mut d.borrow_mut()))
}

fn yn(b: bool) -> String {
    if b { "Yes".into() } else { "No".into() }
}

/// Bar Code in Setup: made from the mailing address, typed, none.
const BAR: [&str; 3] = ["From the Mailing Address", "Typed", "None"];

/// The envelope as the last page of the document.
fn insert(wp: &mut Wp, env: &Env, ret: &str, mail: &str) {
    let page = page_els(env, ret, mail);
    let e = wp.ed();
    e.cursor = e.doc.els.len();
    e.insert_els(&page);
    wp.after_edit();
    wp.flash("The envelope is the last page — print it with Shift-F7, 2 Page");
}

/// The Envelope box (6.x; in 5.1 the choice Options of the size line).
fn open_box(wp: &mut Wp, mail: String) -> Box<dyn Screen> {
    let bar = if wp.settings.envelope_bar == 0 { crate::barcode::find_zip(&mail) } else { String::new() };
    let ret = wp.settings.envelope_return.replace('|', "\n");
    DRAFT.with(|d| *d.borrow_mut() = Draft { ret, mail, bar, ..Default::default() });
    envelope_box(wp)
}

fn envelope_box(wp: &Wp) -> Box<dyn Screen> {
    let it = |key: char, label: &'static str, value: fn(&Wp) -> Vec<String>, edit: Edit| Item { key, labels: vec![label], value: Rc::new(value), edit };
    let mut items = vec![
        it('E', "~Envelope Size", |wp| vec![sizes(wp).get(draft().size).map(|s| s.0.clone()).unwrap_or_default()], Edit::Sub(Rc::new(size_list))),
        it('O', "~Omit Return Address", |_| vec![yn(draft().omit)], Edit::YesNo(Rc::new(|_, y| change(|d| d.omit = y)))),
        it('S', "~Save Return Address as Default", |_| vec![yn(draft().save)], Edit::YesNo(Rc::new(|_, y| change(|d| d.save = y)))),
        it('R', "~Return Address...", |_| vec![draft().ret.lines().next().unwrap_or("").to_string()], Edit::Action(Rc::new(|wp| address(wp, false)))),
        it('M', "~Mailing Address...", |_| vec![draft().mail.lines().next().unwrap_or("").to_string()], Edit::Action(Rc::new(|wp| address(wp, true)))),
        it(
            'B',
            "POSTNET ~Bar Code",
            |_| vec![draft().bar],
            Edit::Fields(Rc::new(|wp, v| {
                let s = v[0].trim().to_string();
                match crate::barcode::digits(&s) {
                    _ if s.is_empty() => change(|d| d.bar.clear()),
                    Some(x) => change(|d| d.bar = crate::barcode::shown(&x)),
                    None => wp.flash("A POSTNET bar code has 5, 9 or 11 digits"),
                }
            })),
        ),
        it('U', "Set~up...", |_| vec![], Edit::Sub(Rc::new(setup))),
        it('I', "~Insert", |_| vec![], Edit::Action(Rc::new(insert_draft))),
    ];
    if wp.settings.envelope_bar == 2 {
        items.retain(|i| i.key != 'B');
    }
    Form::new("Envelope", items)
}

/// Envelope Size: the sizes, and Create for one of one's own.
fn size_list(wp: &mut Wp) -> Box<dyn Screen> {
    let all = sizes(wp);
    let mut names: Vec<&str> = all.iter().map(|s| s.0.as_str()).collect();
    names.push("Create");
    let n = all.len();
    let mut m = MenuLine::new(&names, move |_, k| {
        if k == n {
            return Some(create_size());
        }
        change(|d| {
            d.size = k;
            d.pos = None;
        });
        None
    });
    m.prefix = "Envelope size: ".into();
    m
}

/// A size of one's own: its name, width and height, kept in the settings.
fn create_size() -> Box<dyn Screen> {
    Prompt::new("Name of the envelope size: ", "", |_, s| {
        let name = s?.trim().replace(['|', ';'], " ");
        if name.is_empty() {
            return None;
        }
        Some(Prompt::new("Width: ", "", move |_, s| {
            let w = crate::doc::parse_measure(&s?)?;
            Some(Prompt::new("Height: ", "", move |wp, s| {
                let h = crate::doc::parse_measure(&s?)?;
                if !(1200..=24000).contains(&w) || !(1200..=24000).contains(&h) {
                    wp.flash("An envelope is 1\" to 20\" wide and high");
                    return None;
                }
                let one = format!("{name};{w};{h}");
                crate::setup::change(wp, move |s| {
                    if !s.envelope_sizes.is_empty() {
                        s.envelope_sizes.push('|');
                    }
                    s.envelope_sizes.push_str(&one);
                });
                let k = sizes(wp).len() - 1;
                change(|d| {
                    d.size = k;
                    d.pos = None;
                });
                None
            }) as Box<dyn Screen>)
        }) as Box<dyn Screen>)
    })
}

/// Setup of the Envelope box: the bar code, the address positions, a size
/// of one's own.
fn setup(_: &mut Wp) -> Box<dyn Screen> {
    let items = vec![
        Item {
            key: 'B',
            labels: vec!["~Bar Code"],
            value: Rc::new(|wp| vec![BAR[wp.settings.envelope_bar.min(2) as usize].to_string()]),
            edit: Edit::Choice(
                BAR.to_vec(),
                Rc::new(|wp, k| {
                    crate::setup::change(wp, move |s| s.envelope_bar = k as u8);
                    change(|d| match k {
                        0 => d.bar = crate::barcode::find_zip(&d.mail),
                        2 => d.bar.clear(),
                        _ => {}
                    });
                }),
            ),
        },
        Item {
            key: 'A',
            labels: vec!["~Address Positions:  Return Address, Across", "                     Return Address, Down", "                     Mailing Address, Across", "                     Mailing Address, Down"],
            value: Rc::new(|wp| {
                let env = draft_env(wp);
                [env.ret.0, env.ret.1, env.mail.0, env.mail.1].iter().map(|v| crate::doc::fmt_inches(*v)).collect()
            }),
            edit: Edit::Fields(Rc::new(|wp, v| {
                let env = draft_env(wp);
                let old = [env.ret.0, env.ret.1, env.mail.0, env.mail.1];
                let p: Vec<i32> = (0..4).map(|k| v.get(k).and_then(|s| crate::doc::parse_measure(s)).unwrap_or(old[k]).max(0)).collect();
                change(|d| d.pos = Some(((p[0], p[1]), (p[2], p[3]))));
            })),
        },
        Item { key: 'C', labels: vec!["~Create Envelope Size..."], value: Rc::new(|_| vec![]), edit: Edit::Sub(Rc::new(|_| create_size())) },
    ];
    Form::new("Envelope Setup", items)
}

/// The envelope of the box as it stands.
fn draft_env(wp: &Wp) -> Env {
    let d = draft();
    let all = sizes(wp);
    let (_, w, h) = all.get(d.size).cloned().unwrap_or_else(|| all[0].clone());
    let mut env = Env::new(w, h);
    if let Some((r, m)) = d.pos {
        env.ret = r;
        env.mail = m;
    }
    env
}

/// Return Address, Mailing Address: typed in the editing screen, then back
/// to the box.
fn address(wp: &mut Wp, mailing: bool) {
    let d = draft();
    let (title, text) = if mailing { ("Envelope: Mailing Address", d.mail) } else { ("Envelope: Return Address", d.ret) };
    crate::subedit::open(wp, title, crate::comments::text_to_els(&text), false, move |wp, els| {
        let t = crate::comments::els_to_text(&els).trim_end().to_string();
        let auto = wp.settings.envelope_bar == 0;
        change(|d| {
            if mailing {
                d.mail = t.trim().to_string();
                if auto {
                    d.bar = crate::barcode::find_zip(&d.mail);
                }
            } else {
                d.ret = t;
            }
        });
        let s = envelope_box(wp);
        wp.push(s);
    });
}

/// Insert: the envelope of the box at the end of the document.
fn insert_draft(wp: &mut Wp) {
    let d = draft();
    let mut env = draft_env(wp);
    if d.mail.trim().is_empty() {
        wp.flash("No mailing address — no envelope made");
        let s = envelope_box(wp);
        wp.push(s);
        return;
    }
    if wp.settings.envelope_bar != 2 && !d.bar.trim().is_empty() {
        env.bar = crate::barcode::digits(&d.bar);
    }
    if d.save {
        let keep = d.ret.replace('\n', "|");
        crate::setup::change(wp, move |s| s.envelope_return = keep);
    }
    insert(wp, &env, if d.omit { "" } else { &d.ret }, &d.mail);
}

/// Layout, Envelope.
pub fn menu(wp: &mut Wp) {
    // the blocked text, or the address found in the letter
    let e = wp.ed_ref();
    let mail = match e.block_els() {
        Some(els) => crate::comments::els_to_text(&els).trim().to_string(),
        None => guess_address(&e.doc.plain_text(0, e.doc.len())),
    };
    wp.ed().block_anchor = None;
    if crate::dlg::on() {
        let s = open_box(wp, mail);
        wp.push(s);
        return;
    }
    // 5.1: the sizes on a line, then the two addresses; the box as an extra
    let all = sizes(wp);
    let mut names: Vec<&str> = all.iter().map(|s| s.0.as_str()).collect();
    if crate::dlg::extras() {
        names.push("Options");
    }
    let dims: Vec<(i32, i32)> = all.iter().map(|s| (s.1, s.2)).collect();
    let mut m = MenuLine::new(&names, move |wp, k| {
        let Some(&(w, h)) = dims.get(k) else {
            return Some(open_box(wp, mail));
        };
        let ret = wp.settings.envelope_return.replace('|', "\n");
        let mail = mail.clone();
        crate::subedit::open(wp, "Envelope: Return Address (may be empty)", crate::comments::text_to_els(&ret), false, move |wp, els| {
            let ret = crate::comments::els_to_text(&els).trim_end().to_string();
            let keep = ret.replace('\n', "|");
            crate::setup::change(wp, move |s| s.envelope_return = keep);
            crate::subedit::open(wp, "Envelope: Mailing Address", crate::comments::text_to_els(&mail), false, move |wp, els| {
                let mail = crate::comments::els_to_text(&els).trim().to_string();
                if mail.is_empty() {
                    wp.flash("No mailing address — no envelope made");
                    return;
                }
                // (Setup of the box: a bar code made from the address)
                let mut env = Env::new(w, h);
                if wp.settings.envelope_bar == 0 {
                    env.bar = crate::barcode::digits(&crate::barcode::find_zip(&mail));
                }
                insert(wp, &env, &ret, &mail);
            });
        });
        None
    });
    m.prefix = "Envelope size: ".into();
    wp.push(m as Box<dyn Screen>);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_address_of_a_letter_is_found() {
        let letter = "12 March 2026\n\nMs Ada Example\nExample Works Ltd\n4 Mill Lane\nOldtown AB1 2CD\n\nDear Ms Example,\n\nThank you for your letter of last week, which reached us on Monday and which we have now read with great interest.\n";
        assert_eq!(guess_address(letter), "Ms Ada Example\nExample Works Ltd\n4 Mill Lane\nOldtown AB1 2CD");
        assert_eq!(guess_address("One long paragraph that goes on and on well past forty-five characters in all.\n\nShort\n"), "");
    }

    #[test]
    fn the_envelope_page() {
        let els = envelope_els(0, "Sender\nStreet 1", "Ms Ada Example\n4 Mill Lane");
        assert_eq!(els[0], El::Code(Code::HPg));
        assert!(matches!(&els[1], El::Code(Code::Fmt(Fmt::Paper(p))) if p.w == 11400 && p.h == 4950 && p.ty == "Envelope"));
        let d = Document { els, ..Default::default() };
        let t = d.plain_text(0, d.len());
        assert!(t.contains("Sender\nStreet 1\n") && t.trim_end().ends_with("Ms Ada Example\n4 Mill Lane"), "{t:?}");
        // the mailing address has its own left margin, two fifths in
        let margins: Vec<i32> = d.els.iter().filter_map(|e| if let El::Code(Code::LRMargin { left, .. }) = e { Some(*left) } else { None }).collect();
        assert_eq!(margins, [300, 4560]);
    }

    #[test]
    fn envelope_through_the_menu() {
        use crate::keys::{Func, Input};
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        for c in "Dear Sir,".chars() {
            wp.input(Input::Char(c));
        }
        let before = wp.ed_ref().doc.els.len();
        menu(&mut wp);
        wp.input(Input::Char('1'));
        // return address: leave empty; mailing address: type one
        wp.input(Input::Func(Func::Exit));
        for c in "Ada Example".chars() {
            wp.input(Input::Char(c));
        }
        wp.input(Input::Func(Func::Exit));
        let d = &wp.ed_ref().doc;
        assert!(d.els.len() > before && d.els[before] == El::Code(Code::HPg));
        assert!(d.plain_text(0, d.len()).trim_end().ends_with("Ada Example"));
    }
}
