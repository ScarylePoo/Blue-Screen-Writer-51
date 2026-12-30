//! Editing nested text (footnotes, endnotes, headers, footers, comments,
//! initial codes) on its own screen, exactly like WP 5.1: the normal editor
//! with a title such as "Footnote:  Press Exit when done" on the status line.

use crate::doc::*;
use crate::editor::Editor;
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::screens::*;
use crate::ui::{Outcome, Screen, Wp};

/// What a sub-editor edits.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SubKind {
    /// A footnote or endnote.
    Note,
    /// A header, footer or watermark.
    HeadFoot,
    /// Initial Codes (of the document or of Setup): Ctrl-F7 gives the
    /// note menu for New Number, Options and Endnote Placement.
    Initial,
    /// The codes of a style.
    Style,
    /// Anything else (a comment, a box's text, Delay Codes …).
    Other,
}

impl SubKind {
    /// The kind a title stands for (for the callers that give only a title).
    pub fn of_title(title: &str) -> SubKind {
        match title {
            "Footnote" | "Endnote" => SubKind::Note,
            "Header" | "Footer" | "Watermark" => SubKind::HeadFoot,
            "Style" => SubKind::Style,
            t if (0..crate::doc::HF_KINDS as u8).any(|w| crate::doc::hf_name(w) == t) => SubKind::HeadFoot,
            _ => SubKind::Other,
        }
    }
}

pub struct SubEdit {
    saved: Option<Editor>,
    title: String,
    /// The text of a footnote or endnote (Ctrl-F7 puts its number in).
    note: bool,
    /// A footnote, endnote, header, footer or watermark stays open in its
    /// document when another one is switched to (`Wp::switch_to`).
    kind: SubKind,
    /// Not part of the document (Setup's Initial Codes, the macro editor,
    /// an envelope's addresses): nothing of the document is shared with it,
    /// and leaving it neither changes nor marks the document.
    apart: bool,
    on_done: Option<Box<dyn FnOnce(&mut Wp, Vec<El>)>>,
    /// The text as it was opened: a header or footer left unchanged can
    /// always be left (`Func::Exit`), however high.
    orig: Vec<El>,
}

/// The titles of the sub-editors that edit nothing of the document.
fn apart_title(title: &str) -> bool {
    title == SETUP_INITIAL || title.starts_with("Envelope") || title.starts_with("Macro")
}

/// The title of Setup's Initial Codes (for all new documents).
pub const SETUP_INITIAL: &str = "Initial Codes (all new documents)";

impl SubEdit {
    /// Does it stay open in its document across a switch?
    pub fn suspendable(&self) -> bool {
        matches!(self.kind, SubKind::Note | SubKind::HeadFoot)
    }

    /// Is its text a part of the document that Save does not save (a note,
    /// a header, a comment, a box's text; the real 5.1 and 6.2 save nothing
    /// there)?  In a style's codes 5.1 asks for a name (measured).
    fn unsaved(&self) -> bool {
        self.suspendable() || self.kind == SubKind::Other && !self.apart
    }

    /// The file name of the text kept aside (the document's).
    pub fn doc_path(&self) -> Option<std::path::PathBuf> {
        self.saved.as_ref().and_then(|s| s.path.clone())
    }

    pub fn sub_kind(&self) -> SubKind {
        self.kind
    }

    /// Exchange the text kept aside (the document's) with `e`: done when
    /// the sub-editor is put aside by a switch and when it comes back (and
    /// for the timed copies, `Wp::maybe_backup`).  True when exchanged.
    pub fn trade_doc(&mut self, e: &mut Editor) -> bool {
        match self.saved.as_mut() {
            Some(s) => {
                // (what belongs to the whole document, as the one in front has it)
                if !self.apart {
                    share(&e.doc, &mut s.doc);
                }
                std::mem::swap(s, e);
                true
            }
            None => false,
        }
    }

    /// Exchange the text kept aside with `e` as they are, nothing shared
    /// (`Wp::maybe_backup`, which shares what belongs to the document
    /// itself).  True when exchanged.
    pub fn swap_saved(&mut self, e: &mut Editor) -> bool {
        match self.saved.as_mut() {
            Some(s) => {
                std::mem::swap(s, e);
                true
            }
            None => false,
        }
    }

    /// Leave without the text: the document comes back as it was.
    pub fn abandon(&mut self, wp: &mut Wp) {
        let Some(saved) = self.saved.take() else { return };
        let sub = std::mem::replace(&mut wp.docs[wp.cur], saved);
        wp.ed().undelete = sub.undelete;
        self.on_done = None;
        wp.after_edit();
    }

    /// Is this the text of a comment?
    pub fn is_comment(&self) -> bool {
        self.title == crate::comments::TITLE
    }

    /// Has the text changed since it was opened?
    pub fn changed(&self, wp: &Wp) -> bool {
        wp.ed_ref().doc.els != self.orig
    }

    /// The text kept aside: the document's in the first sub-editor, the
    /// text of the sub-editor below in the others.
    pub fn saved_doc(&self) -> Option<&Document> {
        self.saved.as_ref().map(|s| &s.doc)
    }

    /// The editor kept aside (see `saved_doc`): the styles of the
    /// document are changed in it too (`border62::chain_mut`).
    pub(crate) fn saved_editor(&self) -> Option<&Editor> {
        self.saved.as_ref()
    }
    pub(crate) fn saved_editor_mut(&mut self) -> Option<&mut Editor> {
        self.saved.as_mut()
    }

    /// Does it edit something that is no part of the document (Setup's
    /// Initial Codes, the macro editor, an envelope)?
    pub fn is_apart(&self) -> bool {
        self.apart
    }

    /// Initial Codes, a footnote or endnote, a header, footer or
    /// watermark: no header, footer or watermark can be made in it (5.1
    /// ignores the items).
    pub fn takes_no_headers(&self) -> bool {
        self.kind == SubKind::Initial || self.suspendable()
    }
}

/// Switch (Shift-F3), or Home and a digit, in a footnote, endnote,
/// header, footer or watermark (the sub-editor in front, no block on): the
/// note stays open in its document and the other document comes up, as in
/// 5.1 and 6.2.  True: the key was taken (also when refused, with the
/// message).
pub fn switch_key(wp: &mut Wp, i: &Input) -> bool {
    if !wp.screens.last().and_then(|s| s.sub_edit()).is_some_and(|s| s.suspendable()) || wp.ed_ref().block_anchor.is_some() {
        return false;
    }
    let to = match i {
        Input::Func(Func::Switch) if wp.home_count == 0 => wp.prev,
        Input::Char(c @ '1'..='9') if wp.home_count > 0 => {
            wp.home_count = 0;
            *c as usize - '1' as usize
        }
        _ => return false,
    };
    let _ = wp.switch_to(to);
    true
}

/// The sub-editor in front of the current document, if any (menus over it count).
pub fn current(wp: &Wp) -> Option<&SubEdit> {
    wp.screens.iter().rev().find_map(|s| s.sub_edit())
}

/// 5.1 interface, in Initial Codes (of the document or of Setup): the
/// items 5.1 ignores there (Create of a graphics box, measured on the real
/// 5.1) do nothing.
pub fn ignores_in_initial_codes(wp: &Wp) -> bool {
    !crate::dlg::on() && current(wp).is_some_and(|s| s.kind == SubKind::Initial)
}

thread_local! {
    /// A key of the sub-editor is being handled by the edit screen: the
    /// screen itself is off the stack meanwhile (`Wp::in_sub_editor`).
    static IN_KEY: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// The same, of a footnote, endnote, header, footer or watermark.
    static IN_NOTE_KEY: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// The same, of a style's codes or Initial Codes.
    /// … of a sub-editor whose text is not saved (`SubEdit::unsaved`).
    static IN_PART_KEY: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static IN_CODES_KEY: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Is a style's codes screen or Initial Codes open (or something opened
/// inside one)?  The Style list cannot be changed from there: the codes
/// go back into the style (or the initial codes) on Exit.
pub fn style_list_fixed(wp: &Wp) -> bool {
    IN_CODES_KEY.with(|c| c.get() > 0) || wp.screens.iter().any(|s| s.sub_edit().is_some_and(|s| matches!(s.kind, SubKind::Style | SubKind::Initial)))
}

/// What the status line says when another document is asked for from a
/// sub-editor that is no footnote, endnote, header, footer or watermark
/// (a style's codes, Initial Codes, a comment, a box's text, the macro
/// editor …).
pub const SCREEN_OPEN: &str = "Exit this screen first (F7)";

/// The refusal for the sub-editor in front: `ui::SUB_EDITOR_OPEN` in a
/// note or header (and for one that waits in another document),
/// `SCREEN_OPEN` in the others.
pub fn open_msg(wp: &Wp) -> &'static str {
    // (the one handing a key to the edit screen is off the stack meanwhile)
    let note = if handling_key() { IN_NOTE_KEY.with(|c| c.get() > 0) } else { current(wp).is_none_or(|s| s.suspendable()) };
    if note {
        crate::ui::SUB_EDITOR_OPEN
    } else {
        SCREEN_OPEN
    }
}

/// Is a key of a sub-editor being handled right now?
pub fn handling_key() -> bool {
    IN_KEY.with(|c| c.get() > 0)
}

/// Is the text being edited a footnote, endnote, header, footer or
/// watermark, a comment or a box's text (or something opened inside one)?  What saves the document
/// saves nothing then (5.1 and 6.2: the note's text is no document); a
/// block is saved as in the text.
pub fn note_in_front(wp: &Wp) -> bool {
    IN_PART_KEY.with(|c| c.get() > 0) || wp.screens.iter().any(|s| s.sub_edit().is_some_and(|s| s.unsaved()))
}

/// What the edit screen does with a key of the sub-editor.
fn edit_key(wp: &mut Wp, i: Input, note: bool, codes: bool, part: bool) {
    struct Done(bool, bool, bool);
    impl Drop for Done {
        fn drop(&mut self) {
            IN_KEY.with(|c| c.set(c.get().saturating_sub(1)));
            if self.0 {
                IN_NOTE_KEY.with(|c| c.set(c.get().saturating_sub(1)));
            }
            if self.1 {
                IN_CODES_KEY.with(|c| c.set(c.get().saturating_sub(1)));
            }
            if self.2 {
                IN_PART_KEY.with(|c| c.set(c.get().saturating_sub(1)));
            }
        }
    }
    IN_KEY.with(|c| c.set(c.get() + 1));
    if note {
        IN_NOTE_KEY.with(|c| c.set(c.get() + 1));
    }
    if codes {
        IN_CODES_KEY.with(|c| c.set(c.get() + 1));
    }
    if part {
        IN_PART_KEY.with(|c| c.set(c.get() + 1));
    }
    let _done = Done(note, codes, part);
    wp.edit_input(i);
}

/// Open the sub-editor with `els`; `on_done` receives the edited elements
/// when the user presses Exit.  What it edits follows from the title
/// ("Footnote", "Header A" …); `open_kind` names it.
pub fn open(wp: &mut Wp, title: &str, els: Vec<El>, reveal: bool, on_done: impl FnOnce(&mut Wp, Vec<El>) + 'static) {
    open_kind(wp, title, SubKind::of_title(title), els, reveal, on_done)
}

/// `open` with the kind of text named.
pub fn open_kind(wp: &mut Wp, title: &str, kind: SubKind, els: Vec<El>, reveal: bool, on_done: impl FnOnce(&mut Wp, Vec<El>) + 'static) {
    let at = els.len();
    open_at(wp, title, els, reveal, None, at, kind, on_done);
}

/// What belongs to the whole document and not to its text: the text
/// opened in a sub-editor has it too (a style created or changed in a
/// footnote is the document's, the style list shows the document's
/// styles …), and it goes back into the document with the text.  Not
/// Track Changes: the marks are made in the document's own text only
/// (Accept, Reject, Next Change and Compare work on that; a note's text,
/// a style's codes or Initial Codes get no marks).
pub(crate) fn share(from: &Document, to: &mut Document) {
    to.init = from.init.clone();
    to.initial_codes = from.initial_codes.clone();
    to.summary = from.summary.clone();
    to.id = from.id.clone();
    to.password = from.password.clone();
    to.styles = from.styles.clone();
    to.line_defs = from.line_defs.clone();
    to.deco_defs = from.deco_defs.clone();
    to.fill_defs = from.fill_defs.clone();
    to.box_styles = from.box_styles.clone();
    to.opts = from.opts.clone();
    to.sup_words = from.sup_words.clone();
    to.key = from.key.clone();
    // (`file_path` follows the editor's own name, `Editor::relayout`)
}

#[allow(clippy::too_many_arguments)]
fn open_at(wp: &mut Wp, title: &str, els: Vec<El>, reveal: bool, note_label: Option<String>, cursor: usize, kind: SubKind, on_done: impl FnOnce(&mut Wp, Vec<El>) + 'static) {
    let mut d = Document::new();
    let apart = apart_title(title);
    if apart {
        // (only the page's measures, for the lines on the screen)
        d.init = wp.ed_ref().doc.init.clone();
    } else {
        share(&wp.ed_ref().doc, &mut d);
    }
    // (what a header, footer or note starts with where it prints: every
    // way of opening one comes through here)
    d.nest_start = start_of(wp, title, kind, &els);
    let orig = els.clone();
    d.els = els;
    let note = note_label.is_some();
    d.note_label = note_label.unwrap_or_default();
    let mut ed = Editor::with_doc(d, None);
    // (Reveal Codes on in the document: also in the footnote, header …
    // opened from it; Exit gives the document its own back.  Measured on
    // both programs)
    ed.reveal = reveal || (wp.ed_ref().reveal && title != crate::comments::TITLE);
    ed.cursor = cursor.min(ed.doc.els.len());
    // (one Undelete for all: what was deleted in the text comes back here, and the other way)
    ed.undelete = wp.ed_ref().undelete.clone();
    let saved = std::mem::replace(&mut wp.docs[wp.cur], ed);
    wp.push(Box::new(SubEdit { saved: Some(saved), title: title.to_string(), note, kind, apart, on_done: Some(Box::new(on_done)), orig }));
    wp.after_edit();
}

/// Open Initial Codes (Format: Document or Setup) in the sub-editor.
pub fn open_initial(wp: &mut Wp, title: &str, els: Vec<El>, on_done: impl FnOnce(&mut Wp, Vec<El>) + 'static) {
    let at = els.len();
    open_at(wp, title, els, true, None, at, SubKind::Initial, on_done);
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
    let start = crate::layout::note_start_at(&wp.ed_ref().doc, at, kind == NoteKind::End);
    open_at(wp, title, shown, false, Some(label), cursor, SubKind::Note, move |wp, els| on_done(wp, crate::notes::after_editing(&o, els)));
    starts_with(wp, start);
}

/// The text just opened starts with `codes` on its editing screen, as it
/// prints (`layout::Starts`: a header of 5.1 has the margins, font and
/// tab settings in force where its code stands).
/// (`open_at` finds them itself, `start_of`; a caller that knows the
/// place of the code exactly names them with this.)
pub(crate) fn starts_with(wp: &mut Wp, codes: Vec<El>) {
    if wp.ed_ref().doc.nest_start != codes {
        let e = wp.ed();
        e.doc.nest_start = codes;
        e.relayout();
    }
}

/// What the text about to be opened starts with on its editing screen
/// (`layout::start_at`): for a header, a footer or a note, the place of
/// its code in the document in front, which is the code with this very
/// text nearest to the cursor, or the cursor for a new one.  Nothing for
/// a watermark and for every other kind of text.
fn start_of(wp: &Wp, title: &str, kind: SubKind, els: &[El]) -> Vec<El> {
    let header = match kind {
        SubKind::Note => false,
        SubKind::HeadFoot if !title.starts_with("Watermark") => true,
        _ => return vec![],
    };
    let e = wp.ed_ref();
    let own = |x: &El| match x {
        El::Code(Code::Note { els: v, .. }) => !header && v == els,
        El::Code(Code::HeadFoot { which, els: v, .. }) => header && *which < crate::doc::HF_WATERMARK && v == els,
        _ => false,
    };
    let at = e.doc.els.iter().enumerate().filter(|(_, x)| own(x)).map(|x| x.0).min_by_key(|i| (i + 1).abs_diff(e.cursor)).unwrap_or(e.cursor);
    if header { crate::layout::start_at(&e.doc, at, true) } else { crate::layout::note_start_at(&e.doc, at, title.starts_with("Endnote")) }
}

/// `layout::start_at` for header or footer `which` whose code is, or goes
/// in, at element `at` of the document in front (a watermark: nothing).
pub(crate) fn hf_start(wp: &Wp, which: u8, at: usize) -> Vec<El> {
    if which >= crate::doc::HF_WATERMARK { vec![] } else { crate::layout::start_at(&wp.ed_ref().doc, at, true) }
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
    fn sub_edit(&self) -> Option<&SubEdit> {
        Some(self)
    }
    fn sub_edit_mut(&mut self) -> Option<&mut SubEdit> {
        Some(self)
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if wp.ed_ref().comment_box {
            if let Some(o) = crate::comments::box_key(self, wp, i) {
                return o;
            }
        }
        match i {
            Input::Func(Func::Exit) => {
                // (a header or footer that leaves less than a line of text
                // on the page: 5.1 says so and stays in its editor; on the
                // paper and margins in force where it stands.  One that was
                // not changed, as a file brought it, can always be left)
                if self.kind == SubKind::HeadFoot && !self.title.starts_with("Watermark") && wp.ed_ref().doc.els != self.orig {
                    let e = wp.ed_ref();
                    let high = match self.saved.as_ref() {
                        Some(s) => {
                            let which = (0..crate::doc::HF_WATERMARK).find(|w| self.title.starts_with(crate::doc::hf_name(*w))).unwrap_or(0);
                            crate::layout::hf_too_high_for(&s.doc, &e.doc.els, e.metrics(), s.cursor, which)
                        }
                        None => crate::layout::hf_too_high(&e.doc, &e.doc.els, e.metrics()),
                    };
                    if high {
                        wp.flash("ERROR: Too much text");
                        return Outcome::Keep;
                    }
                }
                let mut sub = std::mem::replace(&mut wp.docs[wp.cur], self.saved.take().unwrap());
                wp.ed().undelete = std::mem::take(&mut sub.undelete);
                // (6.2: Reveal Codes opened or closed in the note is so in
                // the document behind it too; 5.1 gives the document its
                // own back; both measured in a footnote)
                if crate::dlg::on() && self.suspendable() {
                    wp.ed().reveal = sub.reveal;
                }
                // (styles made or changed in it and the like are the
                // document's; what is no part of it changes nothing there)
                if !self.apart {
                    share(&sub.doc, &mut wp.ed().doc);
                    if sub.modified {
                        wp.ed().modified = true;
                    }
                }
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
            // (5.1: at once, without a menu, measured)
            Input::Func(Func::Footnote) if self.note && !crate::dlg::on() => {
                wp.ed().insert_code(Code::Unknown { name: crate::notes::NUM_NAME.into(), data: vec![] });
                wp.after_edit();
                Outcome::Keep
            }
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
            // In Initial Codes, as in 5.1: the note menu, for the options
            // ([Ftn Opt], [End Opt]), New Number and Endnote Placement
            Input::Func(Func::Footnote) if self.kind == SubKind::Initial => {
                footnote_menu_in(wp, true);
                Outcome::Keep
            }
            // In Initial Codes 5.1 ignores Style, Screen, Merge/Sort, End
            // Field, Save, Setup, Switch, Print and Merge Codes; 6.2 the same
            // but Style and Screen (both checked)
            Input::Func(Func::MergeSort | Func::EndField | Func::Save | Func::Setup | Func::Print | Func::MergeCodes) if self.kind == SubKind::Initial => Outcome::Keep,
            // Print in a footnote, endnote, header, footer, a style's codes
            // or a box's text: nothing, no message (measured on the real
            // 5.1, and on 6.2 in a footnote and a header)
            Input::Func(Func::Print) if !self.apart && wp.ed_ref().block_anchor.is_none() => Outcome::Keep,
            Input::Func(Func::Style | Func::Screen) if self.kind == SubKind::Initial && !crate::dlg::on() => Outcome::Keep,
            // In a style's codes 5.1 ignores Style (measured): no style
            // list there, which could change the style being edited
            Input::Func(Func::Style) if self.kind == SubKind::Style && !crate::dlg::on() => Outcome::Keep,
            // Switch in Initial Codes and in a style's codes: nothing (5.1)
            Input::Func(Func::Switch) if matches!(self.kind, SubKind::Initial | SubKind::Style) => Outcome::Keep,
            // Home, Shift-F3 in a note or header: the list of documents
            // (one chosen there is switched to, the note stays open)
            Input::Func(Func::Switch) if self.suspendable() && wp.home_count > 0 && wp.ed_ref().block_anchor.is_none() => {
                edit_key(wp, i.clone(), true, false, true);
                Outcome::Keep
            }
            // Save in a note, header, comment or box: nothing (5.1 and 6.2; the
            // text is no document); a block is saved as in the text.  The
            // same for Save of 6.2 (Ctrl-F12; F10 is Save As there).
            Input::Func(Func::Save | Func::Other(crate::keys::K62_SAVE)) if self.unsaved() && wp.ed_ref().block_anchor.is_none() => Outcome::Keep,
            // Nested notes/headers inside a note are not allowed in WP;
            // from the other sub-editors another document cannot be
            // switched to (a note or header stays open in its document:
            // `switch_key`): the message says so
            Input::Func(Func::Switch) if wp.ed_ref().block_anchor.is_none() => {
                // (this screen is off the stack while it takes its key)
                wp.flash(if self.suspendable() { crate::ui::SUB_EDITOR_OPEN } else { SCREEN_OPEN });
                Outcome::Keep
            }
            Input::Func(Func::Footnote) => Outcome::Keep,
            // (Switch with a block on: 1 Uppercase; 2 Lowercase, as in the
            // text of the document)
            other => {
                edit_key(wp, other.clone(), self.suspendable(), matches!(self.kind, SubKind::Style | SubKind::Initial), self.unsaved());
                Outcome::Keep
            }
        }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        // WP shows the title on the status line, replacing the file name
        // (a waiting Move or Copy says so there instead)
        // (a comment in 5.1 has a screen of its own, `comments::draw_editor`)
        if wp.move_pending.is_some() || wp.message.is_some() || wp.ed_ref().comment_box {
            return;
        }
        let row = wp.status_row();
        let st = wp.theme.normal;
        // (two spaces after the colon, and in 6.2 the key by its own name:
        // measured on both)
        let label = match &self.title {
            _ if self.is_comment() && crate::dlg::on() => "Comment:  Press F7 when done.  ".into(),
            t if crate::dlg::on() => format!("{t}:  Press F7 when done."),
            t => format!("{t}:  Press Exit when done"),
        };
        for c in 0..label.chars().count().min(g.cols / 2 + 10) {
            g.put(c, row, ' ', st);
        }
        wp.press_line(g, row, &label);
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
    note_menu_in(kind, false)
}

/// The note menu; in Initial Codes (`initial`) Create and Edit do
/// nothing, as in 5.1, where no note can be there.
fn note_menu_in(kind: NoteKind, initial: bool) -> Box<dyn Screen> {
    let label = if kind == NoteKind::Foot { "Footnote" } else { "Endnote" };
    MenuLine::new(&["~Create", "~Edit", "~New Number", "~Options"], move |wp, k| match k {
        0 | 1 if initial => None,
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
    footnote_menu_in(wp, false)
}

fn footnote_menu_in(wp: &mut Wp, initial: bool) {
    // 6.x: Notes — 1 Footnote, 2 Comment (5.1: Ctrl-F5, 4), 3 Endnote,
    // 4 Endnote Placement
    if crate::dlg::on() {
        wp.push(
            MenuLine::new(&["~Footnote", "~Comment", "~Endnote", "Endnote ~Placement..."], move |_wp, k| match k {
                0 => Some(note_menu_in(NoteKind::Foot, initial)),
                1 => Some(crate::comments::menu()),
                2 => Some(note_menu_in(NoteKind::End, initial)),
                _ => Some(crate::notes::placement()),
            })
            .title62("Notes"),
        );
        return;
    }
    wp.push(MenuLine::new(&["~Footnote", "~Endnote", "Endnote ~Placement"], move |_wp, k| match k {
        0 => Some(note_menu_in(NoteKind::Foot, initial)),
        1 => Some(note_menu_in(NoteKind::End, initial)),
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
            ["~Discontinue", "Every ~Page", "~Odd Pages", "E~ven Pages", "~Edit"]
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
                    // edit the last such code before the cursor; before
                    // the first one, the first after it (as 5.1 does)
                    let found = find_headfoot(wp, which);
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
                    // (5.1 leaves the cursor right behind the code it edited)
                    wp.ed().cursor = idx + 1;
                    let start = hf_start(wp, which, idx);
                    open_kind(wp, name, SubKind::HeadFoot, els, false, move |wp, els| {
                        let e = wp.ed();
                        if let Some(El::Code(Code::HeadFoot { els: old, .. })) = e.doc.els.get_mut(idx) {
                            *old = els;
                            e.modified = true;
                            e.relayout();
                        }
                        back_from_headfoot(wp);
                    });
                    starts_with(wp, start);
                    return None;
                }
            };
            let start = hf_start(wp, which, wp.ed_ref().cursor);
            open_kind(wp, name, SubKind::HeadFoot, vec![], false, move |wp, els| {
                wp.ed().insert_code(Code::HeadFoot { which, occ, els });
                back_from_headfoot(wp);
            });
            starts_with(wp, start);
            None
        })
        .title62(name)
        .keys62("F132E") as Box<dyn Screen>)
    })
    .title62(["Headers", "Footers", "Watermarks"][(which_base as usize / 2).min(2)])
}

/// Exit from a header, footer or watermark: 5.1 is back in Format: Page
/// (the menus stay under the sub-editor); 6.2 is back in the text.
fn back_from_headfoot(wp: &mut Wp) {
    if crate::dlg::on() {
        wp.close_menus();
    }
}

/// The header, footer or watermark `which` that Edit takes: the nearest
/// code before the cursor, else the first after it (5.1 looks forward when
/// the cursor is before the first one).  Discontinue codes are skipped.
fn find_headfoot(wp: &Wp, which: u8) -> Option<usize> {
    let e = wp.ed_ref();
    let is = |x: &El| matches!(x, El::Code(Code::HeadFoot { which: w, occ, .. }) if *w == which && *occ != Occurrence::Discontinue);
    let cur = e.cursor.min(e.doc.els.len());
    e.doc.els[..cur].iter().rposition(is).or_else(|| e.doc.els[cur..].iter().position(is).map(|k| k + cur))
}

/// The sub-editor `open` opens, as a screen a menu item pushes over its
/// menu: Exit then returns to that menu (Initial Codes: to Format: Document
/// or Setup: Initial Settings, as in 5.1; to the Document Format box, as
/// in 6.2).
pub fn as_screen(wp: &mut Wp, open: fn(&mut Wp)) -> Box<dyn Screen> {
    open(wp);
    wp.screens.pop().expect("the sub-editor")
}

/// Format → Document → Initial Codes.
pub fn edit_initial_codes(wp: &mut Wp) {
    let els = wp.ed_ref().doc.initial_codes.clone();
    open_initial(wp, "Initial Codes", els, |wp, els| {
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
    /// in 5.1 (Exit twice to be back in the document), to the text in 6.2
    /// (both checked on the real programs).
    #[test]
    fn menus_are_not_drawn_over_the_sub_editor() {
        fn screen(wp: &Wp) -> String {
            let mut g = Grid::new(80, 25, wp.theme.normal);
            wp.draw(&mut g);
            (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim_end().to_string() + "\n").collect()
        }
        // (5.1: Format, Page, Headers, Header A, Every Page; 6.2: Format,
        // Header/Footer/Watermark, Headers, Header A, All Pages)
        for (boxes, path, menu) in [(false, "2312", "Format: Page"), (true, "5111c", "Header/Footer/Watermark")] {
            crate::dlg::set(boxes);
            let mut wp = Wp::new(80, 25);
            wp.input(Input::Func(Func::Format));
            keys(&mut wp, path);
            keys(&mut wp, "my header");
            let s = screen(&wp);
            assert!(s.contains("my header") && s.contains("Header A:  Press "), "{boxes}: {s}");
            assert!(!s.contains(menu) && !s.contains("Format") && !s.contains('║') && !s.contains("Headers"), "{boxes}: {s}");
            // a menu opened inside the header is drawn, the ones below still not
            wp.input(Input::Func(Func::Format));
            let s = screen(&wp);
            assert!(s.contains("Line") && s.matches('╔').count() == usize::from(boxes), "{boxes}: {s}");
            wp.input(Input::Func(Func::Cancel));
            wp.input(Input::Func(Func::Exit));
            if boxes {
                assert!(!wp.has_screens() && !screen(&wp).contains(menu), "{boxes}: {}", screen(&wp));
            } else {
                assert!(screen(&wp).contains(menu), "{boxes}: {}", screen(&wp));
                // Cancel: one menu back, as in 5.1 (Format, then the text)
                wp.input(Input::Func(Func::Cancel));
                assert!(screen(&wp).contains("4 - Other") && !screen(&wp).contains(menu), "{}", screen(&wp));
            }
            while wp.has_screens() {
                wp.input(Input::Func(Func::Exit));
            }
            assert_eq!(wp.ed_ref().doc.els, vec![El::Code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: text("my header") })], "{boxes}");
            assert!(!screen(&wp).contains("my header"));
        }
        crate::dlg::set(false);
    }

    /// Edit takes the nearest header before the cursor; before the first
    /// one it takes the first after the cursor (as 5.1), and the cursor is
    /// left right behind the code edited.  The same for footers.
    #[test]
    fn edit_finds_a_header_after_the_cursor_before_the_first() {
        let hf = |which, s: &str| El::Code(Code::HeadFoot { which, occ: Occurrence::Every, els: text(s) });
        for boxes in [false, true] {
            crate::dlg::set(boxes);
            let mut wp = Wp::new(80, 25);
            let mut els = text("aaa");
            els.extend([hf(0, "H1"), hf(2, "F1")]);
            els.extend(text("bbb"));
            els.extend([hf(0, "H2"), hf(2, "F2")]);
            els.extend(text("ccc"));
            wp.ed().doc.els = els;
            wp.ed().relayout();
            // (5.1: Format, 2 Page, 3 Headers or 4 Footers, 1 A, 5 Edit;
            // 6.2: Format, 5 Header/Footer/Watermark, 1 Headers or 2 Footers, 1 A, Edit)
            let edit = |wp: &mut Wp, foot: bool| {
                wp.input(Input::Func(Func::Format));
                let path = match (boxes, foot) {
                    (false, false) => "2315",
                    (false, true) => "2415",
                    (true, false) => "511e",
                    (true, true) => "521e",
                };
                keys(wp, path);
                let got: String = wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Ch(c) = e { Some(*c) } else { None }).collect();
                while wp.has_screens() {
                    wp.input(Input::Func(Func::Exit));
                }
                got
            };
            for (cur, foot, want, after) in [(0, false, "H1", 4), (0, true, "F1", 5), (11, false, "H2", 9), (11, true, "F2", 10), (14, true, "F2", 10), (6, false, "H1", 4)] {
                wp.ed().cursor = cur;
                assert_eq!(edit(&mut wp, foot), want, "{boxes} {cur} {foot}");
                assert_eq!(wp.ed_ref().cursor, after, "{boxes} {cur} {foot}");
            }
            // nothing there: the error
            wp.ed().doc.els = text("abc");
            wp.ed().relayout();
            wp.ed().cursor = 0;
            wp.input(Input::Func(Func::Format));
            keys(&mut wp, if boxes { "511e" } else { "2315" });
            assert_eq!(wp.message.as_deref(), Some("ERROR: Header A not found"), "{boxes}");
        }
        crate::dlg::set(false);
    }

    /// Ctrl-F7 in Initial Codes (of the document and of Setup), as in 5.1:
    /// the note menu, whose Options, New Number and Endnote Placement put
    /// their codes there; Create and Edit do nothing there.
    #[test]
    fn note_options_in_initial_codes() {
        use crate::fmt::Fmt;
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        for boxes in [false, true] {
            crate::dlg::set(boxes);
            let (f, e) = if boxes { ("1", "3") } else { ("1", "2") };
            let mut wp = Wp::new(80, 25);
            keys(&mut wp, "x");
            if boxes {
                edit_initial_codes(&mut wp);
            } else {
                // Format, 3 Document, 2 Initial Codes
                wp.input(Input::Func(Func::Format));
                keys(&mut wp, "32");
            }
            let depth = wp.screens.len();
            // Ctrl-F7, Footnote, 4 Options, 5 Method, 2 Letters
            wp.input(Input::Func(Func::Footnote));
            // (6.2: M, the Method its box keeps without showing it)
            keys(&mut wp, &format!("{f}4{}", if boxes { "m2" } else { "52" }));
            wp.input(Input::Func(Func::Exit));
            assert_eq!(wp.screens.len(), depth, "{boxes}: back in Initial Codes");
            // Endnote, 3 New Number
            wp.input(Input::Func(Func::Footnote));
            keys(&mut wp, &format!("{e}37"));
            wp.input(Input::Func(Func::Enter));
            // Create and Edit: nothing
            for k in ["1", "2"] {
                wp.input(Input::Func(Func::Footnote));
                keys(&mut wp, &format!("{f}{k}"));
                assert_eq!(wp.screens.len(), depth, "{boxes} {k}");
            }
            assert_eq!(wp.ed_ref().doc.els.len(), 2, "{boxes}: {:?}", wp.ed_ref().doc.els);
            wp.input(Input::Func(Func::Exit));
            if !boxes {
                // (5.1: back in Format: Document)
                let mut g = Grid::new(80, 25, wp.theme.normal);
                wp.draw(&mut g);
                assert!((0..80).map(|c| g.get(c, 0).unwrap().ch).collect::<String>().contains("Format: Document"));
            }
            while wp.has_screens() {
                wp.input(Input::Func(Func::Exit));
            }
            let d = &wp.ed_ref().doc;
            assert!(matches!(&d.initial_codes[..], [El::Code(Code::Fmt(Fmt::NoteOpt(o))), El::Code(Code::Fmt(Fmt::NoteNum { end: true, n: 7 }))] if o.method == 1 && !o.end), "{boxes}: {:?}", d.initial_codes);
            assert_eq!(d.els, text("x"));
            assert_eq!(crate::notes::opts_at(d, 1, false).method, 1, "in effect in the document");
            // Setup Initial Codes: the same, kept for new documents
            crate::setup::edit_initial_codes(&mut wp);
            wp.input(Input::Func(Func::Footnote));
            keys(&mut wp, &format!("{e}4{}", if boxes { "m2" } else { "52" }));
            wp.input(Input::Func(Func::Exit));
            wp.input(Input::Func(Func::Exit));
            assert!(!wp.has_screens());
            let codes = wp.settings.initial_code_els();
            assert!(codes.iter().any(|c| matches!(c, El::Code(Code::Fmt(Fmt::NoteOpt(o))) if o.end && o.method == 1)), "{boxes}: {codes:?}");
            wp.settings.initial_codes.clear();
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

    /// From a footnote no other document is opened, made or closed by any
    /// way (the message says so), and nothing of the documents or the note
    /// changes: Open, Open as Copy, the File Manager's Open into New
    /// Document, a merge into a new document, a template, a dropped file,
    /// the macro commands, Ctrl-Y, Exit All, closing the window.  Home 2 and
    /// Switch go to the other document, the note waiting in its own (2.0.8).
    #[test]
    fn nothing_opens_or_closes_another_document_from_a_footnote() {
        use crate::ui::SUB_EDITOR_OPEN;
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let dir = std::env::temp_dir().join(format!("bsw51-subdoc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("other.txt");
        std::fs::write(&file, "from the file").unwrap();
        let plain = |e: &Editor| e.doc.els.iter().filter_map(|x| if let El::Ch(c) = x { Some(*c) } else { None }).collect::<String>();
        // Doc 1 with a footnote being edited, Doc 2 in use, the rest free
        let setup = |boxes: bool| {
            crate::dlg::set(boxes);
            let mut wp = Wp::new(80, 25);
            wp.settings.interface = if boxes { "62" } else { "51" }.into();
            wp.cwd = dir.clone();
            keys(&mut wp, "doc one");
            assert!(wp.switch_to(1));
            keys(&mut wp, "doc two");
            assert!(wp.switch_to(0));
            crate::subedit::open_note(&mut wp, NoteKind::Foot, 7, 1, vec![], |wp, els| wp.ed().insert_code(Code::Note { kind: NoteKind::Foot, els }));
            keys(&mut wp, "note");
            wp.message = None;
            wp
        };
        // what must hold after each try, then the note is finished
        let check = |wp: &mut Wp, what: &str| {
            assert_eq!(wp.cur, 0, "{what}");
            assert!(wp.in_sub_editor(), "{what}: still in the footnote");
            assert!(plain(wp.ed_ref()).ends_with("note"), "{what}: the note is {:?}", plain(wp.ed_ref()));
            assert!(wp.ed_ref().path.is_none(), "{what}: the note has no file name");
            assert_eq!(plain(&wp.docs[1]), "doc two", "{what}");
            assert!((2..wp.docs.len()).all(|k| !wp.doc_in_use(k)), "{what}: no other document opened");
            assert!(!wp.quit, "{what}");
            // close what the try left open (a message box of a macro), down to the footnote
            while wp.screens.last().is_some_and(|s| s.kind() != crate::ui::ScreenKind::SubEdit) {
                wp.screens.pop();
            }
            wp.input(Input::Func(Func::Exit));
            assert!(!wp.in_sub_editor(), "{what}");
            assert_eq!(plain(&wp.docs[0]), "doc one", "{what}");
            let note = wp.docs[0].doc.els.iter().find_map(|x| if let El::Code(Code::Note { els, .. }) = x { Some(els.clone()) } else { None });
            let note: String = note.unwrap_or_else(|| panic!("{what}: no note")).iter().filter_map(|x| if let El::Ch(c) = x { Some(*c) } else { None }).collect();
            assert!(note.ends_with("note"), "{what}: {note:?}");
            crate::dlg::set(false);
        };
        let refused = |wp: &Wp, what: &str| assert_eq!(wp.message.as_deref(), Some(SUB_EDITOR_OPEN), "{what}");
        for boxes in [false, true] {
            let mut wp = setup(boxes);
            crate::open62::open_file(&mut wp, &file, 0);
            refused(&wp, "Open into New Document");
            check(&mut wp, "Open into New Document");

            let mut wp = setup(boxes);
            crate::open62::open_file(&mut wp, &file, 2);
            refused(&wp, "Open as Copy (6.2 box)");
            check(&mut wp, "Open as Copy (6.2 box)");

            let mut wp = setup(boxes);
            crate::menubar::open_as_copy(&mut wp);
            keys(&mut wp, &file.display().to_string());
            wp.input(Input::Func(Func::Enter));
            refused(&wp, "File, Open as Copy");
            check(&mut wp, "File, Open as Copy");

            let mut wp = setup(boxes);
            let o = crate::merge::merge62::RunOpts { output: 1, ..Default::default() };
            if let Some(s) = crate::merge::merge62::run(&mut wp, &o) {
                wp.push(s);
            }
            refused(&wp, "merge into a new document");
            check(&mut wp, "merge into a new document");

            let mut wp = setup(boxes);
            crate::templates::open(&mut wp, &file);
            refused(&wp, "template");
            check(&mut wp, "template");

            let mut wp = setup(boxes);
            wp.settings.personal = "Maria".into();
            crate::persinfo::open_template(&mut wp, 0);
            refused(&wp, "built-in template");
            check(&mut wp, "built-in template");

            // the File Manager (6.2) or List Files (5.1): Open into New Document / Retrieve
            let mut wp = setup(boxes);
            wp.input(Input::Func(Func::List));
            wp.input(Input::Func(Func::Enter));
            wp.input(Input::Func(Func::End));
            wp.input(Input::Char('1'));
            if boxes {
                refused(&wp, "File Manager, Open into New Document");
                check(&mut wp, "File Manager, Open into New Document");
            } else {
                // (5.1: 1 Retrieve, into the note)
                for _ in 0..4 {
                    if wp.screens.last().is_some_and(|s| s.kind() != crate::ui::ScreenKind::SubEdit) {
                        wp.input(Input::Char('y'));
                    }
                }
                assert!(plain(wp.ed_ref()).ends_with("from the file"), "{}", plain(wp.ed_ref()));
            }

            let mut wp = setup(boxes);
            wp.open_dropped(&file);
            refused(&wp, "dropped file");
            check(&mut wp, "dropped file");

            // (2.0.8: Home, 2 and Switch go to Doc 2, the note waits in
            // Doc 1, which is its own text meanwhile; Switch comes back to it)
            for what in ["Home, 2", "Switch"] {
                let mut wp = setup(boxes);
                if what == "Switch" {
                    wp.input(Input::Func(Func::Switch));
                } else {
                    wp.input(Input::Func(Func::Home));
                    wp.input(Input::Char('2'));
                }
                assert_eq!(wp.cur, 1, "{what}");
                assert!(!wp.in_sub_editor(), "{what}");
                assert_eq!((plain(&wp.docs[0]).as_str(), plain(&wp.docs[1]).as_str()), ("doc one", "doc two"), "{what}");
                wp.input(Input::Func(Func::Switch));
                check(&mut wp, what);
            }

            let mut wp = setup(boxes);
            wp.input(Input::Func(Func::CtrlLetter('Y')));
            check(&mut wp, "Ctrl-Y");

            let mut wp = setup(boxes);
            crate::menubar::exit_all(&mut wp);
            refused(&wp, "Exit All");
            check(&mut wp, "Exit All");

            let mut wp = setup(boxes);
            wp.input(Input::Func(Func::CloseWindow));
            refused(&wp, "the window's close button");
            check(&mut wp, "the window's close button");

            // the macro commands of 6.x: an error, nothing changed
            let name = file.display().to_string().replace('\\', "\\\\");
            for m in [format!("FileOpen(\"{name}\")"), format!("FileOpenAsCopy(\"{name}\")"), "FileNew".into(), "Close".into(), "ClearDoc".into(), "CloseAllDocuments".into(), "SwitchDoc(2)".into(), "WindowNext".into()] {
                let mut wp = setup(boxes);
                crate::mac6_tests::start(&mut wp, &format!("{m} Type(\"!\")"));
                crate::mac6_tests::pump(&mut wp);
                assert!(!plain(wp.ed_ref()).contains('!'), "{m}: the macro stops");
                check(&mut wp, &m);
            }
        }
        // a file retrieved in the footnote goes into its text (and gets no name)
        let mut wp = setup(false);
        wp.retrieve(&file);
        if wp.screens.last().is_some_and(|s| s.kind() != crate::ui::ScreenKind::SubEdit) {
            wp.input(Input::Char('y'));
        }
        assert!(plain(wp.ed_ref()).contains("from the file"), "{}", plain(wp.ed_ref()));
        assert!(wp.ed_ref().path.is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
