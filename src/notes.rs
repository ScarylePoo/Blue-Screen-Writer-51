//! Ctrl-F7 Footnote/Endnote: 3 New Number, 4 Options, and Endnote
//! Placement.  The codes are `Fmt::NoteNum` (`[New Ftn Num:3]`),
//! `Fmt::NoteOpt` (`[Ftn Opt]`, `[End Opt]`) and `Fmt::EndPlace`
//! (`[Endnote Placement]`); this module holds the options, the numbers
//! and labels of the notes, what layout and printing ask about them, the
//! menus, and Word's `w:footnotePr` / `w:endnotePr`.
//!
//! A footnote that does not fit below its reference is split between
//! pages (layout.rs, `FootArea`): at least the "Amount of Note to Keep
//! Together" stays with the reference, the rest continues at the foot of
//! the following pages, with "(continued...)" / "(...continued)" when the
//! option asks for them.
//!
//! Where this program differs from 5.1: the options a document starts
//! with are the look notes always had here (the number of a footnote
//! behind a tab, 0.05" between footnotes, none between endnotes) rather
//! than 5.1's five blanks and 0.167".

use crate::doc::*;
use crate::fmt::Fmt;
use crate::fmtmenu::FormOnClose;
use crate::layout::Layout;
use crate::menus::{Edit, Form, Item};
use crate::screens::*;
use crate::ui::{Screen, Wp};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Footnote or endnote options (Ctrl-F7, 1 or 2, 4 Options).
#[derive(Clone, Debug, PartialEq)]
pub struct NoteOpts {
    /// Endnote options (`[End Opt]`).
    pub end: bool,
    /// Line spacing within a note, in hundredths (100 = single).
    pub within: u32,
    /// Space between two notes (WPU).
    pub between: i32,
    /// Amount of a note to keep together (WPU).
    pub keep: i32,
    /// Style for the number in the text and in the note: text with codes
    /// in brackets, `[Note Num]` standing for the number.
    pub text_style: String,
    pub note_style: String,
    /// Numbering method: 0 numbers, 1 letters, 2 characters.
    pub method: u8,
    /// The characters of method 2 (`*`: *, **, ***; `*+`: *, +, **, ++).
    pub chars: String,
    /// Footnote numbers start again on every page.
    pub per_page: bool,
    /// Line between text and footnotes: 0 none, 1 2-inch, 2 margin to margin.
    pub line: u8,
    /// Print "(continued...)" where a footnote is split.
    pub continued: bool,
    /// Footnotes at the bottom of the page (else right below the text).
    pub bottom: bool,
}

pub const METHODS: [&str; 3] = ["Numbers", "Letters", "Characters"];
pub const LINES: [&str; 3] = ["No Line", "2-inch Line", "Margin to Margin"];
const NUM: &str = "[Note Num]";

impl NoteOpts {
    /// The options a document starts with.
    pub fn new(end: bool) -> NoteOpts {
        NoteOpts {
            end,
            within: 100,
            between: if end { 0 } else { 60 },
            keep: 600,
            text_style: "[SUPRSCPT][Note Num][suprscpt]".into(),
            note_style: if end { "[Note Num]. ".into() } else { "[Tab][SUPRSCPT][Note Num][suprscpt] ".into() },
            method: 0,
            chars: "*".into(),
            per_page: false,
            line: 1,
            continued: false,
            bottom: true,
        }
    }

    /// Note number `n` as this method shows it: `3`, `c`, `***`.
    pub fn label(&self, n: u32) -> String {
        let n = n.max(1);
        match self.method {
            1 => {
                // a … z, aa, bb … (as Word counts letters)
                let c = (b'a' + ((n - 1) % 26) as u8) as char;
                std::iter::repeat_n(c, ((n - 1) / 26 + 1) as usize).collect()
            }
            2 => {
                let cs: Vec<char> = if self.chars.is_empty() { vec!['*'] } else { self.chars.chars().collect() };
                let c = cs[(n as usize - 1) % cs.len()];
                std::iter::repeat_n(c, (n as usize - 1) / cs.len() + 1).collect()
            }
            _ => n.to_string(),
        }
    }
}

/// A number style with the number filled in, as elements.
pub fn styled(style: &str, label: &str) -> Vec<El> {
    // (the codes of the Shift-F8 menus hold no values and change nothing)
    crate::ui::prompt_to_els(&crate::stylecodes::strip(style).replace(NUM, label))
}

// ======================================================= number in a note

/// The `[Note Num]` code in the text of a note: the note's number stands
/// there (as in 5.1, whose files hold it as code 0x8D).
pub const NUM_NAME: &str = "Note Num";
/// A note whose `[Note Num]` was deleted: it prints without a number.
/// (Internal: no file format is told about it but our own.)
const NO_NUM_NAME: &str = "\u{0}no note num";

pub fn num_code() -> El {
    El::Code(Code::Unknown { name: NUM_NAME.into(), data: vec![] })
}

pub fn is_num(e: &El) -> bool {
    matches!(e, El::Code(Code::Unknown { name, .. }) if name == NUM_NAME)
}

fn no_num_code() -> El {
    El::Code(Code::Unknown { name: NO_NUM_NAME.into(), data: vec![] })
}

fn is_no_num(e: &El) -> bool {
    matches!(e, El::Code(Code::Unknown { name, .. }) if name == NO_NUM_NAME)
}

/// The note holds its own number: a `[Note Num]` code somewhere in it, or
/// none at all because it was deleted.  Other notes (all a document had
/// before the number could be edited) get the "Style for Number in Note"
/// of the options put in front of them when they print.
pub fn own_number(els: &[El]) -> bool {
    els.iter().any(|e| is_num(e) || is_no_num(e))
}

/// The note with its number: the number in the style of the options in
/// front, or, in a note that holds its own number, in place of its
/// `[Note Num]`.
pub fn with_number(o: &NoteOpts, label: &str, els: &[El]) -> Vec<El> {
    if !own_number(els) {
        let mut v = styled(&o.note_style, label);
        v.extend(els.iter().cloned());
        return v;
    }
    let mut v = Vec::with_capacity(els.len() + 4);
    for e in els {
        if is_num(e) {
            v.extend(label.chars().map(El::Ch));
        } else if !is_no_num(e) {
            v.push(e.clone());
        }
    }
    v
}

/// A number style as elements, `[Note Num]` as the code.
pub fn style_els(style: &str) -> Vec<El> {
    let mut v = vec![];
    let style = crate::stylecodes::strip(style);
    for (j, part) in style.split(NUM).enumerate() {
        if j > 0 {
            v.push(num_code());
        }
        v.extend(crate::ui::prompt_to_els(part));
    }
    v
}

/// A note as its editing screen shows it (the number first, in the style
/// for the number in the note, as 5.1 shows it), and the place where its
/// text starts, for the cursor.
pub fn for_editing(o: &NoteOpts, els: &[El]) -> (Vec<El>, usize) {
    if !own_number(els) {
        let mut v = style_els(&o.note_style);
        let at = v.len();
        v.extend(els.iter().cloned());
        return (v, at);
    }
    let v: Vec<El> = els.iter().filter(|e| !is_no_num(e)).cloned().collect();
    let at = match v.iter().position(is_num) {
        Some(k) => k + 1 + v[k + 1..].iter().take_while(|e| matches!(e, El::Ch(' ') | El::Code(Code::AttrOff(_) | Code::Tab))).count(),
        None => 0,
    };
    (v, at)
}

/// A note back from its editing screen: one that starts with the style of
/// the options is kept without it (it follows the options, as all notes
/// did before); one without `[Note Num]` prints no number.
pub fn after_editing(o: &NoteOpts, mut els: Vec<El>) -> Vec<El> {
    let st = style_els(&o.note_style);
    if els.starts_with(&st) && !els[st.len()..].iter().any(is_num) {
        els.drain(..st.len());
    } else if !els.iter().any(is_num) {
        els.insert(0, no_num_code());
    }
    els
}

/// A note read from a file that holds its number (5.1, Word): the
/// `[Note Num]` at the very start, with only spaces, tabs and codes before
/// it, goes, with the attributes around it and (`space`) one space
/// after it; the note then follows the options.  A note with its number
/// elsewhere keeps it there, and one without prints none.
pub fn from_file(els: &mut Vec<El>, space: bool) {
    let Some(k) = els.iter().position(is_num) else {
        els.insert(0, no_num_code());
        return;
    };
    // (codes of the paragraph may come first)
    if !els[..k].iter().all(|e| matches!(e, El::Ch(' ') | El::Code(_)) && !matches!(e, El::Code(Code::HRt | Code::HPg) | El::Code(Code::AttrOff(_)))) {
        return;
    }
    let mut end = k + 1;
    while matches!(els.get(end), Some(El::Code(Code::AttrOff(a))) if els[..k].contains(&El::Code(Code::AttrOn(*a)))) {
        end += 1;
    }
    if space && els.get(end) == Some(&El::Ch(' ')) {
        end += 1;
    }
    // attributes that go on into the text stay, and codes of the paragraph
    let keep: Vec<El> = els[..k]
        .iter()
        .filter(|e| match e {
            El::Code(Code::AttrOn(a)) => !els[k..end].contains(&El::Code(Code::AttrOff(*a))),
            El::Code(Code::Tab) | El::Ch(_) => false,
            _ => true,
        })
        .cloned()
        .collect();
    els.splice(..end, keep);
}

/// The text of a footnote as it prints: line spacing, the number in its
/// style, the note.
pub fn foot_block(o: &NoteOpts, n: u32, els: &[El]) -> Vec<El> {
    // (a line spacing in the Initial Codes does not reach the note:
    // `layout::Starts::codes`)
    let mut v = vec![];
    if o.within != 100 {
        v.push(El::Code(Code::LineSpacing(o.within)));
    }
    v.extend(with_number(o, &o.label(n), els));
    // (no advance up or down in a note: it prints in the room the note
    // takes at the foot of the page, never off the paper)
    v.retain(|e| !matches!(e, El::Code(Code::Fmt(crate::fmt::Fmt::Adv(crate::fmt::Adv::Up | crate::fmt::Adv::Down | crate::fmt::Adv::ToLine, _)))));
    v
}

/// "Print Continued Message": the line below the part of a split footnote
/// (flush right) and the one above its continuation.
pub const CONT_BELOW: &str = "(continued...)";
pub const CONT_ABOVE: &str = "(...continued)";

/// One of the two continued messages as it prints.
pub fn cont_block(o: &NoteOpts, above: bool) -> Vec<El> {
    let mut v = vec![];
    if o.within != 100 {
        v.push(El::Code(Code::LineSpacing(o.within)));
    }
    if !above {
        v.push(El::Code(Code::FlushRight));
    }
    v.extend(if above { CONT_ABOVE } else { CONT_BELOW }.chars().map(El::Ch));
    v
}

/// The options in effect at every place of a document.
pub struct Ctx {
    first: [NoteOpts; 2],
    /// (element index of the code, options), footnotes and endnotes
    codes: [Vec<(usize, NoteOpts)>; 2],
}

impl Ctx {
    pub fn new(doc: &Document) -> Ctx {
        let mut first = [NoteOpts::new(false), NoteOpts::new(true)];
        for e in &doc.initial_codes {
            if let El::Code(Code::Fmt(Fmt::NoteOpt(o))) = e {
                first[o.end as usize] = (**o).clone();
            }
        }
        let mut codes = [vec![], vec![]];
        for (i, e) in doc.els.iter().enumerate() {
            if let El::Code(Code::Fmt(Fmt::NoteOpt(o))) = e {
                codes[o.end as usize].push((i, (**o).clone()));
            }
        }
        Ctx { first, codes }
    }

    /// `new` where the caller knows where the codes of `doc` stand
    /// (`layout::code_index`): only they are read.
    pub fn with_ix(doc: &Document, ix: &[usize]) -> Ctx {
        let mut c = Ctx::new(&Document { initial_codes: doc.initial_codes.clone(), ..Default::default() });
        for &i in ix {
            if let Some(El::Code(Code::Fmt(Fmt::NoteOpt(o)))) = doc.els.get(i) {
                c.codes[o.end as usize].push((i, (**o).clone()));
            }
        }
        c
    }
    fn of(&self, end: bool, idx: usize) -> &NoteOpts {
        let v = &self.codes[end as usize];
        match v.partition_point(|x| x.0 < idx) {
            0 => &self.first[end as usize],
            k => &v[k - 1].1,
        }
    }
    /// Footnote options in effect at element `idx`.
    pub fn foot(&self, idx: usize) -> &NoteOpts {
        self.of(false, idx)
    }
    /// Endnote options in effect at element `idx`.
    pub fn end(&self, idx: usize) -> &NoteOpts {
        self.of(true, idx)
    }
}

/// The options in effect at the cursor.
pub fn opts_at(doc: &Document, idx: usize, end: bool) -> NoteOpts {
    Ctx::new(doc).of(end, idx).clone()
}

// ============================================================ numbering

thread_local! {
    /// "Start Footnote Numbers each Page": the numbers of the footnotes,
    /// in the order of the document, for the layout being made (they are
    /// known only once the pages are).
    static PAGE_NUMS: RefCell<Option<Vec<u32>>> = const { RefCell::new(None) };
}

/// Numbers and reference marks of the notes of a document.
#[derive(Default)]
pub struct Numbering {
    /// Note element index → its number.
    pub nums: HashMap<usize, u32>,
    /// Note element index → the number as it stands in the text (the
    /// style for the number in text, filled in).
    pub marks: HashMap<usize, Vec<El>>,
}

/// Walk the notes: `page_of` (the page of an element) is given once the
/// pages are known; without it footnote numbers run through, or are the
/// ones of the pass before (`PAGE_NUMS`).
fn walk(doc: &Document, page_of: Option<&dyn Fn(usize) -> u32>, mut f: impl FnMut(usize, bool, u32, &NoteOpts)) -> bool {
    let given = if page_of.is_some() { None } else { PAGE_NUMS.with(|p| p.borrow().clone()) };
    let mut opts = [NoteOpts::new(false), NoteOpts::new(true)];
    let mut count = [0u32, 0u32];
    let apply = |e: &El, opts: &mut [NoteOpts; 2], count: &mut [u32; 2]| match e {
        El::Code(Code::Fmt(Fmt::NoteOpt(o))) => opts[o.end as usize] = (**o).clone(),
        El::Code(Code::Fmt(Fmt::NoteNum { end, n })) => count[*end as usize] = n.saturating_sub(1),
        _ => {}
    };
    for e in &doc.initial_codes {
        apply(e, &mut opts, &mut count);
    }
    let (mut seen, mut last_page, mut any_per_page) = (0usize, 0u32, false);
    for (i, e) in doc.els.iter().enumerate() {
        match e {
            El::Code(Code::Note { kind, .. }) => {
                let end = *kind == NoteKind::End;
                if !end {
                    if let Some(pg) = page_of.map(|p| p(i)) {
                        if opts[0].per_page && pg != last_page && last_page != 0 {
                            count[0] = 0;
                        }
                        last_page = pg;
                    }
                    any_per_page |= opts[0].per_page;
                }
                count[end as usize] += 1;
                if !end {
                    if let Some(n) = given.as_ref().and_then(|g| g.get(seen)) {
                        count[0] = *n;
                    }
                    seen += 1;
                }
                f(i, end, count[end as usize], &opts[end as usize]);
            }
            El::Code(Code::Fmt(Fmt::NoteNum { end: false, .. })) => {
                apply(e, &mut opts, &mut count);
                // (a new number counts on over the page break)
                last_page = 0;
            }
            e => apply(e, &mut opts, &mut count),
        }
    }
    any_per_page
}

/// The numbers of all notes, for layout.
pub fn numbering(doc: &Document) -> Numbering {
    let mut n = Numbering::default();
    walk(doc, None, |i, _, num, o| {
        n.nums.insert(i, num);
        n.marks.insert(i, styled(&o.text_style, &o.label(num)));
    });
    n
}

/// The number a note made at `at` gets (the number its editing screen
/// shows): the notes are counted with one more there, each on the page of
/// `l` it stands on.
pub fn number_for_new(doc: &Document, l: &Layout, at: usize, end: bool) -> u32 {
    let at = at.min(doc.els.len());
    let mut d = doc.clone();
    d.els.insert(at, El::Code(Code::Note { kind: if end { NoteKind::End } else { NoteKind::Foot }, els: vec![] }));
    let page_of = |i: usize| {
        let j = if i > at { i - 1 } else { i };
        if l.lines.is_empty() { 1 } else { l.lines[l.line_of(j).min(l.lines.len() - 1)].page }
    };
    let mut n = 1;
    walk(&d, Some(&page_of), |i, _, num, _| {
        if i == at {
            n = num;
        }
    });
    n
}

/// "Start Footnote Numbers each Page": lay the document out again when
/// the pages give the footnotes other numbers than they have.
pub fn with_page_numbers(doc: &Document, l: Layout, again: impl FnOnce() -> Layout) -> Layout {
    if PAGE_NUMS.with(|p| p.borrow().is_some()) || !doc.els.iter().chain(&doc.initial_codes).any(|e| matches!(e, El::Code(Code::Fmt(Fmt::NoteOpt(o))) if o.per_page && !o.end)) {
        return l;
    }
    let (mut want, mut differs) = (vec![], false);
    let page_of = |i: usize| l.lines[l.line_of(i)].page;
    walk(doc, Some(&page_of), |i, end, num, _| {
        if !end {
            differs |= l.note_nums.get(&i) != Some(&num);
            want.push(num);
        }
    });
    if !differs {
        return l;
    }
    PAGE_NUMS.with(|p| *p.borrow_mut() = Some(want));
    let l = again();
    PAGE_NUMS.with(|p| *p.borrow_mut() = None);
    l
}

// ============================================================= printing

/// The document as printed: the endnotes as text, at the
/// `[Endnote Placement]` codes that follow them (`place`) and what is
/// left — or all of them — at the end.  None: there are no endnotes.
pub fn print_document(doc: &Document, layout: &Layout, place: bool) -> Option<Document> {
    if !doc.els.iter().any(|e| matches!(e, El::Code(Code::Note { kind: NoteKind::End, .. }))) {
        return None;
    }
    let ctx = Ctx::new(doc);
    let mut d = doc.clone();
    let mut out: Vec<El> = Vec::with_capacity(doc.els.len() + 64);
    // line spacing and line height in effect (the notes may change them)
    let mut spacing = doc.init.line_spacing;
    let mut height: Option<i32> = None;
    for e in &doc.initial_codes {
        match e {
            El::Code(Code::LineSpacing(s)) => spacing = *s,
            El::Code(Code::Fmt(Fmt::LnHeight(h))) => height = *h,
            _ => {}
        }
    }
    // (endnotes print with the margins, font and justification of the
    // Initial Codes, whatever the text before them has, as 5.1 prints
    // them: measured, N1en1 and N1en2; what the text had comes back
    // behind them)
    let start: [Option<El>; 3] = {
        let first = |f: fn(&El) -> bool, own: El| crate::layout::nest_initial(doc).into_iter().rev().find(|e| f(e)).unwrap_or(own);
        [
            Some(first(|e| matches!(e, El::Code(Code::LRMargin { .. })), El::Code(Code::LRMargin { left: doc.init.left, right: doc.init.right }))),
            Some(first(|e| matches!(e, El::Code(Code::Font(_))), El::Code(Code::Font(doc.init.font.clone())))),
            Some(first(|e| matches!(e, El::Code(Code::Just(_))), El::Code(Code::Just(doc.init.justify)))),
        ]
    };
    let mut cur: [Option<El>; 3] = start.clone();
    let mut pending: Vec<usize> = vec![];
    // (an endnote behind an [End Opt] in the text: the margins, font and
    // attributes in force at that code, as 5.1 prints it: H4d10, H4e1,
    // H4e2; `layout::Starts`)
    let starts = crate::layout::Starts::new(doc);
    let emit = |out: &mut Vec<El>, pending: &mut Vec<usize>, spacing: u32, height: Option<i32>, cur: &[Option<El>; 3]| {
        let last = pending.len().saturating_sub(1);
        let back = !pending.is_empty();
        let mut now: [Option<El>; 3] = cur.clone();
        for (k, i) in pending.drain(..).enumerate() {
            let Some(El::Code(Code::Note { els, .. })) = doc.els.get(i) else { continue };
            let o = ctx.end(i);
            let n = layout.note_nums.get(&i).copied().unwrap_or(0);
            let own = starts.opt_before(i, true).unwrap_or(&[]);
            let mut want = start.clone();
            for e in own {
                match e {
                    El::Code(Code::LRMargin { .. }) => want[0] = Some(e.clone()),
                    El::Code(Code::Font(_)) => want[1] = Some(e.clone()),
                    _ => {}
                }
            }
            out.extend(want.iter().zip(&now).filter(|(w, c)| w != c).filter_map(|(w, _)| w.clone()));
            now = want;
            if o.within != spacing {
                out.push(El::Code(Code::LineSpacing(o.within)));
            }
            let attrs: Vec<&El> = own.iter().filter(|e| matches!(e, El::Code(Code::AttrOn(_)))).collect();
            out.extend(attrs.iter().map(|e| (*e).clone()));
            out.extend(with_number(o, &o.label(n), els));
            out.extend(attrs.iter().rev().filter_map(|e| if let El::Code(Code::AttrOn(a)) = e { Some(El::Code(Code::AttrOff(*a))) } else { None }));
            // an empty line as high as the space between two notes (a
            // line height counts from the line after its code)
            let gap = o.between > 0 && k < last;
            if gap {
                out.push(El::Code(Code::Fmt(Fmt::LnHeight(Some(o.between * 100 / spacing.max(1) as i32)))));
            }
            out.push(El::Code(Code::HRt));
            if o.within != spacing {
                out.push(El::Code(Code::LineSpacing(spacing)));
            }
            if gap {
                out.push(El::Code(Code::Fmt(Fmt::LnHeight(height))));
                out.push(El::Code(Code::HRt));
            }
        }
        if back {
            out.extend(now.iter().zip(cur).filter(|(s, c)| s != c).filter_map(|(_, c)| c.clone()));
        }
    };
    for (i, e) in doc.els.iter().enumerate() {
        match e {
            El::Code(Code::Note { kind: NoteKind::End, .. }) => pending.push(i),
            El::Code(Code::LineSpacing(s)) => spacing = *s,
            El::Code(Code::Fmt(Fmt::LnHeight(h))) => height = *h,
            El::Code(Code::LRMargin { .. }) => cur[0] = Some(e.clone()),
            El::Code(Code::Font(_)) => cur[1] = Some(e.clone()),
            El::Code(Code::Just(_)) => cur[2] = Some(e.clone()),
            El::Code(Code::Fmt(Fmt::EndPlace)) if place && !pending.is_empty() => {
                if !matches!(out.last(), None | Some(El::Code(Code::HRt | Code::HPg))) {
                    out.push(El::Code(Code::HRt));
                }
                out.push(e.clone());
                emit(&mut out, &mut pending, spacing, height, &cur);
                continue;
            }
            _ => {}
        }
        out.push(e.clone());
    }
    if !pending.is_empty() {
        if !matches!(out.last(), Some(El::Code(Code::HRt))) {
            out.push(El::Code(Code::HRt));
        }
        out.push(El::Code(Code::HRt));
        emit(&mut out, &mut pending, spacing, height, &cur);
    }
    d.els = out;
    Some(d)
}

/// For the files of other programs (Word, OpenDocument, RTF), which have
/// no `[Ftn Opt]` at a place of the text: the document with the
/// formatting a note takes from the options code in front of it
/// (`layout::Starts`: margins, font, attributes) written into the note
/// itself.  None: no note of the document has any.
pub fn for_export(doc: &Document) -> Option<Document> {
    // (also one that only a style brings: as `layout::Starts` and print)
    if !crate::layout::has_note_opt(doc) {
        return None;
    }
    let starts = crate::layout::Starts::new(doc);
    let mut out: Option<Document> = None;
    for (i, e) in doc.els.iter().enumerate() {
        let El::Code(Code::Note { kind, els }) = e else { continue };
        let Some(own) = starts.opt_before(i, *kind == NoteKind::End).filter(|o| !o.is_empty()) else { continue };
        let mut v: Vec<El> = own.to_vec();
        v.extend(els.iter().cloned());
        v.extend(own.iter().rev().filter_map(|e| if let El::Code(Code::AttrOn(a)) = e { Some(El::Code(Code::AttrOff(*a))) } else { None }));
        out.get_or_insert_with(|| doc.clone()).els[i] = El::Code(Code::Note { kind: *kind, els: v });
    }
    out
}

// ================================================================ menus

fn yn(b: bool) -> String {
    if b { "Yes".into() } else { "No".into() }
}

fn spacing_text(s: u32) -> String {
    let t = format!("{:.2}", s as f64 / 100.0);
    t.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Ctrl-F7, 1 Footnote or 2 Endnote, 3 New Number.
pub fn new_number(kind: NoteKind) -> Box<dyn Screen> {
    let end = kind == NoteKind::End;
    Prompt::new(if end { "Endnote number? " } else { "Footnote number? " }, "", move |wp, s| {
        match s?.trim().parse::<u32>() {
            Ok(n) if n >= 1 => {
                wp.ed().insert_format(Code::Fmt(Fmt::NoteNum { end, n }));
                wp.after_edit();
            }
            _ => wp.flash("ERROR: a number from 1 on"),
        }
        None
    })
}

/// Ctrl-F7, 1 Footnote or 2 Endnote, 4 Options: the settings in effect at
/// the cursor; leaving the screen puts one `[Ftn Opt]` / `[End Opt]` code
/// there if something was changed, or (5.1 interface) if no such code
/// stands in front of the cursor yet.
pub fn options(wp: &Wp, kind: NoteKind) -> Box<dyn Screen> {
    let end = kind == NoteKind::End;
    let was = opts_at(&wp.ed_ref().doc, wp.ed_ref().cursor, end);
    let st = Rc::new(RefCell::new(was.clone()));
    let item = |key: char, labels: Vec<&'static str>, value: Rc<dyn Fn(&NoteOpts) -> Vec<String>>, edit: Edit| {
        let s = st.clone();
        Item { key, labels, value: Rc::new(move |_| value(&s.borrow())), edit }
    };
    let fields = |f: fn(&mut NoteOpts, &[String])| {
        let s = st.clone();
        Edit::Fields(Rc::new(move |_, v| f(&mut s.borrow_mut(), &v)))
    };
    let yes_no = |f: fn(&mut NoteOpts, bool)| {
        let s = st.clone();
        Edit::YesNo(Rc::new(move |_, y| f(&mut s.borrow_mut(), y)))
    };
    let s5 = st.clone();
    let method = Edit::Choice(
        METHODS.to_vec(),
        Rc::new(move |wp, k| {
            s5.borrow_mut().method = k as u8;
            if k == 2 {
                let s = s5.clone();
                let cur = s5.borrow().chars.clone();
                wp.push(Prompt::new("Characters: ", &cur, move |_, t| {
                    let t: String = t?.chars().filter(|c| !c.is_whitespace()).take(5).collect();
                    if !t.is_empty() {
                        s.borrow_mut().chars = t;
                    }
                    None
                }));
            }
        }),
    );
    let s7 = st.clone();
    let mut items = vec![
        item(
            '1',
            if end { vec!["~Spacing Within Endnotes", "        Between Endnotes"] } else { vec!["~Spacing Within Footnotes", "        Between Footnotes"] },
            Rc::new(|o| vec![spacing_text(o.within), fmt_inches(o.between)]),
            fields(|o, v| {
                if let Some(x) = v[0].trim().replace(',', ".").parse::<f64>().ok().filter(|x| *x >= 0.5 && *x <= 10.0) {
                    o.within = (x * 100.0).round() as u32;
                }
                if let Some(b) = parse_measure(&v[1]).filter(|b| (0..=4800).contains(b)) {
                    o.between = b;
                }
            }),
        ),
        item(
            '2',
            vec![if end { "~Amount of Endnote to Keep Together" } else { "~Amount of Note to Keep Together" }],
            Rc::new(|o| vec![fmt_inches(o.keep)]),
            fields(|o, v| o.keep = parse_measure(&v[0]).filter(|k| *k >= 0).unwrap_or(o.keep)),
        ),
        item('3', vec![if end { crate::dlg::by_ui("Style for Numbers in ~Text", "S~tyle for Numbers in Text") } else { crate::dlg::by_ui("Style for Number in ~Text", "S~tyle for Number in Text") }], Rc::new(|o| vec![o.text_style.clone()]), style_edit(&st, false)),
        item('4', vec![if end { "Style for Numbers in ~Note" } else { "Style for Number in ~Note" }], Rc::new(|o| vec![o.note_style.clone()]), style_edit(&st, true)),
        item(
            '5',
            vec![if end { "Endnote Numbering ~Method" } else { "Footnote Numbering ~Method" }],
            Rc::new(|o| vec![if o.method == 2 { format!("Characters, {}", o.chars) } else { METHODS[o.method.min(2) as usize].into() }]),
            method,
        ),
    ];
    if !end {
        items.push(item('6', vec!["Start Footnote Numbers each ~Page"], Rc::new(|o| vec![yn(o.per_page)]), yes_no(|o, y| o.per_page = y)));
        items.push(item(
            '7',
            vec!["~Line Separating Text and Footnotes"],
            Rc::new(|o| vec![LINES[o.line.min(2) as usize].into()]),
            // (5.1: no letter for 2-inch Line)
            Edit::Choice(if crate::dlg::on() { LINES.to_vec() } else { vec![LINES[0], "~2-inch Line", LINES[2]] }, Rc::new(move |_, k| s7.borrow_mut().line = k as u8)),
        ));
        items.push(item('8', vec!["Print ~Continued Message"], Rc::new(|o| vec![yn(o.continued)]), yes_no(|o, y| o.continued = y)));
        items.push(item('9', vec!["Footnotes at ~Bottom of Page"], Rc::new(|o| vec![yn(o.bottom)]), yes_no(|o, y| o.bottom = y)));
    }
    // 6.2: 1 Spacing Between, 2 Amount to Keep Together, (footnotes) 3
    // Separator Line, 4 Restart Numbers each Page, 5 at Bottom of Page, 6
    // Print Continued Message, with OK and Cancel; what 6.2 has elsewhere
    // keeps a letter the box does not show (the Notes box opens the
    // styles with T and N, `dlg::chain`)
    if crate::dlg::on() {
        let keys = [('1', 'W'), ('3', 'T'), ('4', 'N'), ('5', 'M'), ('6', '4'), ('7', '3'), ('8', '6'), ('9', '5')];
        let mut v: Vec<Item> = items.into_iter().filter(|it| it.key != '2').collect();
        for it in v.iter_mut() {
            if let Some(k) = keys.iter().find(|k| k.0 == it.key) {
                it.key = k.1;
            }
            match it.key {
                '3' => {
                    it.labels = vec!["Footnote Separator ~Line..."];
                    it.value = Rc::new(|_| vec![]);
                }
                '4' => it.labels = vec!["Restart Footnote Numbers each ~Page"],
                '5' => it.labels = vec!["Footnotes at ~Bottom of Page"],
                '6' => it.labels = vec!["Print ~Continued Message"],
                'W' => it.labels = vec![if end { "Spacing ~Within Endnotes" } else { "Spacing ~Within Footnotes" }, "        Between"],
                _ => {}
            }
        }
        v.push(item(
            '1',
            vec![if end { "~Spacing Between Endnotes:" } else { "~Spacing Between Footnotes:" }],
            Rc::new(|o| vec![fmt_inches(o.between)]),
            fields(|o, v| {
                if let Some(b) = parse_measure(&v[0]).filter(|b| (0..=4800).contains(b)) {
                    o.between = b;
                }
            }),
        ));
        v.push(item(
            '2',
            vec![if end { "~Minimum Amount of Endnote to Keep Together:" } else { "~Amount of Footnote to Keep Together:" }],
            Rc::new(|o| vec![fmt_inches(o.keep)]),
            fields(|o, v| o.keep = parse_measure(&v[0]).filter(|k| *k >= 0).unwrap_or(o.keep)),
        ));
        v.sort_by_key(|it| (!it.key.is_ascii_digit(), it.key));
        items = v;
    }
    let mut form = Form::new(if end { "Endnote Options" } else { "Footnote Options" }, items);
    form.value_col = 44;
    // (6.2: Cancel takes back what the box changed)
    if crate::dlg::on() {
        let (s, was) = (st.clone(), was.clone());
        form.cancel = Some(Rc::new(move |_| *s.borrow_mut() = was.clone()));
    }
    let st2 = st.clone();
    FormOnClose::new(form, move |wp| {
        let now = st2.borrow().clone();
        // (5.1 puts a code in every time the screen is left; here, in
        // the 5.1 interface, the first one also when nothing was changed
        // — the notes behind it take the formatting in force at the code,
        // `layout::Starts` — and a further one only for a change; Esc
        // or a key that is no choice backs out and leaves none for nothing)
        // (not with Block on, where the code would go into the block,
        // and not in Initial Codes, where a code does nothing of the kind)
        let e = wp.ed_ref();
        let first = !crate::dlg::on() && crate::fmtmenu::left_by_exit() && e.block_anchor.is_none() && !crate::subedit::ignores_in_initial_codes(wp) && !e.doc.els[..e.cursor.min(e.doc.els.len())].iter().any(|x| matches!(x, El::Code(Code::Fmt(Fmt::NoteOpt(o))) if o.end == end));
        if now != was || first {
            wp.ed().insert_format(Code::Fmt(Fmt::NoteOpt(Box::new(now))));
        }
    })
}

/// The codes a style for the number can hold besides attributes, as the
/// prompt holds them (a private character), shows them, and the key that
/// puts them in.
const STYLE_CODES: &[(char, &str, Option<crate::keys::Func>)] = {
    use crate::keys::Func;
    &[
        ('\u{F51A0}', NUM, Some(Func::Footnote)),
        ('\u{F51A1}', "[Tab]", Some(Func::Tab)),
        ('\u{F51A2}', "[\u{2192}Indent]", Some(Func::Indent)),
        ('\u{F51A3}', "[\u{2192}Indent\u{2190}]", Some(Func::DblIndent)),
        ('\u{F51A4}', "[\u{2190}Mar Rel]", Some(Func::MarRel)),
        ('\u{F51A5}', "[ ]", Some(Func::HardSpace)),
        ('\u{F51A6}', "[-]", None),
        ('\u{F51A7}', "[Center]", Some(Func::Center)),
        ('\u{F51A8}', "[Flsh Rgt]", Some(Func::FlushRight)),
    ]
};

/// A style (`[SUPRSCPT][Note Num][suprscpt]`) as the prompt edits it.
fn style_to_prompt(style: &str) -> String {
    let mut t = style.to_string();
    for (c, name, _) in STYLE_CODES {
        t = t.replace(name, &c.to_string());
    }
    crate::ovrstk::parse(&crate::stylecodes::parse(&t))
}

/// … and back.
fn prompt_to_style(s: &str) -> String {
    let mut t = crate::ovrstk::reveal(s);
    for (c, name, _) in STYLE_CODES {
        t = t.replace(*c, name);
    }
    crate::stylecodes::reveal(&t)
}

/// 3 and 4, the styles for the number: text and codes, edited as in the
/// Overstrike prompt: Ctrl-F8 Size and Appearance, Bold and Underline,
/// the Tab, Indent, Center … keys for their codes, Ctrl-F7 for
/// `[Note Num]`.  A style must hold `[Note Num]`.
fn style_edit(st: &Rc<RefCell<NoteOpts>>, in_note: bool) -> Edit {
    let st = st.clone();
    Edit::Sub(Rc::new(move |_| {
        let (cur, end) = {
            let o = st.borrow();
            (if in_note { o.note_style.clone() } else { o.text_style.clone() }, o.end)
        };
        let title = match (in_note, end) {
            (false, false) => "Style for Number in Text",
            (true, false) => "Style for Number in Note",
            (false, true) => "Style for Numbers in Text",
            (true, true) => "Style for Numbers in Note",
        };
        let other = crate::ovrstk::Other { prompt: format!("{title}: "), title: title.into(), field: "Style: ".into(), codes: STYLE_CODES };
        let st = st.clone();
        Box::new(crate::ovrstk::OvrPrompt::other(&style_to_prompt(&cur), other, move |wp, v| {
            let t = prompt_to_style(&v?);
            if !t.contains(NUM) {
                wp.flash(&format!("ERROR: the style needs {NUM} (Ctrl-F7)"));
                return None;
            }
            let mut o = st.borrow_mut();
            *(if in_note { &mut o.note_style } else { &mut o.text_style }) = t;
            None
        })) as Box<dyn Screen>
    }))
}

/// Ctrl-F7, 3 Endnote Placement: "Restart endnote numbering? Yes (No)",
/// then `[Endnote Placement]` (and `[New End Num:1]`) with a hard page
/// behind it, as 5.1 puts them.
pub fn placement() -> Box<dyn Screen> {
    YesNo::new("Restart endnote numbering?", true, |wp, restart| {
        let e = wp.ed();
        e.insert_code(Code::Fmt(Fmt::EndPlace));
        if restart {
            e.insert_code(Code::Fmt(Fmt::NoteNum { end: true, n: 1 }));
        }
        e.insert_code(Code::HPg);
        wp.after_edit();
        None
    })
    // (5.1: Space answers as the default, measured)
    .space_answers()
}

// ================================================================= Word

/// The options another program can be told about a whole document: the
/// first options code of the kind, and the new number that stands before
/// the first note.
pub fn document_wide(doc: &Document, end: bool) -> (NoteOpts, u32) {
    let all = || doc.initial_codes.iter().chain(doc.els.iter());
    let o = all().find_map(|e| match e {
        El::Code(Code::Fmt(Fmt::NoteOpt(o))) if o.end == end => Some((**o).clone()),
        _ => None,
    });
    let mut start = 1;
    for e in all() {
        match e {
            El::Code(Code::Fmt(Fmt::NoteNum { end: x, n })) if *x == end => start = *n,
            El::Code(Code::Note { kind, .. }) if (*kind == NoteKind::End) == end => break,
            _ => {}
        }
    }
    (o.unwrap_or_else(|| NoteOpts::new(end)), start)
}

/// `w:footnotePr` and `w:endnotePr` of settings.xml: numbering method
/// (numbers, letters, symbols), first number, numbers restarting on each
/// page, footnotes at the bottom of the page or below the text.
pub fn settings_xml(doc: &Document) -> String {
    let fmt = |o: &NoteOpts| ["decimal", "lowerLetter", "chicago"][o.method.min(2) as usize];
    let start = |n: u32| if n > 1 { format!("<w:numStart w:val=\"{n}\"/>") } else { String::new() };
    let (f, fs) = document_wide(doc, false);
    let (e, es) = document_wide(doc, true);
    format!(
        "<w:footnotePr>{}<w:numFmt w:val=\"{}\"/>{}{}</w:footnotePr><w:endnotePr><w:numFmt w:val=\"{}\"/>{}</w:endnotePr>",
        if f.bottom { "" } else { "<w:pos w:val=\"beneathText\"/>" },
        fmt(&f),
        start(fs),
        if f.per_page { "<w:numRestart w:val=\"eachPage\"/>" } else { "" },
        fmt(&e),
        start(es)
    )
}

/// Reading another program's .docx: its footnote and endnote properties
/// as `[Ftn Opt]`, `[End Opt]` and new number codes at the top.
pub fn after_read(d: &mut Document, settings: Option<&str>) {
    let Some(xml) = settings else { return };
    let mut pre = vec![];
    for (tag, end) in [("w:footnotePr", false), ("w:endnotePr", true)] {
        let Some(a) = xml.find(&format!("<{tag}>")) else { continue };
        let Some(b) = xml[a..].find(&format!("</{tag}>")) else { continue };
        let part = &xml[a..a + b];
        let val = |name: &str| {
            let k = part.find(&format!("<w:{name} "))?;
            let rest = &part[k..part[k..].find('>')? + k];
            let v = rest.split("w:val=\"").nth(1)?;
            Some(v[..v.find('"')?].to_string())
        };
        let mut o = NoteOpts::new(end);
        match val("numFmt").as_deref() {
            Some("lowerLetter" | "upperLetter") => o.method = 1,
            Some("chicago") => o.method = 2,
            _ => {}
        }
        if !end {
            o.per_page = val("numRestart").as_deref() == Some("eachPage");
            o.bottom = val("pos").as_deref() != Some("beneathText");
        }
        if o != NoteOpts::new(end) {
            pre.push(El::Code(Code::Fmt(Fmt::NoteOpt(Box::new(o)))));
        }
        if let Some(n) = val("numStart").and_then(|v| v.parse::<u32>().ok()).map(|n| n.min(crate::fmtdocx::MAX_NUM)).filter(|n| *n > 1) {
            pre.push(El::Code(Code::Fmt(Fmt::NoteNum { end, n })));
        }
    }
    if !pre.is_empty() {
        d.els.splice(0..0, pre);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::{Func, Input};
    use crate::layout::{MonoMetrics, layout};

    fn code(f: Fmt) -> El {
        El::Code(Code::Fmt(f))
    }
    fn note(kind: NoteKind, t: &str) -> El {
        El::Code(Code::Note { kind, els: t.chars().map(El::Ch).collect() })
    }
    fn foot(t: &str) -> El {
        note(NoteKind::Foot, t)
    }
    fn endn(t: &str) -> El {
        note(NoteKind::End, t)
    }
    fn opt(end: bool, f: impl FnOnce(&mut NoteOpts)) -> El {
        let mut o = NoteOpts::new(end);
        f(&mut o);
        code(Fmt::NoteOpt(Box::new(o)))
    }
    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }
    fn page_text(p: &crate::page::Page) -> String {
        let mut runs: Vec<&crate::page::Run> = p.runs.iter().collect();
        runs.sort_by_key(|r| (r.y, r.x));
        runs.iter().map(|r| r.text.iter().collect::<String>()).collect::<Vec<_>>().join("|")
    }
    /// The numbers of the notes in document order.
    fn nums(d: &Document) -> Vec<u32> {
        let l = layout(d, &MonoMetrics);
        let mut v: Vec<(usize, u32)> = l.note_nums.iter().map(|(k, n)| (*k, *n)).collect();
        v.sort();
        v.into_iter().map(|x| x.1).collect()
    }
    fn printed(d: &Document) -> Vec<crate::page::Page> {
        let m = MonoMetrics;
        let l = layout(d, &m);
        match crate::page::print_document(d, &l) {
            Some(pd) => crate::page::build_pages(&pd, &layout(&pd, &m), &m),
            None => crate::page::build_pages(d, &l, &m),
        }
    }

    #[test]
    fn labels_and_reveal() {
        let mut o = NoteOpts::new(false);
        assert_eq!((o.label(1), o.label(12)), ("1".into(), "12".into()));
        o.method = 1;
        assert_eq!((o.label(1), o.label(26), o.label(27)), ("a".into(), "z".into(), "aa".into()));
        o.method = 2;
        assert_eq!((o.label(1), o.label(3)), ("*".into(), "***".into()));
        o.chars = "*+".into();
        assert_eq!((o.label(1), o.label(2), o.label(3), o.label(4)), ("*".into(), "+".into(), "**".into(), "++".into()));
        let r = |f: Fmt| crate::reveal::code_text(&Code::Fmt(f));
        assert_eq!(r(Fmt::NoteNum { end: false, n: 5 }), "[New Ftn Num:5]");
        assert_eq!(r(Fmt::NoteNum { end: true, n: 2 }), "[New End Num:2]");
        assert_eq!(r(Fmt::NoteOpt(Box::new(NoteOpts::new(false)))), "[Ftn Opt]");
        assert_eq!(r(Fmt::NoteOpt(Box::new(NoteOpts::new(true)))), "[End Opt]");
        assert_eq!(r(Fmt::EndPlace), "[Endnote Placement]");
        // through the stream of our own files, with every setting
        o.note_style = "  [BOLD][Note Num][bold]; | ".into();
        o.per_page = true;
        o.line = 2;
        o.bottom = false;
        o.between = 200;
        o.within = 150;
        for c in [Code::Fmt(Fmt::NoteOpt(Box::new(o))), Code::Fmt(Fmt::NoteNum { end: true, n: 7 }), Code::Fmt(Fmt::EndPlace)] {
            assert_eq!(crate::stream::str_to_code(&crate::stream::code_to_str(&c)), Some(c));
        }
    }

    #[test]
    fn new_number_and_method_in_the_layout() {
        let mut d = Document::from_text("ab");
        d.els = vec![El::Ch('a'), foot("one"), code(Fmt::NoteNum { end: false, n: 7 }), El::Ch('b'), foot("two"), endn("e1"), code(Fmt::NoteNum { end: true, n: 3 }), endn("e2"), foot("three")];
        assert_eq!(nums(&d), [1, 7, 1, 3, 8]);
        // the reference in the text: letters, in the style for the number in text
        d.els.insert(0, opt(false, |o| {
            o.method = 1;
            o.text_style = "([Note Num])".into();
        }));
        let l = layout(&d, &MonoMetrics);
        let line: String = l.lines[0].cells.iter().map(|c| c.ch).collect();
        assert_eq!(line, "a(a)b(g)13(h)");
        // … and so it prints, with the footnotes below in the style for the note
        let p = printed(&d);
        let t = page_text(&p[0]);
        assert!(t.contains("(a)") && t.contains("(g)") && t.contains("one") && t.contains("three"), "{t}");
        assert!(p[0].runs.iter().any(|r| r.text.iter().collect::<String>() == "h" && r.attrs.has(Attr::Superscript)), "{t}");
    }

    #[test]
    fn numbers_start_again_on_each_page() {
        let mut d = Document::new();
        d.els.push(opt(false, |o| o.per_page = true));
        for t in ["a", "b"] {
            d.els.push(El::Ch('x'));
            d.els.push(foot(t));
        }
        d.els.push(El::Code(Code::HPg));
        for t in ["c", "d", "e"] {
            d.els.push(El::Ch('y'));
            d.els.push(foot(t));
        }
        assert_eq!(nums(&d), [1, 2, 1, 2, 3]);
        let p = printed(&d);
        assert!(page_text(&p[1]).contains("1| c|2| d|3| e"), "{}", page_text(&p[1]));
        assert!(page_text(&p[0]).contains("1| a|2| b"), "{}", page_text(&p[0]));
        // without the option they run through
        d.els.remove(0);
        assert_eq!(nums(&d), [1, 2, 3, 4, 5]);
    }

    #[test]
    fn footnote_options_change_the_page() {
        let base = |f: fn(&mut NoteOpts)| {
            let mut d = Document::from_text("Text");
            d.els.insert(0, opt(false, f));
            d.els.push(foot("first note"));
            d.els.push(foot("second note"));
            printed(&d).remove(0)
        };
        let y_of = |p: &crate::page::Page, t: &str| p.runs.iter().find(|r| r.text.iter().collect::<String>().contains(t)).map(|r| r.y).unwrap_or_else(|| panic!("no {t}: {}", page_text(p)));
        let plain = base(|_| {});
        // the separator: 2 inches, none, from margin to margin
        assert_eq!(plain.rules.iter().map(|r| r.2).collect::<Vec<_>>(), [2400]);
        assert!(base(|o| o.line = 0).rules.is_empty());
        let wide = base(|o| o.line = 2);
        assert_eq!(wide.rules[0].2, wide.width - 2400);
        // more room between the notes (and below the last one)
        let apart = base(|o| o.between = 600);
        assert_eq!(y_of(&plain, "second note") - y_of(&apart, "second note"), 540);
        assert_eq!(y_of(&apart, "second note") - y_of(&apart, "first note"), 200 + 600);
        assert_eq!(y_of(&plain, "second note") - y_of(&plain, "first note"), 200 + 60);
        // not at the bottom of the page: right below the text
        let below = base(|o| o.bottom = false);
        assert!(y_of(&plain, "first note") > 9000 && y_of(&below, "first note") < 2500, "{} {}", y_of(&plain, "first note"), y_of(&below, "first note"));
        // the style for the number in the note
        let styled = base(|o| o.note_style = "Note [Note Num]: ".into());
        assert!(page_text(&styled).contains("Note 1: first note"), "{}", page_text(&styled));
    }

    #[test]
    fn endnotes_print_at_the_placement() {
        let mut d = Document::from_text("One");
        d.els.push(endn("first end"));
        d.els.push(El::Code(Code::HRt));
        d.els.push(code(Fmt::EndPlace));
        d.els.push(code(Fmt::NoteNum { end: true, n: 1 }));
        d.els.push(El::Code(Code::HPg));
        d.els.extend(Document::from_text("Two").els);
        d.els.push(endn("second end"));
        assert_eq!(nums(&d), [1, 1]);
        let p = printed(&d);
        assert_eq!(p.len(), 2);
        let (a, b) = (page_text(&p[0]), page_text(&p[1]));
        assert!(a.contains("1. first end") && !a.contains("second"), "{a}");
        assert!(b.contains("Two") && b.contains("1. second end") && !b.contains("first"), "{b}");
        // without the code: all at the end of the document
        d.els.retain(|e| *e != code(Fmt::EndPlace));
        let p = printed(&d);
        let (a, b) = (page_text(&p[0]), page_text(&p[1]));
        assert!(!a.contains("first end") && b.contains("1. first end") && b.contains("1. second end"), "{a}\n{b}");
        // endnote options: letters, a style, room between the notes
        d.els.insert(0, opt(true, |o| {
            o.method = 1;
            o.note_style = "[Note Num]) ".into();
            o.between = 400;
        }));
        let p = printed(&d);
        let b = page_text(&p[1]);
        assert!(b.contains("a) first end") && b.contains("a) second end"), "{b}");
        let y = |t: &str| p[1].runs.iter().find(|r| r.text.iter().collect::<String>().contains(t)).unwrap().y;
        assert_eq!(y("second end") - y("first end"), 200 + 400);
    }

    #[test]
    fn the_menus_make_the_codes() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        for boxes in [false, true] {
            crate::dlg::set(boxes);
            let (f, e) = if boxes { ("1", "3") } else { ("1", "2") };
            let mut wp = Wp::new(80, 25);
            keys(&mut wp, "x");
            // Ctrl-F7, 1 Footnote, 3 New Number
            wp.input(Input::Func(Func::Footnote));
            keys(&mut wp, &format!("{f}34"));
            wp.input(Input::Func(Func::Enter));
            assert_eq!(wp.ed_ref().doc.els[1], code(Fmt::NoteNum { end: false, n: 4 }));
            // Ctrl-F7, 2 Endnote, 3 New Number
            wp.input(Input::Func(Func::Footnote));
            keys(&mut wp, &format!("{e}312"));
            wp.input(Input::Func(Func::Enter));
            assert_eq!(wp.ed_ref().doc.els[2], code(Fmt::NoteNum { end: true, n: 12 }));
            // Ctrl-F7, 1 Footnote, 4 Options: the screen
            wp.input(Input::Func(Func::Footnote));
            keys(&mut wp, &format!("{f}4"));
            let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
            wp.draw(&mut g);
            let s: String = (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>() + "\n").collect();
            let wants: &[&str] = if boxes {
                // (6.2's box: its six items; the rest keeps a letter)
                &["Footnote Options", "1. Spacing Between Footnotes:", "2. Amount of Footnote to Keep Together:", "3. Footnote Separator Line...", "4. [ ] Restart Footnote Numbers each Page", "5. [X] Footnotes at Bottom of Page", "6. [ ] Print Continued Message", "OK      Cancel"]
            } else {
                &["Footnote Options", "Spacing Within Footnotes", "Between Footnotes", "Amount of Note to Keep Together", "Style for Number in Text", "Style for Number in Note", "Footnote Numbering Method", "Start Footnote Numbers each Page", "Line Separating Text and Footnotes", "Print Continued Message", "Footnotes at Bottom of Page", "2-inch Line", "Numbers"]
            };
            for want in wants {
                assert!(s.contains(want), "no {want} ({boxes}) in\n{s}");
            }
            // 5 Method: 2 Letters; 6 each Page: Yes; 7 Line: 3 Margin to Margin; 9 Bottom: No; 1 spacing
            // (6.2: M Method, 4 each Page, 3 Separator Line, 5 Bottom, W spacing)
            keys(&mut wp, if boxes { "m2433" } else { "526y739n" });
            if boxes {
                keys(&mut wp, "5");
                assert!(screen(&wp).join("\n").contains("4. [X] Restart") && screen(&wp).join("\n").contains("5. [ ] Footnotes at Bottom"), "{}", screen(&wp).join("\n"));
            }
            keys(&mut wp, if boxes { "w1.5" } else { "11.5" });
            wp.input(Input::Func(Func::Enter));
            keys(&mut wp, "0.2");
            wp.input(Input::Func(Func::Enter));
            wp.input(Input::Func(Func::Exit));
            assert!(!wp.has_screens());
            let want = opt(false, |o| {
                o.method = 1;
                o.per_page = true;
                o.line = 2;
                o.bottom = false;
                o.within = 150;
                o.between = 240;
            });
            assert_eq!(wp.ed_ref().doc.els[3], want, "{boxes}");
            // looked at again and left: no second code
            wp.input(Input::Func(Func::Footnote));
            keys(&mut wp, &format!("{f}4"));
            wp.input(Input::Func(Func::Exit));
            assert_eq!(wp.ed_ref().doc.els.len(), 4);
            // Endnote Options: the first five only; 5 Method, 3 Characters, "+"
            wp.input(Input::Func(Func::Footnote));
            keys(&mut wp, &format!("{e}4"));
            let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
            wp.draw(&mut g);
            let s: String = (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>() + "\n").collect();
            // (6.2: its two items; M the Method it keeps without showing it)
            assert!(s.contains("Endnote Options") && s.contains(if boxes { "2. Minimum Amount of Endnote to Keep Together:" } else { "Endnote Numbering Method" }) && !s.contains("Bottom of Page"), "{s}");
            keys(&mut wp, if boxes { "m3+" } else { "53+" });
            wp.input(Input::Func(Func::Enter));
            wp.input(Input::Func(Func::Exit));
            assert_eq!(wp.ed_ref().doc.els[4], opt(true, |o| {
                o.method = 2;
                o.chars = "+".into();
            }));
            // Ctrl-F7, 3 Endnote Placement (6.x: 4), Yes
            wp.input(Input::Func(Func::Footnote));
            keys(&mut wp, if boxes { "4" } else { "3" });
            assert_eq!(wp.message, None);
            keys(&mut wp, "y");
            assert_eq!(wp.ed_ref().doc.els[5..], [code(Fmt::EndPlace), code(Fmt::NoteNum { end: true, n: 1 }), El::Code(Code::HPg)]);
            // … and No: without the new number
            wp.input(Input::Func(Func::Footnote));
            keys(&mut wp, if boxes { "4n" } else { "3n" });
            assert_eq!(wp.ed_ref().doc.els[8..], [code(Fmt::EndPlace), El::Code(Code::HPg)]);
        }
        crate::dlg::set(false);
    }

    #[test]
    fn docx_both_ways() {
        let mut d = Document::from_text("Text");
        d.els.insert(0, opt(false, |o| {
            o.method = 1;
            o.per_page = true;
            o.bottom = false;
            o.between = 300;
            o.note_style = "[Note Num]) ".into();
        }));
        d.els.insert(1, code(Fmt::NoteNum { end: false, n: 3 }));
        d.els.insert(2, opt(true, |o| o.method = 2));
        d.els.insert(3, code(Fmt::NoteNum { end: true, n: 2 }));
        d.els.push(foot("a note"));
        d.els.push(endn("an endnote"));
        d.els.push(code(Fmt::EndPlace));
        d.els.push(El::Code(Code::HRt));
        // our own file: exactly the codes
        let r = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
        assert_eq!(r.els, d.els);
        // for Word: footnote and endnote properties
        let (xml, f) = crate::docx::tests::as_foreign(&d);
        assert!(xml.contains("<w:footnotePr><w:pos w:val=\"beneathText\"/><w:numFmt w:val=\"lowerLetter\"/><w:numStart w:val=\"3\"/><w:numRestart w:val=\"eachPage\"/></w:footnotePr>"), "{xml}");
        assert!(xml.contains("<w:endnotePr><w:numFmt w:val=\"chicago\"/><w:numStart w:val=\"2\"/></w:endnotePr>"), "{xml}");
        // from Word: what its properties say (not this program's own styles and spacing)
        let want = [
            opt(false, |o| {
                o.method = 1;
                o.per_page = true;
                o.bottom = false;
            }),
            code(Fmt::NoteNum { end: false, n: 3 }),
            opt(true, |o| o.method = 2),
            code(Fmt::NoteNum { end: true, n: 2 }),
        ];
        assert_eq!(f.els[..4], want);
        assert_eq!(nums(&f), [3, 2]);
        // a document without such codes: nothing is added
        let plain = Document::from_text("Text");
        let (xml, f) = crate::docx::tests::as_foreign(&plain);
        assert!(xml.contains("<w:footnotePr><w:numFmt w:val=\"decimal\"/></w:footnotePr><w:endnotePr><w:numFmt w:val=\"decimal\"/></w:endnotePr>"), "{xml}");
        assert!(!f.els.iter().any(|e| matches!(e, El::Code(Code::Fmt(Fmt::NoteOpt(_) | Fmt::NoteNum { .. })))));
    }

    // ------------------------------------------------- split footnotes
    // (MonoMetrics: lines 0.167" = 200 high, 54 on a page between the
    // margins 1200 and 12000; the separator takes 300, a note 60 below)

    use crate::layout::{DRow, NotePiece, PageBreak};

    /// A footnote of `n` lines "n0", "n1", …
    fn long_note(n: usize) -> El {
        let mut els = vec![];
        for i in 0..n {
            if i > 0 {
                els.push(El::Code(Code::HRt));
            }
            els.extend(format!("n{i}").chars().map(El::Ch));
        }
        El::Code(Code::Note { kind: NoteKind::Foot, els })
    }
    /// `lines` lines of text "t0", "t1", … with `notes` behind line `at`
    /// (from 0); returns the document and the indices of the notes.
    fn text_with(lines: usize, at: usize, notes: Vec<El>) -> (Document, Vec<usize>) {
        let mut d = Document::new();
        let mut idx = vec![];
        for i in 0..lines {
            if i > 0 {
                d.els.push(El::Code(Code::HRt));
            }
            d.els.extend(format!("t{i}").chars().map(El::Ch));
            if i == at {
                for n in &notes {
                    idx.push(d.els.len());
                    d.els.push(n.clone());
                }
            }
        }
        (d, idx)
    }
    fn piece(el: usize, from: usize, to: usize, last: bool) -> NotePiece {
        NotePiece { el, from, to, last }
    }
    /// The page (from 1) and base line of the run with exactly this text.
    fn find(p: &[crate::page::Page], t: &str) -> Vec<(u32, i32, i32)> {
        p.iter().flat_map(|pg| pg.runs.iter().filter(|r| r.text.iter().collect::<String>().trim() == t).map(|r| (pg.number, r.x, r.y))).collect()
    }
    /// Pages of the text lines "t<i>".
    fn text_pages(d: &Document, l: &Layout) -> Vec<u32> {
        l.lines.iter().filter(|x| d.els[x.start..x.end].iter().any(|e| matches!(e, El::Ch(_)))).map(|x| x.page).collect()
    }

    #[test]
    fn a_footnote_that_fits_stays_whole() {
        let (d, k) = text_with(10, 4, vec![long_note(3)]);
        let l = layout(&d, &MonoMetrics);
        assert_eq!((l.pages, &l.page_notes), (1, &vec![vec![piece(k[0], 0, 3, true)]]));
        let p = printed(&d);
        // three lines and the room below them above the bottom margin; the
        // base line 160 below the top of a line; the separator above
        assert_eq!(find(&p, "n0").iter().map(|x| (x.0, x.2)).collect::<Vec<_>>(), [(1, 12000 - 660 + 160)]);
        assert_eq!(find(&p, "n2").iter().map(|x| (x.0, x.2)).collect::<Vec<_>>(), [(1, 12000 - 660 + 560)]);
        assert_eq!(p[0].rules, [(1200, 12000 - 660 - 150, 2400, 8)]);
        // the last line of text that has room for its whole note below
        // it (900 for 4 lines and the separator): the text of the page
        // ends with it
        let (d, k) = text_with(60, 47, vec![long_note(4)]);
        let l = layout(&d, &MonoMetrics);
        assert_eq!(l.page_notes, [vec![piece(k[0], 0, 4, true)], vec![]]);
        assert_eq!(text_pages(&d, &l).iter().filter(|p| **p == 1).count(), 48);
        // one line later the note has not the room of the amount to keep
        // together (0.5" = 3 lines; 1 line is left): the reference goes
        // to the next page with all of its note
        let (d, k) = text_with(60, 51, vec![long_note(4)]);
        let l = layout(&d, &MonoMetrics);
        assert_eq!(l.page_notes, [vec![], vec![piece(k[0], 0, 4, true)]]);
        assert_eq!(text_pages(&d, &l).iter().filter(|p| **p == 1).count(), 51);
    }

    #[test]
    fn a_long_footnote_is_split_between_two_pages() {
        // 40 lines of text end at 9200; the note of 20 lines (4000) has
        // 12000 - 9200 - 300 = 2500: 12 lines, the other 8 on page 2
        let (mut d, k) = text_with(60, 39, vec![long_note(20)]);
        let l = layout(&d, &MonoMetrics);
        assert_eq!(l.pages, 2);
        assert_eq!(l.page_notes, [vec![piece(k[0], 0, 12, false)], vec![piece(k[0], 12, 20, true)]]);
        // the text of page 1 ends with the line of the reference
        let tp = text_pages(&d, &l);
        assert_eq!((tp[39], tp[40], tp.iter().filter(|p| **p == 1).count()), (1, 2, 40));
        let p = printed(&d);
        // (the first line: a tab and the raised number in front)
        assert_eq!(find(&p, "n0"), [(1, 1872, 9600 + 160)]);
        assert_eq!(find(&p, "n11"), [(1, 1200, 9600 + 11 * 200 + 160)]);
        // page 2: 8 lines and the room below them; the separator on both
        assert_eq!(find(&p, "n12"), [(2, 1200, 12000 - 1660 + 160)]);
        assert_eq!(find(&p, "n19"), [(2, 1200, 12000 - 1660 + 7 * 200 + 160)]);
        assert_eq!((&p[0].rules, &p[1].rules), (&vec![(1200, 9600 - 150, 2400, 8)], &vec![(1200, 12000 - 1660 - 150, 2400, 8)]));
        assert!(find(&p, CONT_BELOW).is_empty() && find(&p, CONT_ABOVE).is_empty());
        assert_eq!(find(&p, "t40"), [(2, 1200, 1200 + 160)]);

        // with the continued messages: a line less on page 1, the message
        // flush right below it; page 2 starts with the other message
        d.els.insert(0, opt(false, |o| o.continued = true));
        let k = k[0] + 1;
        let l = layout(&d, &MonoMetrics);
        assert_eq!(l.page_notes, [vec![piece(k, 0, 11, false)], vec![piece(k, 11, 20, true)]]);
        let p = printed(&d);
        assert_eq!(find(&p, "n10"), [(1, 1200, 9600 + 10 * 200 + 160)]);
        assert_eq!(find(&p, CONT_BELOW), [(1, 9000 - 14 * 120, 9600 + 11 * 200 + 160)]);
        let top = 12000 - (200 + 9 * 200 + 60);
        assert_eq!(find(&p, CONT_ABOVE), [(2, 1200, top + 160)]);
        assert_eq!(find(&p, "n11"), [(2, 1200, top + 200 + 160)]);
        assert_eq!(p[1].rules, [(1200, top - 150, 2400, 8)]);
        assert_eq!(text_pages(&d, &l).iter().filter(|p| **p == 1).count(), 40);
    }

    #[test]
    fn the_amount_to_keep_together_moves_the_reference() {
        // behind line 50 the note has 12000 - 11200 - 300 = 500: 2 lines,
        // less than 0.5" (3 lines): the line goes to page 2
        let (mut d, k) = text_with(60, 49, vec![long_note(20)]);
        let l = layout(&d, &MonoMetrics);
        assert_eq!(l.page_notes, [vec![], vec![piece(k[0], 0, 20, true)]]);
        let tp = text_pages(&d, &l);
        assert_eq!((tp[48], tp[49]), (1, 2));
        // 0.3" to keep together: 2 lines are enough
        d.els.insert(0, opt(false, |o| o.keep = 360));
        let k = k[0] + 1;
        let l = layout(&d, &MonoMetrics);
        assert_eq!(l.page_notes, [vec![piece(k, 0, 2, false)], vec![piece(k, 2, 20, true)]]);
        let tp = text_pages(&d, &l);
        assert_eq!((tp[49], tp[50]), (1, 2));
        // a note shorter than the amount is never split
        let (d, k) = text_with(60, 50, vec![long_note(2)]);
        let l = layout(&d, &MonoMetrics);
        assert_eq!(l.page_notes, [vec![], vec![piece(k[0], 0, 2, true)]]);
    }

    #[test]
    fn a_footnote_over_three_pages() {
        // behind the first line: 51 lines of the note on page 1; page 2
        // takes one line of text and 51 of the note; the rest on page 3
        let (d, k) = text_with(3, 0, vec![long_note(120)]);
        let l = layout(&d, &MonoMetrics);
        assert_eq!(l.pages, 3);
        assert_eq!(l.page_notes, [vec![piece(k[0], 0, 51, false)], vec![piece(k[0], 51, 102, false)], vec![piece(k[0], 102, 120, true)]]);
        assert_eq!(text_pages(&d, &l), [1, 2, 3]);
        let p = printed(&d);
        assert_eq!(find(&p, "n50"), [(1, 1200, 1800 + 50 * 200 + 160)]);
        assert_eq!(find(&p, "n51"), [(2, 1200, 1800 + 160)]);
        assert_eq!(find(&p, "n101"), [(2, 1200, 1800 + 50 * 200 + 160)]);
        assert_eq!(find(&p, "n102"), [(3, 1200, 12000 - (18 * 200 + 60) + 160)]);
        assert_eq!(p.iter().map(|x| x.rules.len()).collect::<Vec<_>>(), [1, 1, 1]);
        // no text left for it: the rest of the note has pages of its own
        let (d, k) = text_with(1, 0, vec![long_note(120)]);
        let l = layout(&d, &MonoMetrics);
        assert_eq!(l.page_notes, [vec![piece(k[0], 0, 51, false)], vec![piece(k[0], 51, 103, false)], vec![piece(k[0], 103, 120, true)]]);
        assert_eq!((l.pages, l.lines.iter().map(|x| x.page).max()), (3, Some(1)));
        let p = printed(&d);
        assert_eq!(p.len(), 3);
        assert_eq!(find(&p, "n51"), [(2, 1200, 1600 + 160)]);
        assert_eq!(find(&p, "n119"), [(3, 1200, 12000 - 60 - 200 + 160)]);
    }

    #[test]
    fn the_last_of_two_footnotes_is_split() {
        let (mut d, k) = text_with(60, 39, vec![long_note(3), long_note(20)]);
        let l = layout(&d, &MonoMetrics);
        // 2500 of room: the first note 660, 9 lines of the second
        assert_eq!(l.page_notes, [vec![piece(k[0], 0, 3, true), piece(k[1], 0, 9, false)], vec![piece(k[1], 9, 20, true)]]);
        let p = printed(&d);
        let top = 12000 - (660 + 1800);
        assert_eq!(find(&p, "n0").iter().map(|x| (x.0, x.2)).collect::<Vec<_>>(), [(1, top + 160), (1, top + 660 + 160)]);
        assert_eq!(find(&p, "n8").iter().map(|x| (x.0, x.2)).collect::<Vec<_>>(), [(1, top + 660 + 8 * 200 + 160)]);
        assert_eq!(find(&p, "n9").iter().map(|x| (x.0, x.2)).collect::<Vec<_>>(), [(2, 12000 - (11 * 200 + 60) + 160)]);
        assert_eq!(text_pages(&d, &l).iter().filter(|p| **p == 1).count(), 40);
        // a footnote of the next page stands below the continuation
        let at = d.els.len();
        d.els.push(long_note(1));
        let l = layout(&d, &MonoMetrics);
        assert_eq!(l.page_notes[1], [piece(k[1], 9, 20, true), piece(at, 0, 1, true)]);
        // "Footnotes at Bottom of Page: No": each part right below the text
        d.els.truncate(at);
        d.els.insert(0, opt(false, |o| o.bottom = false));
        let p = printed(&d);
        assert_eq!(find(&p, "n0").iter().map(|x| (x.0, x.2)).collect::<Vec<_>>(), [(1, 9200 + 300 + 160), (1, 9200 + 300 + 660 + 160)]);
        assert_eq!(find(&p, "n9").iter().map(|x| (x.0, x.2)).collect::<Vec<_>>(), [(2, 1200 + 20 * 200 + 300 + 160)]);
        assert_eq!((p[0].rules[0].1, p[1].rules[0].1), (9200 + 150, 1200 + 20 * 200 + 150));
    }

    #[test]
    fn the_edit_screen_breaks_the_page_where_print_does() {
        let (d, _) = text_with(60, 39, vec![long_note(20)]);
        let l = layout(&d, &MonoMetrics);
        // [SPg] behind the line of the reference, and nowhere else
        let brk: Vec<usize> = l.lines.iter().enumerate().filter(|(_, x)| x.break_after == Some(PageBreak::Soft)).map(|(i, _)| i).collect();
        assert_eq!(brk, [39]);
        let rows: Vec<usize> = l.drows.iter().enumerate().filter(|(_, r)| matches!(r, DRow::Break(_))).map(|(i, _)| i).collect();
        assert_eq!(rows, [40]);
        // every line of text prints on the page the layout has it on
        let p = printed(&d);
        for (i, pg) in text_pages(&d, &l).iter().enumerate() {
            assert_eq!(find(&p, &format!("t{i}")).iter().map(|x| x.0).collect::<Vec<_>>(), [*pg], "t{i}");
        }
        // … and the status line counts so
        let mut wp = Wp::new(80, 25);
        wp.ed().doc = d.clone();
        wp.ed().relayout();
        let at = l.lines[40].start;
        wp.ed().cursor = at;
        let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        let status: String = (0..80).map(|c| g.get(c, 24).unwrap().ch).collect();
        assert!(status.contains("Pg 2 Ln 1\""), "{status}");
    }

    #[test]
    fn page_mode_maps_a_document_with_a_split_footnote() {
        let (d, _) = text_with(45, 39, vec![long_note(20)]);
        let mut wp = Wp::new(80, 25);
        wp.settings.screen_view = "page".into();
        wp.ed().doc = d;
        wp.ed().relayout();
        assert_eq!(wp.ed_ref().layout.pages, 2);
        let n = wp.ed_ref().doc.els.len();
        let mut pages = std::collections::BTreeSet::new();
        for i in 0..=n {
            let p = crate::pagemode::pos_of(&wp, i);
            let j = crate::pagemode::index_at(&wp, p.page, p.x, p.y + p.h / 2).expect("a place");
            assert_eq!(crate::pagemode::pos_of(&wp, j), p, "index {i} came back as {j}");
            assert!(wp.ed_ref().doc.els[i.min(j)..i.max(j)].iter().all(|e| matches!(e, El::Code(_))), "index {i} came back as {j}");
            pages.insert(p.page);
        }
        assert_eq!(pages.into_iter().collect::<Vec<_>>(), [0, 1]);
        // the place behind the reference is on page 1, the next line on
        // page 2 at the top margin; a click into the footnotes of page 1
        // finds the text above them
        let l = wp.ed_ref().layout.lines.clone();
        assert_eq!(crate::pagemode::pos_of(&wp, l[39].end - 1).page, 0);
        let p = crate::pagemode::pos_of(&wp, l[40].start);
        assert_eq!((p.page, p.y), (1, 1200));
        let k = crate::pagemode::index_at(&wp, 0, 1200, 11000).unwrap();
        assert_eq!(wp.ed_ref().layout.line_of(k), 39);
    }

    // ------------------------------------------------- the number in a note

    fn screen(wp: &Wp) -> Vec<String> {
        let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim_end().to_string()).collect()
    }
    fn text_of(els: &[El]) -> String {
        els.iter().filter_map(|e| if let El::Ch(c) = e { Some(*c) } else { None }).collect()
    }
    /// The text of the footnote area of the first page (below the line).
    fn foot_area(d: &Document) -> String {
        let p = printed(d).remove(0);
        let line_y = p.rules.first().map(|r| r.1).unwrap_or(0);
        let mut runs: Vec<&crate::page::Run> = p.runs.iter().filter(|r| r.y > line_y).collect();
        runs.sort_by_key(|r| (r.y, r.x));
        runs.iter().map(|r| r.text.iter().collect::<String>()).collect::<Vec<_>>().join("|")
    }

    /// Issue 1 and 3: the editing screen of a note starts with its number
    /// (the `[Note Num]` code in the style for the number in the note), the
    /// cursor right after it; the note is kept as before and prints its
    /// number once.  Ctrl-F7 puts a deleted number back.
    #[test]
    fn the_note_screen_shows_the_number() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        for boxes in [false, true] {
            crate::dlg::set(boxes);
            let mut wp = Wp::new(80, 25);
            keys(&mut wp, "Maria");
            wp.ed().insert_code(Code::Note { kind: NoteKind::Foot, els: vec![] });
            wp.ed().insert_code(Code::HRt);
            keys(&mut wp, "Text");
            // Ctrl-F7, 1 Footnote, 1 Create: number 2 (one note before)
            wp.input(Input::Func(Func::Footnote));
            keys(&mut wp, "11");
            let st = style_els(&NoteOpts::new(false).note_style);
            assert_eq!((wp.ed_ref().doc.els.clone(), wp.ed_ref().cursor), (st.clone(), st.len()), "{boxes}");
            let s = screen(&wp);
            assert_eq!(s[boxes as usize].trim(), "2", "{boxes}: {s:?}");
            assert!(s.iter().any(|l| l.contains("Footnote:  Press ")), "{boxes}: {s:?}");
            keys(&mut wp, "second");
            assert_eq!(screen(&wp)[boxes as usize].trim(), "2 second", "{boxes}");
            wp.input(Input::Func(Func::Exit));
            assert!(!wp.has_screens(), "{boxes}: {:?}", screen(&wp));
            // kept as notes always were: the text, the number from the options
            let d = wp.ed_ref().doc.clone();
            assert_eq!(d.els.last(), Some(&foot("second")), "{boxes}");
            assert!(foot_area(&d).ends_with("2| second"), "{boxes}: {}", foot_area(&d));
            // 2 Edit: the cursor at the start of the text, after the number
            wp.ed().cursor = 0;
            wp.input(Input::Func(Func::Footnote));
            keys(&mut wp, "12");
            wp.input(Input::Func(Func::Enter));
            assert_eq!(wp.ed_ref().cursor, st.len(), "{boxes}");
            assert_eq!(screen(&wp)[boxes as usize].trim(), "1", "{boxes}");
            keys(&mut wp, "first");
            // the number deleted: the note prints none
            let at = wp.ed_ref().doc.els.iter().position(is_num).unwrap();
            wp.ed().cursor = at + 1;
            wp.input(Input::Func(Func::Backspace));
            // ("Delete [Note Num]? No (Yes)", as for any code deleted without Reveal Codes)
            assert!(screen(&wp).iter().any(|l| l.contains("Delete [Note Num]?")), "{boxes}: {:?}", screen(&wp));
            keys(&mut wp, "y");
            assert!(!wp.ed_ref().doc.els.iter().any(is_num), "{boxes}");
            wp.input(Input::Func(Func::Exit));
            let d = wp.ed_ref().doc.clone();
            let Some(El::Code(Code::Note { els, .. })) = d.els.get(5) else { panic!("{:?}", d.els) };
            assert!(own_number(els) && text_of(els).ends_with("first"), "{boxes}: {els:?}");
            let fa = foot_area(&d);
            assert!(fa.contains("first") && !fa.contains('1') && fa.contains("2| second"), "{boxes}: {fa}");
            // … and put back with Ctrl-F7, 1 Footnote, where the cursor is
            wp.ed().cursor = 0;
            wp.input(Input::Func(Func::Footnote));
            keys(&mut wp, "12");
            wp.input(Input::Func(Func::Enter));
            assert_eq!(wp.ed_ref().cursor, 0, "{boxes}");
            assert_eq!(screen(&wp)[boxes as usize].trim(), "first", "{boxes}");
            // (5.1: Ctrl-F7 in a note puts the number in at once, as 5.1 does;
            // 6.x asks Footnote or Endnote)
            wp.input(Input::Func(Func::Footnote));
            if boxes {
                keys(&mut wp, "1");
            }
            assert_eq!(screen(&wp)[boxes as usize].trim(), "1     first", "{boxes}");
            wp.input(Input::Func(Func::Exit));
            assert!(!wp.has_screens(), "{boxes}");
            let fa = foot_area(&wp.ed_ref().doc);
            assert!(fa.starts_with("1") && fa.contains("first") && fa.contains("2| second"), "{boxes}: {fa}");
            // the same text with the number in its style again: a plain note
            let mut els = st.clone();
            els.extend(text_of(&[]).chars().map(El::Ch));
            els.extend("x".chars().map(El::Ch));
            assert_eq!(after_editing(&NoteOpts::new(false), els), vec![El::Ch('x')]);
        }
        crate::dlg::set(false);
    }

    /// Issue 2: "Footnote number?" offers and takes the number as it
    /// prints; where the numbers start again on each page the note with
    /// that number at or after the cursor is edited.
    #[test]
    fn edit_finds_the_number_as_printed() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        for boxes in [false, true] {
            crate::dlg::set(boxes);
            let mut wp = Wp::new(80, 25);
            let mut d = Document::new();
            d.els.push(opt(false, |o| o.per_page = true));
            for t in ["a", "b"] {
                d.els.push(El::Ch('x'));
                d.els.push(foot(t));
            }
            d.els.push(El::Code(Code::HPg));
            let page2 = d.els.len();
            for t in ["c", "d", "e"] {
                d.els.push(El::Ch('y'));
                d.els.push(foot(t));
            }
            d.els.push(code(Fmt::NoteNum { end: false, n: 20 }));
            d.els.push(foot("f"));
            wp.ed().doc = d;
            wp.ed().relayout();
            let edit = |wp: &mut Wp, cursor: usize, typed: Option<&str>| -> (String, String) {
                wp.ed().cursor = cursor;
                wp.input(Input::Func(Func::Footnote));
                keys(wp, "12");
                let prompt = screen(wp).join("\n");
                if let Some(t) = typed {
                    keys(wp, t);
                }
                wp.input(Input::Func(Func::Enter));
                let note = text_of(&wp.ed_ref().doc.els).trim().to_string();
                if wp.has_screens() {
                    wp.input(Input::Func(Func::Exit));
                }
                (prompt, note)
            };
            // on page 2, footnote 3 is "e" (not the third note of the document)
            let (prompt, note) = edit(&mut wp, page2, Some("3"));
            let offered = |n: u32| if boxes { format!("║  {n} ") } else { format!("Footnote number? {n}") };
            assert!(prompt.contains(&offered(1)), "{boxes}: {prompt}");
            assert_eq!(note, "e", "{boxes}");
            // 2 from the top is "b", from page 2 "d"
            assert_eq!(edit(&mut wp, 0, Some("2")).1, "b", "{boxes}");
            assert_eq!(edit(&mut wp, page2, Some("2")).1, "d", "{boxes}");
            // past the last 1: back to the top
            assert_eq!(edit(&mut wp, page2 + 3, Some("1")).1, "a", "{boxes}");
            // the new number: 20, offered and found
            let (prompt, note) = edit(&mut wp, page2 + 6, None);
            assert!(prompt.contains(&offered(20)), "{boxes}: {prompt}");
            assert_eq!(note, "f", "{boxes}");
            // a number no note has
            let (_, note) = edit(&mut wp, 0, Some("9"));
            assert_eq!(note, text_of(&wp.ed_ref().doc.els), "{boxes}");
            assert!(!wp.has_screens() && wp.message.as_deref().is_some_and(|m| m.contains("Not found")), "{boxes}: {:?}", wp.message);
            // nothing was changed
            assert!(!wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::Note { els, .. }) if own_number(els))), "{boxes}");
        }
        crate::dlg::set(false);
    }

    /// Issue 4: the styles for the number take attribute codes (Ctrl-F8,
    /// F6, F8) and codes such as [Tab]; they show in the text, the note,
    /// and in print.
    #[test]
    fn number_styles_take_codes() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        for boxes in [false, true] {
            crate::dlg::set(boxes);
            let mut wp = Wp::new(80, 25);
            wp.input(Input::Func(Func::Footnote));
            keys(&mut wp, "14");
            // 3 Style for Number in Text: italic around it (Ctrl-F8, Appearance, Italic), bold too (F6)
            // (6.2: T, a letter its box does not show)
            keys(&mut wp, if boxes { "t" } else { "3" });
            let s = screen(&wp);
            assert!(s.iter().any(|l| l.contains("[SUPRSCPT][Note Num][suprscpt]")), "{boxes}: {s:?}");
            let italic = if boxes { "34" } else { "24" };
            wp.input(Input::Func(Func::Home));
            wp.input(Input::Func(Func::Font));
            keys(&mut wp, italic);
            wp.input(Input::Func(Func::Bold));
            wp.input(Input::Func(Func::End));
            wp.input(Input::Func(Func::Bold));
            wp.input(Input::Func(Func::Font));
            keys(&mut wp, italic);
            assert!(screen(&wp).iter().any(|l| l.contains("[Note Num][suprscpt][bold][italc]")), "{boxes}: {:?}", screen(&wp));
            wp.input(Input::Func(Func::Enter));
            // 4 Style for Number in Note: [Tab], the number (Ctrl-F7), ". "
            keys(&mut wp, if boxes { "n" } else { "4" });
            wp.input(Input::Func(Func::Home));
            wp.input(Input::Func(Func::DelEol));
            wp.input(Input::Func(Func::Tab));
            wp.input(Input::Func(Func::Footnote));
            keys(&mut wp, ". ");
            wp.input(Input::Func(Func::Enter));
            // a style without the number is not taken
            keys(&mut wp, if boxes { "n" } else { "4" });
            wp.input(Input::Func(Func::Home));
            wp.input(Input::Func(Func::DelEol));
            keys(&mut wp, "x");
            wp.input(Input::Func(Func::Enter));
            assert!(wp.message.as_deref().is_some_and(|m| m.contains("[Note Num]")), "{boxes}: {:?}", wp.message);
            wp.input(Input::Func(Func::Exit));
            assert!(!wp.has_screens(), "{boxes}");
            let want = opt(false, |o| {
                o.text_style = "[ITALC][BOLD][SUPRSCPT][Note Num][suprscpt][bold][italc]".into();
                o.note_style = "[Tab][Note Num]. ".into();
            });
            assert_eq!(wp.ed_ref().doc.els, [want], "{boxes}");
            // a note: its number on the note screen as the style says
            keys(&mut wp, "Text");
            wp.input(Input::Func(Func::Footnote));
            keys(&mut wp, "11");
            assert_eq!(screen(&wp)[boxes as usize].trim(), "1.", "{boxes}");
            keys(&mut wp, "Note");
            wp.input(Input::Func(Func::Exit));
            // in the text: italic, bold and superscript
            let l = &wp.ed_ref().layout;
            let c = l.lines[0].cells.iter().find(|c| c.ch == '1').expect("the number");
            assert!(c.attrs.has(Attr::Italic) && c.attrs.has(Attr::Bold) && c.attrs.has(Attr::Superscript), "{boxes}");
            // in print
            let d = wp.ed_ref().doc.clone();
            let p = printed(&d).remove(0);
            let r = p.runs.iter().find(|r| r.text.iter().collect::<String>() == "1").expect("the number");
            assert!(r.attrs.has(Attr::Italic) && r.attrs.has(Attr::Bold) && r.attrs.has(Attr::Superscript), "{boxes}");
            assert!(foot_area(&d).contains("1. Note"), "{boxes}: {}", foot_area(&d));
        }
        crate::dlg::set(false);
    }

    /// A note that holds its own number keeps it in our files, .docx (also
    /// as Word reads it) and .wp5; plain notes stay plain.
    #[test]
    fn the_number_in_a_note_in_files() {
        let mut d = Document::from_text("Text");
        let mid: Vec<El> = [vec![El::Ch('S'), El::Ch(' '), El::Code(Code::AttrOn(Attr::Bold)), num_code(), El::Code(Code::AttrOff(Attr::Bold))], " here".chars().map(El::Ch).collect()].concat();
        d.els.push(El::Code(Code::Note { kind: NoteKind::Foot, els: mid.clone() }));
        d.els.push(foot("plain"));
        let mut none = vec![];
        none.extend("none".chars().map(El::Ch));
        let none = after_editing(&NoteOpts::new(false), none);
        d.els.push(El::Code(Code::Note { kind: NoteKind::Foot, els: none.clone() }));
        d.els.push(El::Code(Code::HRt));
        let fa = foot_area(&d);
        assert!(fa.contains("S |1| here") && fa.contains("2| plain") && fa.contains("none") && !fa.contains('3'), "{fa}");
        // ours
        let r = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
        assert_eq!(r.els, d.els);
        // Word: the number mark where the number stands
        let (xml, f) = crate::docx::tests::as_foreign(&d);
        assert_eq!(xml.matches("<w:footnoteRef/>").count(), 2, "{xml}");
        let notes: Vec<Vec<El>> = f.els.iter().filter_map(|e| if let El::Code(Code::Note { els, .. }) = e { Some(els.clone()) } else { None }).collect();
        assert_eq!(notes.len(), 3);
        assert!(notes[0].iter().any(is_num) && text_of(&notes[0]) == "S  here", "{:?}", notes[0]);
        assert_eq!(notes[1], "plain".chars().map(El::Ch).collect::<Vec<_>>());
        // (a note without a number comes back numbered from Word's file)
        assert_eq!(text_of(&notes[2]), "none");
        // 5.1
        let w = crate::wp5::read(&crate::wp5w::write(&d)).unwrap();
        let notes: Vec<Vec<El>> = w.els.iter().filter_map(|e| if let El::Code(Code::Note { els, .. }) = e { Some(els.clone()) } else { None }).collect();
        assert_eq!(notes, [mid, "plain".chars().map(El::Ch).collect(), none]);
    }
}
