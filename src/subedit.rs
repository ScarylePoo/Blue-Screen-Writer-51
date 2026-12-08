//! Editing nested text (footnotes, endnotes, headers, footers, comments,
//! initial codes) on its own screen, exactly like WP 5.1: the normal editor
//! with a title such as "Footnote: Press Exit when done" on the status line.

use crate::doc::*;
use crate::editor::Editor;
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::screens::*;
use crate::ui::{Outcome, Screen, Wp};

pub struct SubEdit {
    saved: Option<Editor>,
    title: String,
    /// The text of a footnote or endnote (Ctrl-F7 puts its number in).
    note: bool,
    on_done: Option<Box<dyn FnOnce(&mut Wp, Vec<El>)>>,
}

/// Open the sub-editor with `els`; `on_done` receives the edited elements
/// when the user presses Exit.
pub fn open(wp: &mut Wp, title: &str, els: Vec<El>, reveal: bool, on_done: impl FnOnce(&mut Wp, Vec<El>) + 'static) {
    let at = els.len();
    open_at(wp, title, els, reveal, None, at, on_done);
}

fn open_at(wp: &mut Wp, title: &str, els: Vec<El>, reveal: bool, note_label: Option<String>, cursor: usize, on_done: impl FnOnce(&mut Wp, Vec<El>) + 'static) {
    let mut d = Document::new();
    d.init = wp.ed_ref().doc.init.clone();
    d.els = els;
    let note = note_label.is_some();
    d.note_label = note_label.unwrap_or_default();
    let mut ed = Editor::with_doc(d, None);
    ed.reveal = reveal;
    ed.cursor = cursor.min(ed.doc.els.len());
    // (one Undelete for all: what was deleted in the text comes back here, and the other way)
    ed.undelete = wp.ed_ref().undelete.clone();
    let saved = std::mem::replace(&mut wp.docs[wp.cur], ed);
    wp.push(Box::new(SubEdit { saved: Some(saved), title: title.to_string(), note, on_done: Some(Box::new(on_done)) }));
    wp.after_edit();
}

/// Open a footnote or endnote on its editing screen, as 5.1 shows it: its
/// number first (the `[Note Num]` code in the style for the number in the
/// note), the cursor at the start of its text.  `at`: where the note is
/// (its options), `n`: its number.
pub fn open_note(wp: &mut Wp, kind: NoteKind, at: usize, n: u32, els: Vec<El>, on_done: impl FnOnce(&mut Wp, Vec<El>) + 'static) {
    let o = crate::notes::opts_at(&wp.ed_ref().doc, at, kind == NoteKind::End);
    let (shown, cursor) = crate::notes::for_editing(&o, &els);
    let title = if kind == NoteKind::Foot { "Footnote" } else { "Endnote" };
    let label = o.label(n);
    open_at(wp, title, shown, false, Some(label), cursor, move |wp, els| on_done(wp, crate::notes::after_editing(&o, els)));
}

/// The codes of a paired style (an empty `[Comment]` stands for the
/// text): an attribute turned on before the comment with nothing in its
/// pair is meant for the text, so its off code goes behind the comment
/// (an empty pair of the same attribute made there gives its off code).
fn around_comment(els: &mut Vec<El>) {
    use crate::doc::Code;
    let Some(mut k) = els.iter().position(|e| matches!(e, El::Code(Code::Comment(t)) if t.is_empty())) else { return };
    let mut i = 0;
    while i + 1 < k {
        match (&els[i], &els[i + 1]) {
            (El::Code(Code::AttrOn(a)), El::Code(Code::AttrOff(b))) if a == b => {
                let a = *a;
                els.remove(i + 1);
                k -= 1;
                let pair = (k + 1..els.len().saturating_sub(1)).find(|&j| els[j] == El::Code(Code::AttrOn(a)) && els[j + 1] == El::Code(Code::AttrOff(a)));
                match pair {
                    Some(j) => drop(els.remove(j)),
                    None => els.insert(k + 1, El::Code(Code::AttrOff(a))),
                }
            }
            _ => {}
        }
        i += 1;
    }
}

impl Screen for SubEdit {
    fn kind(&self) -> crate::ui::ScreenKind {
        crate::ui::ScreenKind::SubEdit
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            Input::Func(Func::Exit) => {
                let mut sub = std::mem::replace(&mut wp.docs[wp.cur], self.saved.take().unwrap());
                wp.ed().undelete = std::mem::take(&mut sub.undelete);
                around_comment(&mut sub.doc.els);
                sub.doc.normalize_attrs();
                let els = std::mem::take(&mut sub.doc.els);
                if let Some(cb) = self.on_done.take() {
                    cb(wp, els);
                }
                wp.after_edit();
                Outcome::Close
            }
            // In a note Ctrl-F7, Footnote or Endnote puts the note's number
            // back in (`[Note Num]`); notes in notes are not allowed.
            Input::Func(Func::Footnote) if self.note => {
                wp.push(
                    MenuLine::new(&["~Footnote", "~Endnote"], |wp, k| {
                        if k < 2 {
                            wp.ed().insert_code(Code::Unknown { name: crate::notes::NUM_NAME.into(), data: vec![] });
                            wp.after_edit();
                        }
                        None
                    })
                    .title62("Notes"),
                );
                Outcome::Keep
            }
            // Nested notes/headers inside a note are not allowed in WP.
            Input::Func(Func::Footnote) | Input::Func(Func::Switch) => Outcome::Keep,
            other => {
                wp.edit_input(other.clone());
                Outcome::Keep
            }
        }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        // WP shows the title on the status line, replacing the file name
        // (a waiting Move or Copy says so there instead)
        if wp.move_pending.is_some() {
            return;
        }
        let row = wp.status_row();
        let st = wp.theme.normal;
        let label = format!("{}: Press Exit when done", self.title);
        for c in 0..label.chars().count().min(g.cols / 2 + 10) {
            g.put(c, row, ' ', st);
        }
        g.text(0, row, &label, st);
    }
}

// ----------------------------------------------------------- Ctrl-F7

fn note_indices(wp: &Wp, kind: NoteKind) -> Vec<usize> {
    wp.ed_ref()
        .doc
        .els
        .iter()
        .enumerate()
        .filter(|(_, e)| matches!(e, El::Code(Code::Note { kind: k, .. }) if *k == kind))
        .map(|(i, _)| i)
        .collect()
}

/// The note a number typed at "Footnote number?" means: the number as it
/// prints (or the letters or characters it prints as).  Where the numbers
/// start again on each page several notes have it: the first at or after
/// the cursor, as 5.1 looks forward from the cursor (then from the top).
fn find_note(wp: &Wp, kind: NoteKind, typed: &str) -> Option<usize> {
    let e = wp.ed_ref();
    let notes = note_indices(wp, kind);
    let ctx = crate::notes::Ctx::new(&e.doc);
    let is = |i: &usize| {
        let Some(&n) = e.layout.note_nums.get(i) else { return false };
        let o = if kind == NoteKind::End { ctx.end(*i) } else { ctx.foot(*i) };
        typed.parse::<u32>().ok() == Some(n) || (o.method != 0 && !typed.is_empty() && o.label(n) == typed)
    };
    let cur = e.cursor;
    notes.iter().copied().filter(|i| *i >= cur).find(is).or_else(|| notes.iter().copied().find(is))
}

pub(crate) fn note_menu(kind: NoteKind) -> Box<dyn Screen> {
    let label = if kind == NoteKind::Foot { "Footnote" } else { "Endnote" };
    MenuLine::new(&["~Create", "~Edit", "~New Number", "~Options"], move |wp, k| match k {
        0 => {
            wp.ed().ensure_layout();
            let e = wp.ed_ref();
            let (at, n) = (e.cursor, crate::notes::number_for_new(&e.doc, &e.layout, e.cursor, kind == NoteKind::End));
            open_note(wp, kind, at, n, vec![], move |wp, els| {
                wp.ed().insert_code(Code::Note { kind, els });
            });
            None
        }
        1 => {
            // the number as it prints (numbers that start again on each
            // page, new numbers) of the next note after the cursor
            wp.ed().ensure_layout();
            let notes = note_indices(wp, kind);
            let cur = wp.ed_ref().cursor;
            let dflt = notes.iter().find(|&&i| i >= cur).or(notes.first()).and_then(|i| wp.ed_ref().layout.note_nums.get(i)).copied().unwrap_or(1);
            Some(Prompt::new(&format!("{label} number?"), &dflt.to_string(), move |wp, s| {
                let typed = s?.trim().to_string();
                wp.ed().ensure_layout();
                let Some(idx) = find_note(wp, kind, &typed) else {
                    // (the 5.1 menus cover the status line: back to the text, where it shows at once)
                    if !crate::dlg::on() {
                        wp.close_menus();
                    }
                    wp.flash("* Not found *");
                    return None;
                };
                let (els, n) = match &wp.ed_ref().doc.els[idx] {
                    El::Code(Code::Note { els, .. }) => (els.clone(), wp.ed_ref().layout.note_nums.get(&idx).copied().unwrap_or(1)),
                    _ => return None,
                };
                wp.ed().cursor = idx + 1;
                open_note(wp, kind, idx, n, els, move |wp, els| {
                    let e = wp.ed();
                    if let Some(El::Code(Code::Note { els: old, .. })) = e.doc.els.get_mut(idx) {
                        *old = els;
                        e.modified = true;
                        e.relayout();
                    }
                });
                None
            }) as Box<dyn Screen>)
        }
        2 => Some(crate::notes::new_number(kind)),
        _ => Some(crate::notes::options(wp, kind)),
    })
    .title62(label)
}

pub fn footnote_menu(wp: &mut Wp) {
    // 6.x: Notes — 1 Footnote, 2 Comment (5.1: Ctrl-F5, 4), 3 Endnote,
    // 4 Endnote Placement
    if crate::dlg::on() {
        wp.push(
            MenuLine::new(&["~Footnote", "~Comment", "~Endnote", "Endnote ~Placement..."], |_wp, k| match k {
                0 => Some(note_menu(NoteKind::Foot)),
                1 => Some(crate::comments::menu()),
                2 => Some(note_menu(NoteKind::End)),
                _ => Some(crate::notes::placement()),
            })
            .title62("Notes"),
        );
        return;
    }
    wp.push(MenuLine::new(&["~Footnote", "~Endnote", "Endnote ~Placement"], |_wp, k| match k {
        0 => Some(note_menu(NoteKind::Foot)),
        1 => Some(note_menu(NoteKind::End)),
        _ => Some(crate::notes::placement()),
    }));
}

// ------------------------------------------------- headers / footers

/// Format → Page → Headers (which_base 0), Footers (2) or Watermarks (4).
pub fn headfoot_menu(which_base: u8) -> Box<dyn Screen> {
    let (a, b) = match which_base {
        0 => ("Header ~A", "Header ~B"),
        2 => ("Footer ~A", "Footer ~B"),
        _ => ("Watermark ~A", "Watermark ~B"),
    };
    MenuLine::new(&[a, b], move |_wp, k| {
        let which = which_base + k as u8;
        let name = crate::doc::hf_name(which);
        // 6.x: 1 All Pages, 2 Even Pages, 3 Odd Pages, and Edit and Off
        let items: [&str; 5] = if crate::dlg::on() {
            ["O~ff", "~All Pages", "~Odd Pages", "~Even Pages", "~Edit"]
        } else {
            ["~Discontinue", "Every ~Page", "~Odd Pages", "~Even Pages", "Edi~t"]
        };
        Some(MenuLine::new(&items, move |wp, k| {
            let occ = match k {
                0 => {
                    wp.ed().insert_code(Code::HeadFoot { which, occ: Occurrence::Discontinue, els: vec![] });
                    return None;
                }
                1 => Occurrence::Every,
                2 => Occurrence::Odd,
                3 => Occurrence::Even,
                _ => {
                    // edit the last such code before the cursor
                    let cur = wp.ed_ref().cursor;
                    let found = wp.ed_ref().doc.els[..cur].iter().rposition(
                        |e| matches!(e, El::Code(Code::HeadFoot { which: w, occ, .. }) if *w == which && *occ != Occurrence::Discontinue),
                    );
                    let Some(idx) = found else {
                        // (the 5.1 menus cover the status line: back to the text, where it shows at once)
                        if !crate::dlg::on() {
                            wp.close_menus();
                        }
                        wp.flash(&format!("ERROR: {name} not found"));
                        return None;
                    };
                    let els = match &wp.ed_ref().doc.els[idx] {
                        El::Code(Code::HeadFoot { els, .. }) => els.clone(),
                        _ => vec![],
                    };
                    open(wp, name, els, false, move |wp, els| {
                        let e = wp.ed();
                        if let Some(El::Code(Code::HeadFoot { els: old, .. })) = e.doc.els.get_mut(idx) {
                            *old = els;
                            e.modified = true;
                            e.relayout();
                        }
                    });
                    return None;
                }
            };
            open(wp, name, vec![], false, move |wp, els| {
                wp.ed().insert_code(Code::HeadFoot { which, occ, els });
            });
            None
        })
        .title62(name)
        .keys62("F132E") as Box<dyn Screen>)
    })
    .title62(["Headers", "Footers", "Watermarks"][(which_base as usize / 2).min(2)])
}

/// Format → Document → Initial Codes.
pub fn edit_initial_codes(wp: &mut Wp) {
    let els = wp.ed_ref().doc.initial_codes.clone();
    open(wp, "Initial Codes", els, true, |wp, els| {
        let e = wp.ed();
        // only codes belong in initial codes
        e.doc.initial_codes = els.into_iter().filter(|e| !e.is_char()).collect();
        e.modified = true;
        e.relayout();
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{MonoMetrics, layout};

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    fn text(s: &str) -> Vec<El> {
        s.chars().map(El::Ch).collect()
    }

    #[test]
    fn watermark_menu_makes_the_code() {
        let mut wp = Wp::new(80, 25);
        // Format, 2 Page, W Watermarks, A, 2 Every Page, the text, Exit
        wp.input(Input::Func(Func::Format));
        keys(&mut wp, "2wa2DRAFT");
        wp.input(Input::Func(Func::Exit));
        wp.input(Input::Func(Func::Exit));
        let code = Code::HeadFoot { which: 4, occ: Occurrence::Every, els: text("DRAFT") };
        assert_eq!(wp.ed_ref().doc.els, vec![El::Code(code.clone())]);
        assert_eq!(crate::reveal::code_text(&code), "[Watermark A:Every page;DRAFT]");
        // Watermark B on odd pages, then discontinued
        wp.input(Input::Func(Func::Format));
        keys(&mut wp, "2wb3x");
        wp.input(Input::Func(Func::Exit));
        wp.input(Input::Func(Func::Exit));
        wp.input(Input::Func(Func::Format));
        keys(&mut wp, "2wb1");
        wp.input(Input::Func(Func::Exit));
        let shown: Vec<String> = wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Code(c) = e { Some(crate::reveal::code_text(c)) } else { None }).collect();
        assert_eq!(shown, ["[Watermark A:Every page;DRAFT]", "[Watermark B:Odd pages;x]", "[Watermark B:Discontinue]"]);
    }

    /// While a header is edited nothing of the menus that led to it is on
    /// the screen, in both interfaces; Exit returns to the menu it came from
    /// (as in 5.1: Exit twice to be back in the document).
    #[test]
    fn menus_are_not_drawn_over_the_sub_editor() {
        fn screen(wp: &Wp) -> String {
            let mut g = Grid::new(80, 25, wp.theme.normal);
            wp.draw(&mut g);
            (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim_end().to_string() + "\n").collect()
        }
        // (5.1: Format, Page, Headers, Header A, Every Page; 6.2: Format,
        // Header/Footer/Watermark, Headers, Header A, All Pages)
        for (boxes, path, menu) in [(false, "2312", "Format: Page"), (true, "5111", "Header/Footer/Watermark")] {
            crate::dlg::set(boxes);
            let mut wp = Wp::new(80, 25);
            wp.input(Input::Func(Func::Format));
            keys(&mut wp, path);
            keys(&mut wp, "my header");
            let s = screen(&wp);
            assert!(s.contains("my header") && s.contains("Header A: Press Exit when done"), "{boxes}: {s}");
            assert!(!s.contains(menu) && !s.contains("Format") && !s.contains('║') && !s.contains("Headers"), "{boxes}: {s}");
            // a menu opened inside the header is drawn, the ones below still not
            wp.input(Input::Func(Func::Format));
            let s = screen(&wp);
            assert!(s.contains("Line") && s.matches('╔').count() == usize::from(boxes), "{boxes}: {s}");
            wp.input(Input::Func(Func::Cancel));
            wp.input(Input::Func(Func::Exit));
            assert!(screen(&wp).contains(menu), "{boxes}: {}", screen(&wp));
            while wp.has_screens() {
                wp.input(Input::Func(Func::Exit));
            }
            assert_eq!(wp.ed_ref().doc.els, vec![El::Code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: text("my header") })], "{boxes}");
            assert!(!screen(&wp).contains("my header"));
        }
        crate::dlg::set(false);
    }

    /// Cancel is Undelete in a note as in the text: the `[Note Num]` code
    /// deleted at the start of a footnote comes back with 1 Restore, and
    /// text deleted in the document can be restored in a header.
    #[test]
    fn undelete_in_sub_editors() {
        let mut wp = Wp::new(80, 25);
        // Ctrl-F7, 1 Footnote, 1 Create: the number first, the cursor behind it
        wp.input(Input::Func(Func::Footnote));
        keys(&mut wp, "11");
        let at = wp.ed_ref().doc.els.iter().position(crate::notes::is_num).expect("the number is there");
        // the cursor right behind the code
        wp.ed().cursor = at + 1;
        wp.input(Input::Func(Func::Backspace));
        if wp.has_screens() && wp.screens.len() > 1 {
            // (asked "Delete [Note Num]?")
            keys(&mut wp, "y");
        }
        assert!(!wp.ed_ref().doc.els.iter().any(crate::notes::is_num), "{:?}", wp.ed_ref().doc.els);
        wp.input(Input::Func(Func::Cancel));
        assert_eq!(wp.screens.len(), 2, "Undelete is open over the note");
        keys(&mut wp, "1");
        assert!(crate::notes::is_num(&wp.ed_ref().doc.els[at]), "{:?}", wp.ed_ref().doc.els);
        wp.input(Input::Func(Func::Exit));
        assert!(!wp.has_screens());
        // text deleted in the document, restored in a header
        keys(&mut wp, "abc");
        wp.input(Input::Func(Func::Backspace));
        wp.input(Input::Func(Func::Format));
        keys(&mut wp, "2312");
        wp.input(Input::Func(Func::Cancel));
        keys(&mut wp, "1");
        assert_eq!(wp.ed_ref().doc.els, text("c"));
        while wp.has_screens() {
            wp.input(Input::Func(Func::Exit));
        }
        assert!(wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::HeadFoot { els, .. }) if *els == text("c"))));
    }

    /// Per page: the watermark texts, and whether they come first and gray.
    fn marks(d: &Document) -> Vec<Vec<String>> {
        let l = layout(d, &MonoMetrics);
        crate::page::build_pages(d, &l, &MonoMetrics)
            .iter()
            .map(|p| {
                let n = p.runs.iter().take_while(|r| r.gray == crate::page::WATERMARK_GRAY).count();
                assert!(p.runs[n..].iter().all(|r| r.gray == 0), "watermark runs come before all others");
                p.runs[..n].iter().map(|r| r.text.iter().collect()).collect()
            })
            .collect()
    }

    #[test]
    fn watermark_is_behind_the_text_of_its_pages() {
        let wm = |which, occ, s: &str| El::Code(Code::HeadFoot { which, occ, els: text(s) });
        let page = |d: &mut Document, s: &str| {
            d.els.extend(text(s));
            d.els.push(El::Code(Code::HPg));
        };
        let mut d = Document::new();
        d.els.push(wm(4, Occurrence::Every, "ALL"));
        d.els.push(wm(5, Occurrence::Even, "EVEN"));
        d.els.push(El::Code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: text("Head") }));
        page(&mut d, "one");
        page(&mut d, "two");
        d.els.push(wm(4, Occurrence::Odd, "ODD"));
        page(&mut d, "three");
        page(&mut d, "four");
        d.els.push(wm(5, Occurrence::Discontinue, ""));
        page(&mut d, "five");
        d.els.extend(text("six"));
        assert_eq!(marks(&d), [vec!["ALL"], vec!["ALL", "EVEN"], vec!["ODD"], vec!["EVEN"], vec!["ODD"], vec![]] as [Vec<&str>; 6]);
        // it starts where the body starts on a page without a header, and
        // takes no room: the body is where it is without the watermark
        let body_y = |d: &Document| {
            let l = layout(d, &MonoMetrics);
            let p = crate::page::build_pages(d, &l, &MonoMetrics);
            p[0].runs.iter().find(|r| r.text.iter().collect::<String>() == "one").unwrap().y
        };
        let mut plain = Document::from_text("one");
        let y = body_y(&plain);
        plain.els.insert(0, wm(4, Occurrence::Every, "ALL"));
        assert_eq!(body_y(&plain), y);
        let l = layout(&plain, &MonoMetrics);
        let p = crate::page::build_pages(&plain, &l, &MonoMetrics);
        assert_eq!((p[0].runs[0].x, p[0].runs[0].y, p[0].runs[0].gray), (p[0].runs[1].x, y, crate::page::WATERMARK_GRAY));
    }
}
