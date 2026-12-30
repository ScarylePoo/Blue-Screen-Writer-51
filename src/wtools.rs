//! Writing Tools of the 6.x interface (Alt-F1; issue 21): 1 Speller,
//! 2 Thesaurus, 3 Grammar, 4 Document Information, 5 Disable Speller/
//! Grammar (in this part of the document) and 6 QuickCorrect.
//!
//! 5 puts a `[Speller/Grammatik:Off]` code at the cursor: the Speller,
//! the red underline of spell-checking as you type and the grammar check
//! leave the text after it alone, until a `[Speller/Grammatik:On]` (the
//! same choice again).  The codes are kept in our own format, and in
//! .docx as Word's "do not check spelling or grammar" (`w:noProof`).
//!
//! 6 QuickCorrect: the corrections made while typing (`aids.rs` does
//! them): the replacement list (`autocorrect.txt` in the settings folder,
//! with the built-in lists of common slips), TWo INitial CApitals, the
//! first letter of a sentence, the spaces between words and sentences and
//! the smart quotes.  Never while a macro plays.

use crate::doc::{Code, El};
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::screens::Prompt;
use crate::ui::{HitAction, Outcome, Screen, Wp};
use std::cell::{Cell, RefCell};

// ============================================== Disable Speller/Grammar

/// The Reveal Codes names of the two codes (6.2 calls the code
/// Speller/Grammatik).
pub const OFF: &str = "Speller/Grammatik:Off";
pub const ON: &str = "Speller/Grammatik:On";

/// The code that switches the checking off (`off`) or on again from here.
pub fn proof(off: bool) -> Code {
    Code::Unknown { name: (if off { OFF } else { ON }).into(), data: vec![] }
}

/// Is this the name of one of the codes?  Some(true): it switches off.
pub fn proof_code(name: &str) -> Option<bool> {
    match name {
        OFF => Some(true),
        ON => Some(false),
        _ => None,
    }
}

fn el_proof(e: &El) -> Option<bool> {
    match e {
        El::Code(Code::Unknown { name, .. }) => proof_code(name),
        _ => None,
    }
}

/// Is the checking off at element `idx` (the last code before it says so)?
pub fn proof_off_at(els: &[El], idx: usize) -> bool {
    crate::layout::rfind_code(els, idx, crate::layout::K_UNKNOWN, |c| match c {
        Code::Unknown { name, .. } => proof_code(name),
        _ => None,
    })
    .unwrap_or(false)
}

thread_local! {
    /// The last place asked for: (elements, their number, place, off?).
    static LAST: Cell<(usize, usize, usize, bool)> = const { Cell::new((0, 0, 0, false)) };
}

/// The state of the checking while going forward through a document.
pub struct ProofScan {
    pos: usize,
    off: bool,
}

impl ProofScan {
    /// The state at `idx` (from the place asked for last when the document
    /// is the same and `idx` is behind it: the lines of a screen, the
    /// words of a check, one after the other).
    pub fn at(els: &[El], idx: usize) -> ProofScan {
        let idx = idx.min(els.len());
        let (p, n, pos, off) = LAST.with(|l| l.get());
        let mut s = if p == els.as_ptr() as usize && n == els.len() && pos <= idx { ProofScan { pos, off } } else { ProofScan { pos: idx, off: proof_off_at(els, idx) } };
        s.off_at(els, idx);
        s
    }

    /// Is the checking off at `idx` (at or after the last place asked)?
    pub fn off_at(&mut self, els: &[El], idx: usize) -> bool {
        let idx = idx.min(els.len());
        if idx < self.pos {
            self.off = proof_off_at(els, idx);
        } else if let Some(o) = els[self.pos..idx].iter().rev().find_map(el_proof) {
            self.off = o;
        }
        self.pos = idx;
        LAST.with(|l| l.set((els.as_ptr() as usize, els.len(), idx, self.off)));
        self.off
    }
}

/// A paragraph for the grammar check without its text after a
/// `[Speller/Grammatik:Off]`.
pub fn proof_mask(els: &[El], c: crate::grammar::Chunk) -> crate::grammar::Chunk {
    let mut scan = ProofScan::at(els, c.start);
    if !scan.off && !els[c.start.min(els.len())..c.end.min(els.len())].iter().any(|e| el_proof(e).is_some()) {
        return c;
    }
    let mut out = crate::grammar::Chunk { start: c.start, end: c.end, text: String::new(), map: Vec::new() };
    for (ch, &i) in c.text.chars().zip(c.map.iter()) {
        if !scan.off_at(els, i) {
            out.text.push(ch);
            out.map.push(i);
        }
    }
    out
}

/// Writing Tools, 5: a code at the cursor that switches the checking off
/// (or on again, where it is off); with Block on, off over the block.
pub fn toggle_proof(wp: &mut Wp) {
    let e = wp.ed();
    if let Some((a, b)) = e.block_range() {
        let was = proof_off_at(&e.doc.els, b);
        e.block_anchor = None;
        e.cursor = b;
        e.insert_code(proof(was));
        e.cursor = a;
        e.insert_code(proof(true));
    } else {
        let off = proof_off_at(&e.doc.els, e.cursor);
        e.insert_code(proof(!off));
    }
    e.modified = true;
    wp.after_edit();
}

// ========================================================== Writing Tools

/// The items of the box: key, label, lines.
const ITEMS: [(char, &str, usize); 6] = [
    ('1', "~Speller...", 1),
    ('2', "~Thesaurus...", 1),
    ('3', "~Grammar...", 1),
    ('4', "~Document Information...", 1),
    ('5', "D~isable Speller/Grammar", 2),
    ('6', "~QuickCorrect...", 1),
];

/// Alt-F1 in the 6.x interface.
pub fn writing_tools(wp: &mut Wp) {
    wp.push(Box::new(WritingTools { focus: ITEMS.len() }));
}

struct WritingTools {
    /// The item with the focus; ITEMS.len() = Cancel.
    focus: usize,
}

/// Tab, Down, Right: Some(true) the next place; Shift-Tab, Up, Left:
/// Some(false) the one before (as in every box of 6.2).
fn step_key(i: &Input) -> Option<bool> {
    crate::dlg::focus_step(i)
}

fn step(at: usize, n: usize, fwd: bool) -> usize {
    if fwd { (at + 1) % n } else { (at + n - 1) % n }
}

fn mnemonic(label: &str) -> Option<char> {
    crate::dlg::mnemonic(label)
}

fn label(g: &mut Grid, x: usize, y: usize, s: &str, focused: bool) -> usize {
    use crate::dlg::{BOX, MN, SEL};
    if focused { g.text_mn(x, y, s, SEL, SEL) } else { g.text_mn(x, y, s, BOX, MN) }
}

fn check(on: bool) -> &'static str {
    if on { "[X] " } else { "[ ] " }
}

impl WritingTools {
    fn choose(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        match k {
            0 => crate::spell::start(wp),
            1 => crate::spell::thesaurus(wp),
            2 => crate::grammar::start(wp),
            3 => crate::docinfo::open(wp),
            4 => toggle_proof(wp),
            _ => return Outcome::Replace(quickcorrect(wp)),
        }
        Outcome::Close
    }
}

impl Screen for WritingTools {
    fn kind(&self) -> crate::ui::ScreenKind {
        crate::ui::ScreenKind::Menu(0)
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(fwd) = step_key(i) {
            self.focus = step(self.focus, ITEMS.len() + 1, fwd);
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Enter) | Input::Char(' ') if self.focus < ITEMS.len() => self.choose(wp, self.focus),
            Input::Func(Func::Enter | Func::Cancel | Func::Esc | Func::Exit) | Input::Char('0' | ' ') => Outcome::Close,
            Input::Char(c) => {
                let lc = c.to_ascii_lowercase();
                match ITEMS.iter().position(|it| it.0 == lc).or_else(|| ITEMS.iter().position(|it| mnemonic(it.1) == Some(lc))) {
                    Some(k) => self.choose(wp, k),
                    None => Outcome::Keep,
                }
            }
            _ => Outcome::Keep,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let title = "Writing Tools";
        let off = proof_off_at(&wp.ed_ref().doc.els, wp.ed_ref().cursor);
        let second = "(in this part of the document)";
        let inner = ITEMS.iter().map(|it| crate::dlg::width(it.1) + if it.0 == '5' { 4 } else { 0 }).chain([second.len() + 4]).max().unwrap_or(0) + 3;
        let keys: Vec<(char, usize)> = ITEMS.iter().map(|it| (it.0, it.2)).collect();
        let sp = crate::dlg::Spacing::new(title, &keys, g.rows);
        let (w, h) = (inner + 5, sp.height().min(g.rows.saturating_sub(1)).max(4));
        let (x, y) = crate::dlg::place(g, w, h);
        crate::dlg::frame(g, x, y, w, h, title);
        let mut cursor = None;
        for (n, it) in ITEMS.iter().enumerate() {
            let row = y + 1 + sp.top + sp.at[n];
            if row + 2 + it.2 > y + h {
                continue;
            }
            let c = g.text(x + 2, row, &format!("{}. ", it.0), crate::dlg::MN);
            let c = if it.0 == '5' { g.text(c, row, check(off), crate::dlg::BOX) } else { c };
            label(g, c, row, it.1, self.focus == n);
            if it.0 == '5' {
                g.text(c, row + 1, second, crate::dlg::BOX);
            }
            if self.focus == n {
                cursor = Some((c, row));
            }
            wp.hit(row, x + 1, x + w - 1, HitAction::Input(Input::Char(it.0)));
        }
        let by = y + h - 2;
        crate::dlg::button(wp, g, x + w - 11, by, "Cancel", self.focus == ITEMS.len(), Input::Func(Func::Cancel));
        g.cursor = cursor.or(Some((x + w - 10, by)));
    }
}

// ============================================================ QuickCorrect

/// The options of QuickCorrect that are not the list or the smart quotes
/// (settings.txt: `qc_...`; what is not written is the standard).
#[derive(Clone, Debug, PartialEq)]
pub struct QcOpts {
    /// Capitalize First Letter (of a sentence).
    pub capitalize: bool,
    /// Correct TWo IRregular CApitals (None: as Replace Words as You Type,
    /// which did it before it had a setting of its own).
    pub two: Option<bool>,
    /// Double Space to Single Space (between the words of a sentence).
    pub double_space: bool,
    /// End of Sentence Corrections: 0 none, 1 one space to two, 2 two to one.
    pub sentence: u8,
    /// Use Regular Quotes with Numbers (5' 10").
    pub regular_numbers: bool,
    /// Turn on Single Quotes (None: as the double ones, `Ext::smart_quotes`,
    /// which was the one switch for both before).
    pub single: Option<bool>,
    /// The marks chosen: open and close single, open and close double
    /// (None: those of the language of the text).
    pub marks: [Option<char>; 4],
}

/// The names of `marks` in settings.txt.
const MARKS: [&str; 4] = ["qc_open_single", "qc_close_single", "qc_open_double", "qc_close_double"];

/// All off, as the program typed before the option existed (the straight
/// mark a macro's `Type` puts behind a digit is `aids::macro_quote`'s own).
impl Default for QcOpts {
    fn default() -> Self {
        QcOpts { capitalize: false, two: None, double_space: false, sentence: 0, regular_numbers: false, single: None, marks: [None; 4] }
    }
}

impl QcOpts {
    pub fn two_caps(&self, autocorrect: bool) -> bool {
        self.two.unwrap_or(autocorrect)
    }

    /// Are typed `'` made smart quotes (`double`: the double ones are)?
    pub fn single_on(&self, double: bool) -> bool {
        self.single.unwrap_or(double)
    }

    /// Single quotes on or off, the double ones being `double`.
    pub fn set_single(&mut self, on: bool, double: bool) {
        self.single = (on != double).then_some(on);
    }

    pub fn load_kv(&mut self, k: &str, v: &str) -> bool {
        let yes = v == "yes";
        if let Some(m) = MARKS.iter().position(|m| *m == k) {
            self.marks[m] = crate::chargrid::hex_number(v).and_then(crate::chargrid::insertable);
            return true;
        }
        match k {
            "qc_capitalize" => self.capitalize = yes,
            "qc_two_caps" => self.two = Some(yes),
            "qc_double_space" => self.double_space = yes,
            "qc_sentence_spaces" => self.sentence = v.parse().unwrap_or(0).min(2),
            "qc_regular_quotes_numbers" => self.regular_numbers = yes,
            "qc_single_quotes" => self.single = Some(yes),
            _ => return false,
        }
        true
    }

    pub fn save_kv(&self) -> String {
        let yes = |b: bool| if b { "yes" } else { "no" };
        let d = QcOpts::default();
        let mut t = String::new();
        if self.capitalize != d.capitalize {
            t.push_str(&format!("qc_capitalize={}\n", yes(self.capitalize)));
        }
        if let Some(b) = self.two {
            t.push_str(&format!("qc_two_caps={}\n", yes(b)));
        }
        if self.double_space != d.double_space {
            t.push_str(&format!("qc_double_space={}\n", yes(self.double_space)));
        }
        if self.sentence != d.sentence {
            t.push_str(&format!("qc_sentence_spaces={}\n", self.sentence));
        }
        if self.regular_numbers != d.regular_numbers {
            t.push_str(&format!("qc_regular_quotes_numbers={}\n", yes(self.regular_numbers)));
        }
        if let Some(b) = self.single {
            t.push_str(&format!("qc_single_quotes={}\n", yes(b)));
        }
        for (name, c) in MARKS.iter().zip(self.marks) {
            if let Some(c) = c {
                t.push_str(&format!("{name}=U+{:04X}\n", c as u32));
            }
        }
        t
    }
}

thread_local! {
    static PLAYING: Cell<u32> = const { Cell::new(0) };
}

/// `f` types what a macro types (QuickCorrect leaves it alone).
pub fn playing<T>(f: impl FnOnce() -> T) -> T {
    PLAYING.with(|p| p.set(p.get() + 1));
    let r = f();
    PLAYING.with(|p| p.set(p.get().saturating_sub(1)));
    r
}

/// Does a macro play now?
pub fn macro_playing(wp: &Wp) -> bool {
    PLAYING.with(|p| p.get() > 0) || wp.macro_vm.as_ref().is_some_and(|m| m.running()) || wp.mac6.as_ref().is_some_and(|m| m.running())
}

/// Does a sentence begin with the word at `idx` (after `.`, `!` or `?`
/// and a space, at the start of a paragraph or of the document)?
pub fn sentence_start(els: &[El], idx: usize) -> bool {
    let mut k = idx.min(els.len());
    // (an opening quote or bracket before the word)
    while k > 0 && matches!(els[k - 1], El::Ch(c) if "\"'“‘„«‹([¿¡".contains(c)) {
        k -= 1;
    }
    let mut spaces = 0;
    while k > 0 {
        match &els[k - 1] {
            El::Code(Code::HRt | Code::HPg | Code::Cell | Code::Row) => return true,
            El::Code(Code::Tab | Code::Indent | Code::DblIndent | Code::Center | Code::CenterDot | Code::FlushRight) => spaces += 1,
            El::Ch(c) if c.is_whitespace() => spaces += 1,
            e if crate::editor::is_invisible(e) => {}
            // (a closing quote or bracket after the end of the sentence)
            El::Ch(c) if spaces > 0 && "\"'”’»›)]".contains(*c) => {}
            El::Ch(c) => return spaces > 0 && matches!(c, '.' | '!' | '?'),
            _ => return false,
        }
        k -= 1;
    }
    true
}

/// The characters before the cursor (the last one last), back to the
/// first code that is not invisible; at most `n`.
fn chars_before(wp: &Wp, n: usize) -> Vec<char> {
    let e = wp.ed_ref();
    let mut v = Vec::new();
    for el in e.doc.els[..e.cursor.min(e.doc.els.len())].iter().rev() {
        match el {
            El::Ch(c) => v.push(*c),
            el if crate::editor::is_invisible(el) => continue,
            _ => break,
        }
        if v.len() == n {
            break;
        }
    }
    v.reverse();
    v
}

/// Does the text `t` (before its spaces) end a sentence?
fn ends_sentence(t: &[char]) -> bool {
    let t: Vec<char> = t.iter().rev().copied().skip_while(|c| "\"'”’»›)]".contains(*c)).collect();
    matches!(t.first(), Some('.' | '!' | '?'))
}

/// QuickCorrect's spaces, for a key typed in the document: true = the
/// key is left out (a second space).  One space after a sentence becomes
/// two, when it is set so, as the next word begins.
pub fn spacing(wp: &mut Wp, i: &Input) -> bool {
    let q = wp.settings.ext.qc.clone();
    if !q.double_space && q.sentence == 0 {
        return false;
    }
    let Input::Char(c) = *i else { return false };
    let before = chars_before(wp, 6);
    let spaces = before.iter().rev().take_while(|c| **c == ' ').count();
    let text = &before[..before.len() - spaces];
    if c == ' ' {
        if spaces == 0 || text.is_empty() {
            return false;
        }
        return if ends_sentence(text) { q.sentence == 2 } else { q.double_space };
    }
    if q.sentence == 1 && spaces == 1 && !text.is_empty() && ends_sentence(text) && (c.is_alphanumeric() || "\"'“‘„«(".contains(c)) {
        wp.ed().insert_char(' ');
    }
    false
}

// --------------------------------------------------- the QuickCorrect box

/// The choices of the box: key and label.
const QC: [(char, &str); 11] = [
    ('1', "~Capitalize First Letter"),
    ('2', "Correct T~Wo IRregular CApitals"),
    ('3', "D~ouble Space to Single Space"),
    ('4', "~None"),
    ('5', "S~ingle Space to Two Spaces"),
    ('6', "~Two Spaces to Single Space"),
    ('7', "Turn on ~Single Quotes"),
    ('8', "Turn on ~Double Quotes"),
    ('9', "Use Regular ~Quotes with Numbers"),
    ('R', "~Replace Words as You Type"),
    ('L', "Replacement Word ~List..."),
];
const SINGLE: usize = 6;
const DOUBLE: usize = 7;
const LIST: usize = 10;

/// A place of the box: a choice, one of the four marks, a button.
#[derive(Clone, Copy, PartialEq, Debug)]
enum At {
    Item(usize),
    Mark(usize),
    Ok,
    Cancel,
}

/// The way of Tab, as in 6.2.
const PLACES: [At; 17] = [
    At::Item(0),
    At::Item(1),
    At::Item(2),
    At::Item(3),
    At::Item(4),
    At::Item(5),
    At::Item(SINGLE),
    At::Mark(0),
    At::Mark(1),
    At::Item(DOUBLE),
    At::Mark(2),
    At::Mark(3),
    At::Item(8),
    At::Item(9),
    At::Item(LIST),
    At::Ok,
    At::Cancel,
];

/// Clicks on a mark.
const MARK_HIT: usize = 100;

/// The marks of List Quotes, for open single, close single, open double
/// and close double quotes, with the names 6.2 gives them.
const QUOTES: [&[(char, &str)]; 4] = [
    &[('‘', "Typographic"), ('‛', "Inverted Typographic"), ('❛', "Heavy Dingbat"), ('\'', "Neutral")],
    &[('’', "Typographic"), ('❜', "Heavy Dingbat"), ('\'', "Neutral")],
    &[('“', "Typographic"), ('‟', "Inverted Typographic"), ('❝', "Heavy Dingbat"), ('〝', "Sharp Dingbat"), ('"', "Neutral")],
    &[('”', "Typographic"), ('❞', "Heavy Dingbat"), ('〞', "Sharp Dingbat"), ('"', "Neutral")],
];
const QUOTE_TITLES: [&str; 4] = ["List Open Single Quotes", "List Close Single Quotes", "List Open Double Quotes", "List Close Double Quotes"];

/// A mark and its number, `‘  4,29`.
fn mark_text(c: char) -> String {
    let n = crate::wpchars::unicode_to_wp(c).map_or_else(|| format!("U,{:04X}", c as u32), |(s, n)| format!("{s},{n}"));
    format!("{c}  {n}")
}

/// The QuickCorrect box (Writing Tools, 6): its choices are kept when it
/// is left with OK.
pub fn quickcorrect(wp: &Wp) -> Box<dyn Screen> {
    let x = &wp.settings.ext;
    let auto = crate::aids::language_marks(wp);
    Box::new(QuickCorrect { opts: x.qc.clone(), two: x.qc.two_caps(x.autocorrect), single: x.qc.single_on(x.smart_quotes), double: x.smart_quotes, replace: x.autocorrect, auto, at: At::Ok, list: None })
}

struct QuickCorrect {
    opts: QcOpts,
    two: bool,
    single: bool,
    double: bool,
    replace: bool,
    /// The marks of the language at the cursor.
    auto: [char; 4],
    at: At,
    /// List Quotes open: the line with the bar (0: by the language), then
    /// the buttons Select and Cancel.
    list: Option<(usize, usize)>,
}

impl QuickCorrect {
    fn on(&self, k: usize) -> bool {
        match k {
            0 => self.opts.capitalize,
            1 => self.two,
            2 => self.opts.double_space,
            3..=5 => self.opts.sentence == (k - 3) as u8,
            SINGLE => self.single,
            DOUBLE => self.double,
            8 => self.opts.regular_numbers,
            9 => self.replace,
            _ => false,
        }
    }

    fn act(&mut self, k: usize) -> Outcome {
        match k {
            0 => self.opts.capitalize ^= true,
            1 => self.two ^= true,
            2 => self.opts.double_space ^= true,
            3..=5 => self.opts.sentence = (k - 3) as u8,
            SINGLE => self.single ^= true,
            DOUBLE => self.double ^= true,
            8 => self.opts.regular_numbers ^= true,
            9 => self.replace ^= true,
            LIST => return Outcome::Push(Box::new(QcList::new())),
            _ => {}
        }
        // (6.2: quotes turned on: the cursor goes to their open mark)
        match k {
            SINGLE if self.single => self.at = At::Mark(0),
            DOUBLE if self.double => self.at = At::Mark(2),
            _ => {}
        }
        Outcome::Keep
    }

    fn step(&mut self, fwd: bool) {
        let k = PLACES.iter().position(|&p| p == self.at).unwrap_or(0);
        self.at = PLACES[step(k, PLACES.len(), fwd)];
    }

    /// F5 at a mark: List Quotes, the bar on the mark chosen.
    fn list_quotes(&mut self, m: usize) {
        let k = self.opts.marks[m].and_then(|c| QUOTES[m].iter().position(|q| q.0 == c)).map_or(0, |k| k + 1);
        self.list = Some((k, 0));
    }

    fn list_input(&mut self, i: &Input, m: usize, (sel, btn): (usize, usize)) {
        let n = QUOTES[m].len() + 1;
        self.list = match i {
            Input::Func(Func::Up) => Some((step(sel, n, false), 0)),
            Input::Func(Func::Down) => Some((step(sel, n, true), 0)),
            Input::Func(Func::Home) => Some((0, 0)),
            Input::Func(Func::End) => Some((n - 1, 0)),
            Input::Func(Func::Tab | Func::MarRel | Func::Left | Func::Right) => Some((sel, 1 - btn)),
            Input::Func(Func::Enter) | Input::Char(' ') if btn == 1 => None,
            Input::Func(Func::Enter | Func::Exit) | Input::Char(' ' | 's' | 'S') => {
                self.opts.marks[m] = sel.checked_sub(1).map(|k| QUOTES[m][k].0);
                // (and on, as in 6.2)
                self.step(true);
                None
            }
            Input::Func(Func::Cancel | Func::Esc) => None,
            _ => self.list,
        };
    }

    fn ok(&self, wp: &mut Wp) {
        let (mut opts, two, replace) = (self.opts.clone(), self.two, self.replace);
        let (single, double) = (self.single, self.double);
        let x = &wp.settings.ext;
        // (TWo INitial CApitals keeps following the replacing while it is not set apart)
        opts.two = if opts.two.is_none() && two == replace && x.qc.two_caps(x.autocorrect) == x.autocorrect { None } else { Some(two) };
        opts.set_single(single, double);
        crate::setup::change(wp, |s| {
            s.ext.qc = opts;
            s.ext.smart_quotes = double;
            s.ext.autocorrect = replace;
        });
    }

    /// List Quotes over the box, where 6.2 has it.
    fn draw_list(&self, wp: &Wp, g: &mut Grid, m: usize, (sel, btn): (usize, usize)) {
        use crate::dlg::{self, BOX, SEL};
        let n = QUOTES[m].len() + 1;
        let (w, h) = (46.min(g.cols), (n + 5).min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, QUOTE_TITLES[m]);
        dlg::inner(g, x + 2, y + 1, w.saturating_sub(4), n + 2, "");
        for k in 0..n {
            let r = y + 2 + k;
            let t = match k.checked_sub(1) {
                None => format!("{:<9} By the Language of the Text", mark_text(self.auto[m]).replacen("  ", " ", 1)),
                Some(k) => format!("{:<9} {}", mark_text(QUOTES[m][k].0).replacen("  ", " ", 1), QUOTES[m][k].1),
            };
            let st = if k == sel { SEL } else { BOX };
            g.fill_row(r, x + 3, (x + w).saturating_sub(3), ' ', st);
            g.text(x + 4, r, &t, st);
            wp.hit(r, x + 3, x + w - 3, HitAction::Select(k));
        }
        let by = (y + h).saturating_sub(2);
        dlg::button_hit(wp, g, x + 24, by, "~Select", btn == 0, Some(HitAction::Input(Input::Func(Func::Exit))));
        dlg::button(wp, g, x + 34, by, "Cancel", btn == 1, Input::Func(Func::Cancel));
        g.cursor = Some(if btn == 1 { (x + 35, by) } else { (x + 4, y + 2 + sel) });
    }
}

impl Screen for QuickCorrect {
    fn kind(&self) -> crate::ui::ScreenKind {
        crate::ui::ScreenKind::Menu(0)
    }
    /// A character made with Compose at a mark: that mark.
    fn take_text(&mut self, s: &str) -> bool {
        if let (At::Mark(m), Some(c)) = (self.at, s.chars().next()) {
            self.opts.marks[m] = Some(c);
        }
        true
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        if let (At::Mark(m), Some(_)) = (self.at, self.list) {
            if n <= QUOTES[m].len() {
                self.list_input(&Input::Func(Func::Enter), m, (n, 0));
            }
        } else if let Some(m) = n.checked_sub(MARK_HIT).filter(|&m| m < 4) {
            self.at = At::Mark(m);
        } else if n < QC.len() {
            self.at = At::Item(n);
            return self.act(n);
        }
        let _ = wp;
        Outcome::Keep
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let (At::Mark(m), Some(l)) = (self.at, self.list) {
            self.list_input(i, m, l);
            return Outcome::Keep;
        }
        if let Some(fwd) = step_key(i) {
            self.step(fwd);
            return Outcome::Keep;
        }
        match (i, self.at) {
            (Input::Func(Func::Cancel | Func::Esc), _) => Outcome::Close,
            (Input::Func(Func::Exit), _) | (Input::Func(Func::Enter) | Input::Char(' '), At::Ok) => {
                self.ok(wp);
                Outcome::Close
            }
            // F5: at a mark List Quotes, else the word list
            (Input::Func(Func::List), At::Mark(m)) => {
                self.list_quotes(m);
                Outcome::Keep
            }
            (Input::Func(Func::List), _) => self.act(LIST),
            (Input::Func(Func::Compose), At::Mark(_)) => Outcome::Push(crate::menus::compose()),
            (Input::Func(Func::Enter), At::Mark(_)) => {
                self.step(true);
                Outcome::Keep
            }
            (Input::Func(Func::Enter) | Input::Char(' '), At::Item(k)) => self.act(k),
            (Input::Func(Func::Enter) | Input::Char(' '), At::Cancel) => Outcome::Close,
            // (6.2: a field of one character, no numbers or letters there)
            (Input::Char(c), At::Mark(m)) => {
                if let Some(c) = crate::chargrid::insertable(*c as u32).filter(|c| *c != ' ') {
                    self.opts.marks[m] = Some(c);
                }
                Outcome::Keep
            }
            (Input::Char(c), _) => {
                let lc = c.to_ascii_lowercase();
                match QC.iter().position(|q| q.0.to_ascii_lowercase() == lc).or_else(|| QC.iter().position(|q| mnemonic(q.1) == Some(lc))) {
                    Some(k) => {
                        self.at = At::Item(k);
                        self.act(k)
                    }
                    None => Outcome::Keep,
                }
            }
            _ => Outcome::Keep,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        use crate::dlg::{self, BOX, MN};
        #[cfg(test)]
        dlg::note_answers("QuickCorrect", QC.iter().map(|q| dlg::answer(q.0, q.1)).collect(), vec!['L']);
        let hits = wp.hits.borrow().len();
        // (as 6.2 lays it out; without the blank lines, then without the
        // frames on a screen with fewer lines)
        let room = g.rows.saturating_sub(1);
        let at: [usize; 10] = match room {
            23.. => [3, 4, 5, 8, 9, 10, 13, 15, 17, 19],
            18..=22 => [2, 3, 4, 7, 8, 9, 12, 13, 14, 15],
            _ => [1, 2, 3, 4, 5, 6, 8, 9, 10, 11],
        };
        let h = match room {
            23.. => 23,
            18..=22 => 18,
            _ => 14.min(g.rows),
        };
        let w = 71.min(g.cols);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "QuickCorrect");
        let by = (y + h).saturating_sub(2);
        if room >= 18 {
            dlg::group(g, x + 2, y + at[0] - 1, 41, 5, "Sentence Corrections");
            dlg::group(g, x + 2, y + at[3] - 1, 41, 5, "End of Sentence Corrections");
        }
        // (6.2 shows no numbers while a mark is edited)
        let numbers = !matches!(self.at, At::Mark(_));
        let mn = if numbers { MN } else { BOX };
        let mut cursor = None;
        for (k, q) in QC.iter().take(LIST).enumerate() {
            let row = y + at[k];
            if row >= by {
                continue;
            }
            if numbers {
                g.text(x + 4, row, &format!("{}. ", q.0), MN);
            }
            let mark = match k {
                3..=5 => if self.on(k) { "(■) " } else { "( ) " },
                _ => check(self.on(k)),
            };
            let c = g.text(x + 7, row, mark, BOX);
            if self.at == At::Item(k) {
                label(g, c, row, q.1, true);
                cursor = Some((c, row));
            } else {
                g.text_mn(c, row, q.1, BOX, mn);
            }
            wp.hit(row, x + 1, (x + 41).min((x + w).saturating_sub(1)), HitAction::Select(k));
        }
        // the marks of the quotes
        let head = y + at[SINGLE] - 1;
        for (m, (c, row)) in [(42, at[SINGLE]), (57, at[SINGLE]), (42, at[DOUBLE]), (57, at[DOUBLE])].into_iter().enumerate() {
            let (cx, row) = (x + c, y + row);
            if row >= by || cx + 9 > g.cols {
                continue;
            }
            if m < 2 {
                g.text(cx - 1 - m, head, ["Open", "Close"][m], BOX);
            }
            let st = if self.at == At::Mark(m) { dlg::SEL } else { BOX };
            g.text(cx, row, &mark_text(self.opts.marks[m].unwrap_or(self.auto[m])), st);
            if self.at == At::Mark(m) {
                cursor = Some((cx, row));
            }
            wp.hit(row, cx, cx + 9, HitAction::Select(MARK_HIT + m));
        }
        // the word list, or at a mark List Quotes
        let f5 = Input::Func(Func::List);
        if numbers {
            crate::fileprompt::key_button_focus(wp, g, x + 4, by, "Replacement Word ~List... F5", Some(f5), self.at == At::Item(LIST));
            if self.at == At::Item(LIST) {
                cursor = Some((x + 5, by));
            }
        } else {
            crate::fileprompt::key_button(wp, g, x + 4, by, "List Quotes... F5", Some(f5));
        }
        dlg::ok_cancel(wp, g, x, w, by, self.at == At::Ok, self.at == At::Cancel, Input::Func(Func::Exit));
        g.cursor = cursor.or(Some(((x + w).saturating_sub(if self.at == At::Cancel { 9 } else { 18 }), by)));
        if let (At::Mark(m), Some(l)) = (self.at, self.list) {
            // (the box behind the list takes no clicks)
            wp.hits.borrow_mut().truncate(hits);
            self.draw_list(wp, g, m, l);
        }
    }
}

// ------------------------------------------- the replacement word list

/// A line of the list: the language it is for (None: all), the word, what
/// replaces it, and whether it comes from the built-in list.
#[derive(Clone, Debug, PartialEq)]
pub struct QcEntry {
    pub lang: Option<String>,
    pub word: String,
    pub repl: String,
    pub builtin: bool,
}

/// The list as it acts in the language `lang`: the user's entries, then
/// the built-in ones the user has not changed or taken off.
pub fn entries(lang: &str) -> Vec<QcEntry> {
    let user = crate::aids::user_entries();
    let mut v: Vec<QcEntry> = user.iter().filter(|u| !u.2.is_empty()).map(|u| QcEntry { lang: u.0.clone(), word: u.1.clone(), repl: u.2.clone(), builtin: false }).collect();
    for (a, b) in crate::aids::builtin_for(lang) {
        if !user.iter().any(|u| u.1.eq_ignore_ascii_case(a)) {
            v.push(QcEntry { lang: None, word: a.to_string(), repl: b.to_string(), builtin: true });
        }
    }
    v.sort_by_key(|e| (e.word.to_lowercase(), e.lang.clone()));
    v
}

fn read_list() -> Vec<String> {
    match std::fs::read_to_string(crate::aids::user_list_path()) {
        Ok(t) => t.lines().map(String::from).collect(),
        Err(_) => vec!["# QuickCorrect: wrong=right   (or DE:wrong=right for one language; !word: not corrected)".into()],
    }
}

fn write_list(lines: &[String]) -> std::io::Result<()> {
    std::fs::create_dir_all(crate::settings::config_dir())?;
    let mut t = lines.join("\n");
    t.push('\n');
    std::fs::write(crate::aids::user_list_path(), t)?;
    crate::aids::reload_user_list();
    Ok(())
}

/// The word of a line of the list file and its language (None: not an entry).
fn line_word(l: &str) -> Option<(Option<String>, String)> {
    let l = l.trim();
    if l.is_empty() || l.starts_with('#') {
        return None;
    }
    if let Some(w) = l.strip_prefix('!') {
        return Some((None, w.trim().to_string()));
    }
    let (a, _) = l.split_once('=')?;
    match a.split_once(':') {
        Some((lg, w)) if lg.len() == 2 && lg.chars().all(|c| c.is_ascii_alphabetic()) => Some((Some(lg.to_ascii_uppercase()), w.trim().to_string())),
        _ => Some((None, a.trim().to_string())),
    }
}

/// Add (or change) an entry; `old` is the word it had before.
pub fn set_entry(lang: Option<&str>, old: Option<&str>, word: &str, repl: &str) -> std::io::Result<()> {
    let (word, repl) = (word.trim(), repl.trim());
    let mut lines = read_list();
    lines.retain(|l| match line_word(l) {
        Some((lg, w)) => !((lg.as_deref() == lang || lg.is_none() && l.trim_start().starts_with('!')) && (w == word || Some(w.as_str()) == old)),
        None => true,
    });
    // (a word taken off the built-in list stays off when its entry is renamed)
    if let Some(o) = old.filter(|o| *o != word && crate::aids::is_builtin(o)) {
        lines.push(format!("!{o}"));
    }
    lines.push(match lang {
        Some(l) => format!("{l}:{word}={repl}"),
        None => format!("{word}={repl}"),
    });
    write_list(&lines)
}

/// Take an entry off the list (a built-in one with a line `!word`).
pub fn delete_entry(e: &QcEntry) -> std::io::Result<()> {
    let mut lines = read_list();
    lines.retain(|l| !matches!(line_word(l), Some((lg, w)) if w == e.word && lg == e.lang && !l.trim_start().starts_with('!')));
    if crate::aids::is_builtin(&e.word) {
        lines.push(format!("!{}", e.word));
    }
    write_list(&lines)
}

thread_local! {
    /// The word an Add or Edit just wrote (the list puts the bar on it).
    static SELECT: RefCell<Option<String>> = const { RefCell::new(None) };
}

struct QcList {
    sel: Cell<usize>,
    top: Cell<usize>,
    /// The place with the focus: the list, Add, Edit, Delete, Close (`QL_KEYS`).
    focus: crate::dlg::Focus,
}

/// What Enter (or Space) does on the places of the list after the list itself.
const QL_KEYS: [char; 4] = ['a', 'e', 'd', '0'];

impl QcList {
    fn new() -> QcList {
        QcList { sel: Cell::new(0), top: Cell::new(0), focus: crate::dlg::Focus::new(0) }
    }

    fn list(&self, wp: &Wp) -> Vec<QcEntry> {
        let v = entries(&crate::spell::current_lang(wp));
        if let Some(w) = SELECT.with(|s| s.borrow_mut().take()) {
            if let Some(k) = v.iter().position(|e| e.word == w) {
                self.sel.set(k);
            }
        }
        self.sel.set(self.sel.get().min(v.len().saturating_sub(1)));
        v
    }

    fn rows(g_rows: usize) -> usize {
        g_rows.saturating_sub(10).clamp(3, 14)
    }
}

/// Word, then Replacement: the prompts of Add and Edit.
fn ask(old: Option<QcEntry>) -> Box<dyn Screen> {
    let (w0, r0) = old.as_ref().map_or((String::new(), String::new()), |e| (e.word.clone(), e.repl.clone()));
    Prompt::new("Word:", &w0, move |_, s| {
        let word = s.filter(|s| !s.trim().is_empty())?.trim().to_string();
        Some(Prompt::new("Replacement:", &r0, move |wp, s| {
            if let Some(repl) = s.filter(|s| !s.trim().is_empty()) {
                let lang = old.as_ref().and_then(|e| e.lang.clone());
                let before = old.as_ref().map(|e| e.word.as_str());
                match set_entry(lang.as_deref(), before, &word, &repl) {
                    Ok(()) => SELECT.with(|s| *s.borrow_mut() = Some(word.clone())),
                    Err(e) => wp.flash(&format!("ERROR: {e}")),
                }
            }
            None
        }) as Box<dyn Screen>)
    })
}

impl Screen for QcList {
    fn kind(&self) -> crate::ui::ScreenKind {
        crate::ui::ScreenKind::Menu(0)
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // the focus: Tab and Shift-Tab, the arrows too when the list does
        // not have it; Enter or Space on a button presses it
        let tab = matches!(i, Input::Func(Func::Tab | Func::MarRel));
        if (tab || self.focus.at != 0) && self.focus.key(i, QL_KEYS.len() + 1) {
            return Outcome::Keep;
        }
        if self.focus.at > 0 && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
            let k = QL_KEYS[self.focus.at - 1];
            return self.input(wp, &Input::Char(k));
        }
        let v = self.list(wp);
        let n = v.len();
        let page = Self::rows(wp.rows);
        let sel = self.sel.get();
        let to = |k: usize| k.min(n.saturating_sub(1));
        match i {
            Input::Func(Func::Up) => self.sel.set(sel.saturating_sub(1)),
            Input::Func(Func::Down) => self.sel.set(to(sel + 1)),
            Input::Func(Func::PgUp | Func::ScreenUp) => self.sel.set(sel.saturating_sub(page)),
            Input::Func(Func::PgDn | Func::ScreenDown) => self.sel.set(to(sel + page)),
            Input::Func(Func::Home) => self.sel.set(0),
            Input::Func(Func::End) => self.sel.set(to(n)),
            Input::Char('a' | 'A' | '1') => return Outcome::Push(ask(None)),
            Input::Char('e' | 'E' | '2') | Input::Func(Func::Enter) if n > 0 => return Outcome::Push(ask(Some(v[sel].clone()))),
            Input::Char('d' | 'D' | '3') | Input::Func(Func::Del) if n > 0 => {
                if let Err(e) = delete_entry(&v[sel]) {
                    wp.flash(&format!("ERROR: {e}"));
                }
            }
            Input::Func(Func::Cancel | Func::Esc | Func::Exit | Func::Enter) | Input::Char('0' | 'c' | 'C') => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.sel.set(n);
        self.focus.at = 0;
        if double { self.input(wp, &Input::Char('e')) } else { Outcome::Keep }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        use crate::dlg::{BOX, MN, SEL};
        let v = self.list(wp);
        let rows = Self::rows(g.rows);
        let w = 62.min(g.cols);
        let h = (rows + 7).min(g.rows.saturating_sub(1));
        let (x, y) = crate::dlg::place(g, w, h);
        crate::dlg::frame(g, x, y, w, h, "QuickCorrect Replacement Word List");
        let lw = w.saturating_sub(4);
        crate::dlg::inner(g, x + 2, y + 1, lw, rows + 3, "");
        let col = 24.min(lw / 2);
        g.text(x + 4, y + 2, "Word", MN);
        g.text(x + 4 + col, y + 2, "Replacement", MN);
        let sel = self.sel.get();
        let mut top = self.top.get().min(sel);
        if sel >= top + rows {
            top = sel + 1 - rows;
        }
        self.top.set(top);
        for (r, (k, e)) in v.iter().enumerate().skip(top).take(rows).enumerate() {
            let row = y + 3 + r;
            let st = if k == sel { SEL } else { BOX };
            g.fill_row(row, x + 3, x + 2 + lw - 1, ' ', st);
            let word = match &e.lang {
                Some(l) => format!("{l}:{}", e.word),
                None => e.word.clone(),
            };
            let word: String = word.chars().take(col.saturating_sub(1)).collect();
            g.text(x + 4, row, &word, st);
            let repl: String = e.repl.chars().take(lw.saturating_sub(col + 3)).collect();
            g.text(x + 4 + col, row, &repl, st);
            wp.hit(row, x + 3, x + 2 + lw - 1, HitAction::Select(k));
        }
        if v.is_empty() {
            g.text(x + 4, y + 3, "(the list is empty)", BOX);
        }
        let by = y + h - 2;
        let mut c = x + 2;
        let mut at = None;
        for (k, (label, key)) in [("~Add Entry...", 'a'), ("~Edit Entry...", 'e'), ("~Delete Entry", 'd')].into_iter().enumerate() {
            if self.focus.is(k + 1) {
                at = Some((c + 1, by));
            }
            c = crate::dlg::button(wp, g, c, by, label, self.focus.is(k + 1), Input::Char(key)) + 1;
        }
        crate::dlg::button(wp, g, x + w - 10, by, "Close", self.focus.is(QL_KEYS.len()), Input::Func(Func::Exit));
        if self.focus.is(QL_KEYS.len()) {
            at = Some((x + w - 9, by));
        }
        g.cursor = at.or(Some((x + 4, y + 3 + sel.saturating_sub(top))));
    }
}
