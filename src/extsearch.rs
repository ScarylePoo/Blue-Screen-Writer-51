//! Extended search and replace (Home, F2 / Home, Shift-F2 / Home, Alt-F2):
//! the search also looks into headers, footers, watermarks, footnotes,
//! endnotes, graphics box captions and the text of text boxes.  A match
//! in one of them opens that text for editing with the cursor at the
//! match, as 5.1 does; the next extended search goes on from there, and
//! when that text has no further match it is closed (as with Exit) and
//! the search continues in the document behind its code.

use crate::doc::*;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::screens::*;
use crate::ui::{Outcome, Screen, ScreenKind, Wp};

/// A text inside a code: a note, header, footer or watermark (0), the
/// text of a graphics box (1) or its caption (2).
fn sub_texts(e: &El) -> Vec<(u8, &Vec<El>)> {
    match e {
        El::Code(Code::Note { els, .. } | Code::HeadFoot { els, .. }) => vec![(0, els)],
        El::Code(Code::GBox(b)) => vec![(1, &b.text), (2, &b.caption)],
        _ => vec![],
    }
}

fn title_of(e: &El, part: u8) -> &'static str {
    match (e, part) {
        (El::Code(Code::Note { kind: NoteKind::Foot, .. }), _) => "Footnote",
        (El::Code(Code::Note { .. }), _) => "Endnote",
        (El::Code(Code::HeadFoot { which, .. }), _) => hf_name(*which),
        (_, 2) => "Box Caption",
        _ => "Box",
    }
}

/// Where `needle` starts in `hay`, searching from `from` on (forward) or
/// back from before `from`.
fn find_in(hay: &[El], needle: &[El], from: usize, forward: bool) -> Option<usize> {
    crate::search62::find_with(hay, needle, from, forward, crate::search62::opts())
}

thread_local! {
    /// The text the search opened last: (code index, part).  A box has two
    /// texts; the search goes on with the other one when the cursor still
    /// stands where leaving the first one put it.
    static OPENED: std::cell::Cell<Option<(usize, u8)>> = const { std::cell::Cell::new(None) };
}

/// The nearest text inside a code that holds `needle`: codes from the
/// cursor on (forward) or before it.  (code index, part, position)
fn find_sub(els: &[El], needle: &[El], cursor: usize, forward: bool) -> Option<(usize, u8, usize)> {
    let hit = |k: usize, after: Option<u8>| {
        let mut parts = sub_texts(&els[k]);
        parts.retain(|(p, _)| after.is_none_or(|a| if forward { *p > a } else { *p < a }));
        if !forward {
            parts.reverse();
        }
        parts.into_iter().find_map(|(part, t)| {
            // (a quick look before the search proper)
            if t.len() < needle.len() {
                return None;
            }
            find_in(t, needle, if forward { 0 } else { t.len() }, forward).map(|p| (k, part, p))
        })
    };
    let cursor = cursor.min(els.len());
    // the other text of the code whose text was just left
    if let Some((k, part)) = OPENED.with(|o| o.get()).filter(|(k, _)| k + forward as usize == cursor && *k < els.len()) {
        if let Some(h) = hit(k, Some(part)) {
            return Some(h);
        }
    }
    if forward { (cursor..els.len()).find_map(|k| hit(k, None)) } else { (0..cursor).rev().find_map(|k| hit(k, None)) }
}

/// Open the text `part` of the code at `idx` for editing, the cursor at `pos`.
fn open_sub(wp: &mut Wp, idx: usize, part: u8, pos: usize, forward: bool) {
    let e = wp.ed();
    let Some(el) = e.doc.els.get(idx) else { return };
    let Some((_, els)) = sub_texts(el).into_iter().find(|(p, _)| *p == part) else { return };
    let (els, title) = (els.clone(), title_of(el, part));
    // the search goes on behind (before) the code when this text is left
    e.cursor = if forward { idx + 1 } else { idx };
    OPENED.with(|o| o.set(Some((idx, part))));
    crate::subedit::open(wp, title, els, false, move |wp, new| {
        let e = wp.ed();
        match e.doc.els.get_mut(idx) {
            Some(El::Code(Code::Note { els, .. } | Code::HeadFoot { els, .. })) if part == 0 => *els = new,
            Some(El::Code(Code::GBox(b))) if part == 1 => b.text = new,
            Some(El::Code(Code::GBox(b))) if part == 2 => b.caption = new,
            _ => return,
        }
        e.modified = true;
        e.relayout();
    });
    let e = wp.ed();
    e.cursor = pos.min(e.doc.els.len());
}

/// Search for `wp.last_search` from the cursor, also in the texts inside
/// codes.  True: found — the cursor stands at the match, in the document
/// or in a text that was opened for it.
pub fn search(wp: &mut Wp, forward: bool) -> bool {
    let needle = wp.last_search.clone();
    if needle.is_empty() {
        wp.flash("* Not found *");
        return false;
    }
    loop {
        let e = wp.ed();
        let from = if forward { e.cursor } else { e.cursor.saturating_sub(1) };
        let main = crate::search62::find_with(&e.doc.els, &needle, from, forward, crate::search62::opts());
        let sub = find_sub(&e.doc.els, &needle, e.cursor, forward);
        // whichever comes first in the direction of the search
        let sub_first = match (main, sub) {
            (Some(i), Some((k, ..))) => {
                if forward {
                    k < i
                } else {
                    k > i
                }
            }
            (None, Some(_)) => true,
            _ => false,
        };
        if sub_first {
            let (k, part, p) = sub.unwrap();
            open_sub(wp, k, part, if forward { p + needle.len() } else { p }, forward);
            return true;
        }
        if let Some(i) = main {
            e.cursor = if forward { i + needle.len() } else { i };
            if wp.screens.is_empty() {
                OPENED.with(|o| o.set(None));
            }
            return true;
        }
        // nothing further in a text that was opened: leave it (its
        // changes are kept) and go on in the document
        if wp.screens.len() == 1 && wp.screens[0].kind() == ScreenKind::SubEdit {
            let mut s = wp.screens.pop().unwrap();
            s.input(wp, &Input::Func(Func::Exit));
            continue;
        }
        wp.flash("* Not found *");
        return false;
    }
}

/// Home, F2 / Home, Shift-F2: "-> Extended srch:".
pub fn prompt(wp: &mut Wp, forward: bool) {
    if crate::dlg::on() { return crate::search62_box::open(wp, false, !forward, true); } // (the box Search, Extended Search checked)
    let label = if forward { "-> Extended srch:" } else { "<- Extended srch:" };
    let init = crate::search62::prompt_text(&wp.last_search);
    let mut p = Prompt::new(label, &init, move |wp, s| {
        wp.last_search = crate::search62::parse(&s?);
        search(wp, forward);
        wp.after_edit();
        None
    });
    p.replace_on_type = true;
    wp.push(p.with_codes());
}

fn replace_here(wp: &mut Wp) {
    crate::search62::replace_here(wp);
}

/// Replaces `wp.last_search` by `wp.last_replace` from the cursor on, in
/// the document and in the texts inside codes.
pub fn replace_run(wp: &mut Wp, confirm: bool, forward: bool) {
    if confirm {
        if search(wp, forward) {
            wp.after_edit();
            wp.push(Box::new(Confirm));
        }
        return;
    }
    let mut n = 0;
    while n < 1_000_000 && search(wp, forward) {
        replace_here(wp);
        n += 1;
        if !crate::search62::more() {
            break;
        }
    }
    wp.message = None;
    wp.after_edit();
}

/// Home, Alt-F2: extended replace.
pub fn replace(wp: &mut Wp) {
    if crate::dlg::on() { return crate::search62_box::open(wp, true, false, true); } // (the box Search and Replace, Extended Search checked)
    wp.push(YesNo::new("w/Confirm?", false, |_wp, confirm| {
        Some(Prompt::new("-> Extended srch:", "", move |wp, s| {
            let needle = crate::search62::parse(&s?);
            if needle.is_empty() {
                return None;
            }
            wp.last_search = needle;
            Some(Prompt::new("Replace with:", "", move |wp, r| {
                wp.last_replace = crate::search62::parse_rep(wp, &r?)?;
                crate::search62::begin(true);
                if wp.ed_ref().block_anchor.is_some() {
                    // (with Block on the block only, its text: the notes and
                    // the texts in codes are not entered, measured on the real 5.1)
                    if !confirm {
                        crate::search62::replace_all(wp, true);
                    } else if crate::search62::start_confirm(wp, true) {
                        return Some(crate::ui::replace_confirm());
                    }
                    return None;
                }
                replace_run(wp, confirm, true);
                None
            })
            .with_codes())
        })
        .with_codes())
    }));
}

/// Extended replace with confirmation: "Confirm? No (Yes)" at every
/// match, in whichever text it was found.
struct Confirm;

impl Screen for Confirm {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let yes = match i {
            Input::Char(c) if c.eq_ignore_ascii_case(&'y') || c.eq_ignore_ascii_case(&'j') => true,
            Input::Func(Func::Cancel) | Input::Func(Func::Exit) => return Outcome::Close,
            _ => false,
        };
        if yes {
            replace_here(wp);
        }
        if crate::search62::more() && search(wp, crate::search62::forward()) {
            wp.after_edit();
            // (on top of a text the search may have opened)
            wp.push(Box::new(Confirm));
        } else {
            wp.message = None;
        }
        Outcome::Close
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let row = g.rows - 1;
        g.fill_row(row, 0, g.cols, ' ', wp.theme.normal);
        let c = g.text(0, row, "Confirm? ", wp.strong());
        let c = g.text_mn(c, row, "~No", if crate::dlg::on() { wp.theme.bold } else { wp.theme.normal }, wp.theme.bold);
        g.text_mn(c, row, " (~Yes)", wp.theme.normal, wp.strong());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn txt(s: &str) -> Vec<El> {
        s.chars().map(El::Ch).collect()
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    /// "one cat" [Footnote: a cat here, cat] " two" [Header A: Cat head]
    /// [Text Box: boxed cat; caption: cat caption] " last cat"
    fn sample() -> Wp {
        let mut wp = Wp::new(80, 25);
        let mut els = txt("one cat");
        els.push(El::Code(Code::Note { kind: NoteKind::Foot, els: txt("a cat here, cat") }));
        els.extend(txt(" two"));
        els.push(El::Code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: txt("Cat head") }));
        let mut b = crate::gfx::GBox::new(crate::gfx::BoxKind::Text);
        b.text = txt("boxed cat");
        b.caption = txt("cat caption");
        els.push(El::Code(Code::GBox(Box::new(b))));
        els.extend(txt(" last cat"));
        wp.ed().set_els(els);
        wp.ed().cursor = 0;
        wp
    }

    fn ext(wp: &mut Wp, f: Func, text: &str) {
        wp.input(Input::Func(Func::Home));
        wp.input(Input::Func(f));
        keys(wp, text);
        wp.input(Input::Func(Func::SearchFwd));
    }

    fn status(wp: &Wp) -> String {
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        (0..80).map(|c| g.get(c, wp.status_row()).unwrap().ch).collect()
    }

    fn here(wp: &Wp) -> (String, usize) {
        let e = wp.ed_ref();
        (e.doc.plain_text(0, e.doc.len()), e.cursor)
    }

    #[test]
    fn forward_through_every_text() {
        let mut wp = sample();
        // the plain search sees the main text only
        wp.input(Input::Func(Func::SearchFwd));
        keys(&mut wp, "cat");
        wp.input(Input::Func(Func::SearchFwd));
        assert_eq!(wp.ed_ref().cursor, 7);
        wp.input(Input::Func(Func::SearchFwd));
        wp.input(Input::Func(Func::SearchFwd));
        assert_eq!(wp.ed_ref().cursor, wp.ed_ref().doc.len());
        assert!(!wp.has_screens());
        // extended: the prompt, then match after match
        wp.ed().cursor = 0;
        wp.input(Input::Func(Func::Home));
        wp.input(Input::Func(Func::SearchFwd));
        assert!(status(&wp).starts_with("-> Extended srch:"), "{}", status(&wp));
        wp.input(Input::Func(Func::SearchFwd));
        assert_eq!(here(&wp).1, 7);
        // the footnote opens, the cursor behind its first "cat"
        ext(&mut wp, Func::SearchFwd, "");
        assert_eq!(here(&wp), ("a cat here, cat".into(), 5));
        assert!(status(&wp).starts_with("Footnote:  Press Exit when done"), "{}", status(&wp));
        // the next one in the same footnote
        ext(&mut wp, Func::SearchFwd, "");
        assert_eq!(here(&wp), ("a cat here, cat".into(), 15));
        // no further one there: the footnote is left, the header opens
        ext(&mut wp, Func::SearchFwd, "");
        assert_eq!(here(&wp), ("Cat head".into(), 3));
        assert!(status(&wp).starts_with("Header A"), "{}", status(&wp));
        // the text box, its caption, then the document again
        ext(&mut wp, Func::SearchFwd, "");
        assert_eq!(here(&wp), ("boxed cat".into(), 9));
        ext(&mut wp, Func::SearchFwd, "");
        assert_eq!(here(&wp), ("cat caption".into(), 3));
        ext(&mut wp, Func::SearchFwd, "");
        assert!(!wp.has_screens());
        assert_eq!(here(&wp).1, wp.ed_ref().doc.len());
        ext(&mut wp, Func::SearchFwd, "");
        assert_eq!(wp.message.as_deref(), Some("* Not found *"));
    }

    #[test]
    fn backward_and_editing_in_the_opened_text() {
        let mut wp = sample();
        let end = wp.ed_ref().doc.len();
        wp.ed().cursor = end - 4;
        // back from before " last cat": the caption comes first
        ext(&mut wp, Func::SearchBack, "cat");
        assert_eq!(here(&wp), ("cat caption".into(), 0));
        // typing there changes the caption; Exit keeps it
        keys(&mut wp, "big ");
        wp.input(Input::Func(Func::Exit));
        assert!(!wp.has_screens());
        let cap = wp.ed_ref().doc.els.iter().find_map(|e| match e {
            El::Code(Code::GBox(b)) => Some(b.caption.clone()),
            _ => None,
        });
        assert_eq!(cap, Some(txt("big cat caption")));
        // on backwards: the text of the box, the header, the footnote
        // (its last match first), the main text
        ext(&mut wp, Func::SearchBack, "");
        assert_eq!(here(&wp), ("boxed cat".into(), 6));
        ext(&mut wp, Func::SearchBack, "");
        assert_eq!(here(&wp), ("Cat head".into(), 0));
        ext(&mut wp, Func::SearchBack, "");
        assert_eq!(here(&wp), ("a cat here, cat".into(), 12));
        ext(&mut wp, Func::SearchBack, "");
        assert_eq!(here(&wp), ("a cat here, cat".into(), 2));
        ext(&mut wp, Func::SearchBack, "");
        assert!(!wp.has_screens());
        assert_eq!(here(&wp).1, 4);
    }

    fn all_text(wp: &Wp) -> String {
        let mut s = String::new();
        for e in &wp.ed_ref().doc.els {
            match e {
                El::Ch(c) => s.push(*c),
                e => {
                    for (_, t) in sub_texts(e) {
                        s.push_str(&format!("[{}]", t.iter().filter_map(|x| if let El::Ch(c) = x { Some(*c) } else { None }).collect::<String>()));
                    }
                }
            }
        }
        s
    }

    #[test]
    fn extended_replace() {
        let mut wp = sample();
        // Home, Alt-F2, N, cat, F2, dog, F2: everywhere
        wp.input(Input::Func(Func::Home));
        wp.input(Input::Func(Func::Replace));
        keys(&mut wp, "ncat");
        wp.input(Input::Func(Func::SearchFwd));
        keys(&mut wp, "dog");
        wp.input(Input::Func(Func::SearchFwd));
        assert!(!wp.has_screens());
        assert_eq!(all_text(&wp), "one dog[a dog here, dog] two[dog head][boxed dog][dog caption] last dog");
        // the plain replace leaves the texts inside codes alone
        let mut wp = sample();
        wp.input(Input::Func(Func::Replace));
        keys(&mut wp, "ncat");
        wp.input(Input::Func(Func::SearchFwd));
        keys(&mut wp, "dog");
        wp.input(Input::Func(Func::SearchFwd));
        assert_eq!(all_text(&wp), "one dog[a cat here, cat] two[Cat head][boxed cat][cat caption] last dog");
        // with Confirm: Yes, No, Yes … through the opened texts
        let mut wp = sample();
        wp.input(Input::Func(Func::Home));
        wp.input(Input::Func(Func::Replace));
        keys(&mut wp, "ycat");
        wp.input(Input::Func(Func::SearchFwd));
        keys(&mut wp, "dog");
        wp.input(Input::Func(Func::SearchFwd));
        assert!(status(&wp).contains("Confirm?") || {
            let mut g = Grid::new(80, 25, wp.theme.normal);
            wp.draw(&mut g);
            (0..80).map(|c| g.get(c, 24).unwrap().ch).collect::<String>().contains("Confirm? No (Yes)")
        });
        keys(&mut wp, "ynynyny");
        assert!(!wp.has_screens());
        assert_eq!(all_text(&wp), "one dog[a cat here, dog] two[Cat head][boxed dog][cat caption] last dog");
    }
}
