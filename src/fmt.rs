//! Shift-F8 Format codes beyond the core layout codes: hyphenation zone,
//! line height, line numbering, paper size/type and labels, block protect,
//! conditional end of page, advance, decimal/align character, language,
//! overstrike, printer functions, underline mode, border options, hard
//! tabs, `[ISRt]`, `[/]` …  All live in the stream as `Code::Fmt(Fmt)`.
//!
//! This module holds the model, Reveal Codes names, the stream encoding,
//! the WP 5.x import, the "format state" at a position and the page
//! numbering helpers used by printing.

use crate::doc::*;

/// Word or letter spacing (Format: Printer Functions, 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spacing {
    Normal,
    Optimal,
    /// Percent of optimal.
    Percent(u16),
}

impl Spacing {
    pub fn name(self) -> String {
        match self {
            Spacing::Normal => "Normal".into(),
            Spacing::Optimal => "Optimal".into(),
            Spacing::Percent(p) => format!("{p}%"),
        }
    }
    /// As Reveal Codes and the menu show it: 5.1 writes `80% of Optimal`.
    pub fn shown(self) -> String {
        match self {
            Spacing::Percent(p) if !crate::dlg::on() => format!("{p}% of Optimal"),
            s => s.name(),
        }
    }
    fn parse(s: &str) -> Spacing {
        match s {
            "Normal" => Spacing::Normal,
            "Optimal" | "" => Spacing::Optimal,
            p => Spacing::Percent(p.trim_end_matches('%').parse().unwrap_or(100)),
        }
    }
    /// Scale factor in percent.
    pub fn pct(self) -> i32 {
        match self {
            Spacing::Percent(p) => p as i32,
            _ => 100,
        }
    }
}

/// Advance (Format: Other, 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adv {
    Up,
    Down,
    ToLine,
    Left,
    Right,
    ToPos,
}

impl Adv {
    pub fn name(self) -> &'static str {
        match self {
            Adv::Up => "AdvUp",
            Adv::Down => "AdvDn",
            Adv::ToLine => "AdvToLn",
            Adv::Left => "AdvLft",
            Adv::Right => "AdvRgt",
            Adv::ToPos => "AdvToPos",
        }
    }
    const ALL: [Adv; 6] = [Adv::Up, Adv::Down, Adv::ToLine, Adv::Left, Adv::Right, Adv::ToPos];
}

/// Format: Line Numbering.
#[derive(Clone, Debug, PartialEq)]
pub struct LineNum {
    pub count_blank: bool,
    pub every: u32,
    /// Position of the number from the left paper edge (WPU).
    pub pos: i32,
    pub start: u32,
    pub restart: bool,
}

impl Default for LineNum {
    fn default() -> Self {
        LineNum { count_blank: true, every: 1, pos: 720, start: 1, restart: true }
    }
}

/// Format: Labels.
#[derive(Clone, Debug, PartialEq)]
pub struct Labels {
    pub w: i32,
    pub h: i32,
    pub cols: u32,
    pub rows: u32,
    pub top: i32,
    pub left: i32,
    pub gap_col: i32,
    pub gap_row: i32,
    pub ml: i32,
    pub mr: i32,
    pub mt: i32,
    pub mb: i32,
}

impl Default for Labels {
    /// 3 × 10 address labels (2.63" × 1") on Letter, like WP's LABELS.WPM.
    fn default() -> Self {
        Labels { w: 3156, h: 1200, cols: 3, rows: 10, top: 600, left: 228, gap_col: 168, gap_row: 0, ml: 180, mr: 120, mt: 120, mb: 0 }
    }
}

/// Paper size/type as in `[Paper Sz/Typ:8.5" x 11",Standard]`.  Landscape
/// is simply width > height.
#[derive(Clone, Debug, PartialEq)]
pub struct Paper {
    pub w: i32,
    pub h: i32,
    pub ty: String,
    pub labels: Option<Labels>,
}

impl Paper {
    pub fn landscape(&self) -> bool {
        self.w > self.h
    }
}

/// A paragraph or page border (Graphics, Borders): one line style for
/// all four sides and a gray fill behind the text (% of black, 0 = none)
/// — or, in `deco`, everything a border can be (each side its own line
/// and colour, spacing, round corners, a shadow, any fill); `line` and
/// `fill` are then the nearest plain border.  Make one with
/// `Border::from_deco`, read it with `Border::deco`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Border {
    pub line: LineStyle,
    pub fill: u8,
    /// Set only when `line` and `fill` do not say it all (the value is
    /// kept in a list that lives as long as the program).
    pub deco: Option<&'static crate::linefill::Deco>,
}

impl Default for Border {
    fn default() -> Self {
        Border { line: LineStyle::Single, fill: 0, deco: None }
    }
}

impl Border {
    /// `Single`, `Double;Fill 10%` — as Reveal Codes shows it.
    pub fn text(&self) -> String {
        if let Some(d) = self.deco {
            return crate::linefill::deco_text(d);
        }
        if self.fill > 0 { format!("{};Fill {}%", self.line.name(), self.fill) } else { self.line.name().to_string() }
    }
    /// All of the border.
    pub fn deco(&self) -> crate::linefill::Deco {
        self.deco.copied().unwrap_or(crate::linefill::Deco::plain(self.line as u8, self.fill))
    }
    /// The border that is `d` (a plain one when one line style and a
    /// gray fill say it all).
    pub fn from_deco(d: crate::linefill::Deco) -> Border {
        match d.as_plain() {
            Some((style, fill)) if style < 7 => Border { line: LineStyle::ALL[style as usize], fill, deco: None },
            _ => {
                let line = d.sides.iter().find(|p| !p.is_none()).map_or(LineStyle::None, |p| p.to_line(&[]));
                let fill = if d.fill.is_none() { 0 } else { crate::fmt_build::gray_of_rgb((crate::linefill::fill_flat(&d.fill) >> 16) as u8, (crate::linefill::fill_flat(&d.fill) >> 8) as u8, crate::linefill::fill_flat(&d.fill) as u8).unwrap_or(0).max(1) };
                Border { line, fill, deco: Some(crate::linefill::intern(d)) }
            }
        }
    }
    fn to_stream(b: &Option<Border>) -> String {
        b.map(|b| format!(";{};{}{}", b.line as usize, b.fill, b.deco.map(|d| format!(";{}", crate::linefill::deco_to_str(d))).unwrap_or_default())).unwrap_or_default()
    }
    fn from_stream(line: &str, fill: &str, deco: &str) -> Option<Border> {
        let plain = Border { line: LineStyle::from_index(line.parse().ok()?)?, fill: fill.parse::<u8>().unwrap_or(0).min(100), deco: None };
        Some(crate::linefill::deco_from_str(deco).map_or(plain, Border::from_deco))
    }
}

/// Where the lines of a column border go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColSides {
    /// A vertical line in every gutter.
    Between,
    /// A box around all the columns.
    Outside,
    /// Both.
    All,
}

impl ColSides {
    pub const ALL: [ColSides; 3] = [ColSides::Between, ColSides::Outside, ColSides::All];
    pub fn name(self) -> &'static str {
        ["Between", "Outside", "All"][self as usize]
    }
    pub fn between(self) -> bool {
        self != ColSides::Outside
    }
    pub fn outside(self) -> bool {
        self != ColSides::Between
    }
}

/// A border of text columns (Graphics, Borders, Columns): line style,
/// gray fill behind the columns (with an outside border) and the sides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColBorder {
    pub b: Border,
    pub sides: ColSides,
}

impl Default for ColBorder {
    fn default() -> Self {
        ColBorder { b: Border::default(), sides: ColSides::Between }
    }
}

/// How a number is written (6.x: Numbering Method of the page number,
/// the secondary page number, chapter, volume and of counters).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum NumMethod {
    #[default]
    Numbers,
    LowerLetters,
    UpperLetters,
    LowerRoman,
    UpperRoman,
}

impl NumMethod {
    pub const ALL: [NumMethod; 5] = [NumMethod::Numbers, NumMethod::LowerLetters, NumMethod::UpperLetters, NumMethod::LowerRoman, NumMethod::UpperRoman];
    pub fn name(self) -> &'static str {
        ["Numbers", "Lower Letters", "Upper Letters", "Lower Roman", "Upper Roman"][self as usize]
    }
    /// The name in a code of Reveal Codes, as the real 6.2 writes it there.
    pub fn code_name(self) -> &'static str {
        ["Numbers", "Lowercase Letters", "Uppercase Letters", "Lowercase Roman", "Uppercase Roman"][self as usize]
    }
    pub fn from_index(k: usize) -> NumMethod {
        Self::ALL.get(k).copied().unwrap_or_default()
    }
    /// The number written this way (letters: a … z, aa … zz, aaa …).
    pub fn text(self, n: u32) -> String {
        match self {
            NumMethod::Numbers => n.to_string(),
            NumMethod::LowerLetters => num_letters(n),
            NumMethod::UpperLetters => num_letters(n).to_uppercase(),
            NumMethod::LowerRoman if n > 0 => roman(n),
            NumMethod::UpperRoman if n > 0 => roman(n).to_uppercase(),
            _ => n.to_string(),
        }
    }
    /// A number as typed: `12`, `xii`, `XII`, `c`, `AA` — its value and
    /// the method it is written in (`hint`: the method in use, which
    /// decides between a letter and a roman numeral).
    pub fn parse(s: &str, hint: NumMethod) -> Option<(u32, NumMethod)> {
        let s = s.trim();
        if let Ok(n) = s.parse::<u32>() {
            return Some((n, NumMethod::Numbers));
        }
        let upper = s.chars().next()?.is_ascii_uppercase();
        let letters = || {
            let c = s.chars().next()?.to_ascii_lowercase();
            (c.is_ascii_lowercase() && s.chars().all(|d| d.to_ascii_lowercase() == c)).then(|| (c as u32 - 'a' as u32 + 1) + 26 * (s.chars().count() as u32 - 1))
        };
        let as_letters = |n| (n, if upper { NumMethod::UpperLetters } else { NumMethod::LowerLetters });
        let as_roman = |n| (n, if upper { NumMethod::UpperRoman } else { NumMethod::LowerRoman });
        if matches!(hint, NumMethod::LowerLetters | NumMethod::UpperLetters) {
            letters().map(as_letters).or_else(|| parse_roman(s).map(as_roman))
        } else {
            parse_roman(s).map(as_roman).or_else(|| letters().map(as_letters))
        }
    }
}

/// a … z, aa … zz, aaa … (0 is `0`).
pub fn num_letters(n: u32) -> String {
    if n == 0 {
        return "0".into();
    }
    let c = (b'a' + ((n - 1) % 26) as u8) as char;
    std::iter::repeat_n(c, ((n - 1) / 26 + 1).min(40) as usize).collect()
}

/// What a `Fmt::PgNum` code does to its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumOp {
    Set(u32),
    Method(NumMethod),
    Inc,
    Dec,
    /// The number, shown in the text.
    Disp,
}

/// The four numbers of page numbering as Reveal Codes names them, as the
/// boxes name them, and as a Page Number Format names them.
pub const NUM_CODE: [&str; 4] = ["Pg Num", "Sec Pg Num", "Chap Num", "Vol Num"];
pub const NUM_NAME: [&str; 4] = ["Page Number", "Secondary Page Number", "Chapter Number", "Volume Number"];
pub const NUM_FIELD: [&str; 4] = ["[page #]", "[scndy pg #]", "[chpt #]", "[vol #]"];
/// The characters that stand for the four numbers in a Page Number
/// Format (`^B` is the page number, as in 5.1).
pub const NUM_CHAR: [char; 4] = ['\u{2}', '\u{3}', '\u{4}', '\u{5}'];

/// How drop caps are made (6.x: Drop Cap, Edit): the options beyond the
/// height and "in margin" of the `[Drop Cap]` code itself.
#[derive(Clone, Debug, PartialEq)]
pub struct DropOpt {
    /// Characters that are dropped; 0 = the first word of the paragraph.
    pub chars: u8,
    /// Font of the cap (empty: that of the text).
    pub font: String,
    /// Attributes the cap has besides those of the text (bold, italic …).
    pub attrs: AttrSet,
    /// Percent of the cap's width that stands out in the left margin
    /// (a `[Drop Cap:n,Margin]` is 100 whatever this says).
    pub pct: u8,
    /// The text keeps clear of the cap; off: it runs through it.
    pub wrap: bool,
    /// 6.x Shift Text Left/Right: the text beside the cap moved this far
    /// to the right (WPU; to the left when below 0).
    pub shift: i32,
}

impl Default for DropOpt {
    fn default() -> Self {
        DropOpt { chars: 1, font: String::new(), attrs: AttrSet(0), pct: 0, wrap: true, shift: 0 }
    }
}

impl DropOpt {
    pub const MAX_CHARS: u8 = 40;
    /// The farthest Shift Text Left/Right moves the text (2").
    pub const MAX_SHIFT: i32 = 2400;
    /// `2 Chars;Arial;Bold;50% in Margin;No Wrap` — what differs from the
    /// plain drop cap (`Default` when nothing does).
    pub fn text(&self) -> String {
        let mut p: Vec<String> = vec![];
        match self.chars {
            0 => p.push("First Word".into()),
            1 => {}
            n => p.push(format!("{n} Chars")),
        }
        if !self.font.is_empty() {
            p.push(self.font.clone());
        }
        p.extend(self.attrs.iter().map(|a| a.mnemonic().to_string()));
        if self.pct > 0 {
            p.push(format!("{}% in Margin", self.pct));
        }
        if !self.wrap {
            p.push("No Wrap".into());
        }
        if self.shift != 0 {
            p.push(format!("Shift {} {}", if self.shift > 0 { "Right" } else { "Left" }, crate::doc::fmt_inches(self.shift.abs())));
        }
        if p.is_empty() { "Default".into() } else { p.join(";") }
    }
    /// The options for a drop cap at `k` of `els`: the last
    /// `[Drop Cap Def]` before it.
    pub fn before(els: &[El], k: usize) -> DropOpt {
        els[..k.min(els.len())]
            .iter()
            .rev()
            .find_map(|e| match e {
                El::Code(Code::Fmt(Fmt::DropCapOpt(o))) => Some((**o).clone()),
                _ => None,
            })
            .unwrap_or_default()
    }
    /// The dropped characters of a paragraph whose cap is `els[k]`: how
    /// many elements, all of them characters, from `k` on.
    pub fn span(&self, els: &[El], k: usize) -> usize {
        let avail = els[k.min(els.len())..].iter().take_while(|e| matches!(e, El::Ch(_))).count();
        self.count(els[k.min(els.len())..].iter().map_while(|e| match e {
            El::Ch(c) => Some(*c),
            _ => None,
        }))
        .min(avail)
        .max(1)
    }
    /// How many of the characters `it` (the paragraph from the cap on)
    /// are dropped.
    pub fn count(&self, it: impl Iterator<Item = char>) -> usize {
        match self.chars {
            0 => it.take(Self::MAX_CHARS as usize).take_while(|c| !c.is_whitespace()).count().max(1),
            n => n as usize,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fmt {
    /// `[HZone:10%,4%]`
    HZone { left: u8, right: u8 },
    /// `[/]` — cancel hyphenation of the following word (Home,/).
    CancelHyph,
    /// `[Ln Height:Auto]` / `[Ln Height:0.167"]`
    LnHeight(Option<i32>),
    /// `[Ln Num:On]` / `[Ln Num:Off]`
    LnNum(Option<LineNum>),
    /// `[Just Lim:60,400]` (percent; expand 0 = unlimited)
    JustLim { compress: u16, expand: u16 },
    /// `[Force:Odd]` / `[Force:Even]`
    Force { odd: bool },
    /// `[Pg Num:iv]` — new page number in roman numerals.
    PgNumRoman(u32),
    /// `[Pg Num Style:Page ^B]`
    PgNumStyle(String),
    /// `[Insert Pg Num:^B]`
    InsertPgNum(String),
    /// `[Paper Sz/Typ:8.5" x 11",Standard]`
    Paper(Paper),
    /// `[Block Pro:On]` / `[Block Pro:Off]`
    BlockPro(bool),
    /// `[Cndl EOP:3]`
    CndlEop(u32),
    /// `[AdvUp:0.1"]` … `[AdvToPos:3"]`
    Adv(Adv, i32),
    /// `[Decml/Algn Char:,,.]`
    DecAlign { dec: char, thou: char },
    /// `[Lang:DE]`
    Lang(String),
    /// `[Ovrstk:e´]`: the characters, and private characters for the
    /// attribute codes between them (`crate::ovrstk`)
    Ovrstk(String),
    /// `[Kern:On]` / `[Kern:Off]`
    Kern(bool),
    /// `[Num Form:Old Style,Tabular]` / `[Num Form:Default]` — the
    /// figures of the font to use (an addition of this program, the
    /// OpenType features `lnum`, `onum`, `pnum`, `tnum`): `figures` 0 as
    /// the font has them, 1 lining, 2 old style; `width` 0 as the font has
    /// them, 1 proportional, 2 tabular.
    NumForm { figures: u8, width: u8 },
    /// `[Ptr Cmnd:…]`
    PtrCmnd(String),
    /// `[Wrd/Ltr Spacing:Optimal,Optimal]`
    WrdLtr { word: Spacing, letter: Spacing },
    /// `[Bline:On]` / `[Bline:Off]`
    Bline(bool),
    /// `[Leading Adj:0",0"]`
    LeadingAdj { primary: i32, secondary: i32 },
    /// `[Undrln:Spaces,Tabs]`
    Undrln { spaces: bool, tabs: bool },
    /// `[Brdr Opt]` — 6 line styles × (width, shading %, spacing, length).
    BrdrOpt(Vec<i32>),
    /// `[Para Border:Single;Fill 10%]` / `[Para Border:Off]` — a box
    /// around every paragraph from the one this code is in (borders.rs).
    ParaBorder(Option<Border>),
    /// `[Page Border:Double]` / `[Page Border:Off]` — a box around the
    /// text area of every page from the one this code is on.
    PageBorder(Option<Border>),
    /// `[Col Border:Between;Single]` / `[Col Border:Off]` — lines between
    /// and around the text columns that are turned on after this code
    /// (borders.rs).
    ColBorder(Option<ColBorder>),
    /// Hard tabs `[TAB]` `[CNTR TAB]` `[RGT TAB]` `[DEC TAB]` (Home,Tab …).
    HardTab(TabKind),
    /// `[Dec Tab]` from Tab Align (Ctrl-F6).
    DecTab,
    /// `[ISRt]` invisible soft return (Home,Enter).
    ISRt,
    /// `[Drop Cap:3]` / `[Drop Cap:3,Margin]` — the next character is
    /// printed `lines` lines high, the text beside it (or, `margin`, the
    /// letter out in the left margin).
    DropCap { lines: u8, margin: bool },
    /// `[Drop Cap Def:2 Chars;Bold;50% in Margin]` — how the drop caps
    /// that follow are made: how many characters, their font and
    /// attributes, how far out in the margin, text beside them or not.
    DropCapOpt(Box<DropOpt>),
    /// `[Subdivide Page:2,1]` / `[Subdivide Page:Off]` — columns × rows of
    /// logical pages on the sheet, from the page this code is on (pagex.rs).
    Subdivide(Option<(u32, u32)>),
    /// `[Delay:3]` — the codes it holds take effect that many pages after
    /// the page this code is on.
    Delay(u32, Vec<El>),
    /// `[Dbl-Sided Print:Long Edge]` — 0 none, 1 long edge, 2 short edge.
    Duplex(u8),
    /// `[Binding Width:0.5"]` — room added at the bound edge of every page.
    Binding(i32),
    /// `[Color:Red]` / `[Color:50%,20%,10%]` — print colour of the text
    /// that follows (Ctrl-F8, 5): red, green and blue in percent.
    Color(u8, u8, u8),
    /// `[New Ftn Num:3]` / `[New End Num:3]` — the next footnote (endnote)
    /// has this number.
    NoteNum { end: bool, n: u32 },
    /// `[Ftn Opt]` / `[End Opt]` — footnote (endnote) options for the
    /// notes that follow (notes.rs).
    NoteOpt(Box<crate::notes::NoteOpts>),
    /// `[Endnote Placement]` — the endnotes up to here are printed here.
    EndPlace,
    /// `[Lft Mar Adj:0.5"]` — paragraph margins: added to the left margin
    /// from the paragraph this code is in (may be negative).
    ParaLeft(i32),
    /// `[Rgt Mar Adj:0.5"]` — added to the right margin.
    ParaRight(i32),
    /// `[First Ln Ind:0.3"]` — the first line of every paragraph starts
    /// this much further in (negative: further out).
    FirstIndent(i32),
    /// `[Para Spacing:1.5]` — lines from the last line of a paragraph to
    /// the first of the next, in hundredths (100 = no extra space).
    ParaSpacing(u32),
    /// `[End Cntr/Align]` — ends a [Center], [Flsh Rgt] or aligning tab:
    /// what follows continues from where that text ended.
    EndCenter,
    /// `[Dot Lead Char:-,2]` — the character of dot leaders and the number
    /// of spaces between two of them.
    DotLeader { ch: char, spaces: u8 },
    /// The numbers of 6.x page numbering: `[Pg Num Meth:Uppercase Roman]`,
    /// `[Sec Pg Num Set:3]`, `[Chap Num Inc]`, `[Vol Num Dec]`,
    /// `[Chap Num Disp]` … — `which`: 0 page, 1 secondary page, 2 chapter,
    /// 3 volume.  (A new page number in numbers is `Code::PageNumber`.)
    PgNum { which: u8, op: NumOp },
    /// `[Cntr Pgs:On]` / `[Cntr Pgs:Off]` — every page from this one is
    /// centred top to bottom.
    CenterPages(bool),
    /// `[Header Sep:0.2"]` / `[Footer Sep:0.2"]` — the room between a
    /// header and the text below it (a footer and the text above it).
    HfSep { footer: bool, dist: i32 },
    /// `[Bar Code:123456789]` — a POSTNET bar code of the ZIP code: the 5,
    /// 9 or 11 digits (barcode.rs).
    BarCode(String),
    /// `[Count Disp:Figure Box]`, `[Count Inc:Step 2]` … — sets, raises,
    /// lowers, numbers or shows one level of a counter (counters.rs).
    Counter { name: String, level: u8, op: crate::counters::CountOp },
    /// `[Filename]` / `[Path and Filename]` — shows the name of the
    /// document's file as it is at the time (counters.rs).
    FileName { path: bool },
    /// Stands where a `[Delay]` or `[Binding Width]` was in the copy of
    /// the document that layout works on (pagex.rs); never in a document.
    Nop,
}

impl Fmt {
    /// Codes that take room on the screen (the cursor stops on them).
    pub fn occupies_space(&self) -> bool {
        matches!(self, Fmt::HardTab(_) | Fmt::DecTab | Fmt::Ovrstk(_) | Fmt::InsertPgNum(_) | Fmt::PgNum { op: NumOp::Disp, .. } | Fmt::BarCode(_))
            || matches!(self, Fmt::Counter { op: crate::counters::CountOp::Disp, .. } | Fmt::FileName { .. })
    }
    /// Tab-like codes: the tab kind they force.
    pub fn tab_kind(&self) -> Option<TabKind> {
        match self {
            Fmt::HardTab(k) => Some(*k),
            Fmt::DecTab => Some(TabKind::Decimal),
            _ => None,
        }
    }
    pub fn same_kind(&self, o: &Fmt) -> bool {
        // (footnote and endnote codes are different codes)
        let ends = |f: &Fmt| match f {
            Fmt::NoteNum { end, .. } => Some(*end),
            Fmt::NoteOpt(n) => Some(n.end),
            Fmt::HfSep { footer, .. } => Some(*footer),
            _ => None,
        };
        // (a number's method replaces a method, its new value a new value)
        let nums = |f: &Fmt| match f {
            Fmt::PgNum { which, op } => Some((*which, std::mem::discriminant(op))),
            _ => None,
        };
        std::mem::discriminant(self) == std::mem::discriminant(o)
            && ends(self) == ends(o)
            && nums(self) == nums(o)
            && !matches!(self, Fmt::PgNum { op: NumOp::Inc | NumOp::Dec | NumOp::Disp, .. })
            && !matches!(self, Fmt::EndPlace | Fmt::EndCenter)
            && !matches!(self, Fmt::HardTab(_) | Fmt::DecTab | Fmt::ISRt | Fmt::CancelHyph | Fmt::Ovrstk(_) | Fmt::InsertPgNum(_) | Fmt::Adv(..) | Fmt::BlockPro(_) | Fmt::PtrCmnd(_) | Fmt::DropCap { .. } | Fmt::Delay(..) | Fmt::BarCode(_))
            && !matches!(self, Fmt::Counter { .. } | Fmt::FileName { .. })
    }

    /// The Reveal Codes token.
    pub fn reveal(&self) -> String {
        match self {
            Fmt::HZone { left, right } => format!("[HZone:{left}%,{right}%]"),
            Fmt::CancelHyph => "[/]".into(),
            Fmt::LnHeight(None) => "[Ln Height:Auto]".into(),
            Fmt::LnHeight(Some(h)) => format!("[Ln Height:{}]", fmt_inches(*h)),
            Fmt::LnNum(n) => format!("[Ln Num:{}]", if n.is_some() { "On" } else { "Off" }),
            // (0: no limit, which 5.1 shows as `Unl`)
            Fmt::JustLim { compress, expand: 0 } => format!("[Just Lim:{compress},Unl]"),
            Fmt::JustLim { compress, expand } => format!("[Just Lim:{compress},{expand}]"),
            Fmt::Force { odd } => format!("[Force:{}]", if *odd { "Odd" } else { "Even" }),
            Fmt::PgNumRoman(n) => format!("[Pg Num:{}]", roman(*n)),
            Fmt::PgNumStyle(s) => format!("[Pg Num Style:{}]", caret_text(s)),
            Fmt::InsertPgNum(s) => format!("[Insert Pg Num:{}]", caret_text(s)),
            Fmt::Paper(p) => {
                let ty = if p.labels.is_some() && p.ty == "Labels" { "Labels".to_string() } else { p.ty.clone() };
                format!("[Paper Sz/Typ:{} x {},{}]", fmt_inches(p.w), fmt_inches(p.h), ty)
            }
            Fmt::BlockPro(on) => format!("[Block Pro:{}]", if *on { "On" } else { "Off" }),
            Fmt::CndlEop(n) => format!("[Cndl EOP:{n}]"),
            Fmt::Adv(a, v) => format!("[{}:{}]", a.name(), fmt_inches(*v)),
            Fmt::DecAlign { dec, thou } => format!("[Decml/Algn Char:{dec},{thou}]"),
            Fmt::Lang(l) => format!("[Lang:{l}]"),
            Fmt::Ovrstk(s) => format!("[Ovrstk:{}]", crate::ovrstk::reveal(s)),
            Fmt::Kern(on) => format!("[Kern:{}]", if *on { "On" } else { "Off" }),
            Fmt::NumForm { figures, width } => {
                let v: Vec<&str> = [["", "Lining", "Old Style"][(*figures).min(2) as usize], ["", "Proportional", "Tabular"][(*width).min(2) as usize]].into_iter().filter(|s| !s.is_empty()).collect();
                format!("[Num Form:{}]", if v.is_empty() { "Default".into() } else { v.join(",") })
            }
            Fmt::PtrCmnd(s) => format!("[Ptr Cmnd:{s}]"),
            Fmt::WrdLtr { word, letter } => format!("[Wrd/Ltr Spacing:{},{}]", word.shown(), letter.shown()),
            Fmt::Bline(on) => format!("[Bline:{}]", if *on { "On" } else { "Off" }),
            Fmt::LeadingAdj { primary, secondary } => format!("[Leading Adj:{},{}]", fmt_inches(*primary), fmt_inches(*secondary)),
            Fmt::Undrln { spaces, tabs } => {
                let p: Vec<&str> = [(*spaces, "Spaces"), (*tabs, "Tabs")].iter().filter(|x| x.0).map(|x| x.1).collect();
                format!("[Undrln:{}]", p.join(","))
            }
            Fmt::BrdrOpt(_) => "[Brdr Opt]".into(),
            Fmt::ParaBorder(b) => format!("[Para Border:{}]", b.map_or("Off".into(), |b| b.text())),
            Fmt::PageBorder(b) => format!("[Page Border:{}]", b.map_or("Off".into(), |b| b.text())),
            Fmt::ColBorder(b) => format!("[Col Border:{}]", b.map_or("Off".into(), |b| format!("{};{}", b.sides.name(), b.b.text()))),
            Fmt::HardTab(k) => match k {
                TabKind::Left => "[TAB]",
                TabKind::Center => "[CNTR TAB]",
                TabKind::Right => "[RGT TAB]",
                TabKind::Decimal => "[DEC TAB]",
            }
            .into(),
            Fmt::DecTab => "[Dec Tab]".into(),
            Fmt::ISRt => "[ISRt]".into(),
            Fmt::DropCap { lines, margin } => format!("[Drop Cap:{lines}{}]", if *margin { ",Margin" } else { "" }),
            Fmt::DropCapOpt(o) => format!("[Drop Cap Def:{}]", o.text()),
            Fmt::Subdivide(None) => "[Subdivide Page:Off]".into(),
            Fmt::Subdivide(Some((c, r))) => format!("[Subdivide Page:{c},{r}]"),
            Fmt::Delay(n, _) => format!("[Delay:{n}]"),
            Fmt::Duplex(k) => format!("[Dbl-Sided Print:{}]", crate::pagex::DUPLEX[(*k as usize).min(2)]),
            Fmt::Binding(w) => format!("[Binding Width:{}]", fmt_inches(*w)),
            Fmt::Color(r, g, b) => format!("[Color:{}]", crate::pcolor::name(*r, *g, *b)),
            Fmt::NoteNum { end, n } => format!("[New {} Num:{n}]", if *end { "End" } else { "Ftn" }),
            Fmt::NoteOpt(o) => if o.end { "[End Opt]" } else { "[Ftn Opt]" }.into(),
            Fmt::EndPlace => "[Endnote Placement]".into(),
            Fmt::ParaLeft(v) => format!("[Lft Mar Adj:{}]", fmt_inches(*v)),
            Fmt::ParaRight(v) => format!("[Rgt Mar Adj:{}]", fmt_inches(*v)),
            Fmt::FirstIndent(v) => format!("[First Ln Ind:{}]", fmt_inches(*v)),
            Fmt::ParaSpacing(s) => format!("[Para Spacing:{}]", hundredths(*s)),
            Fmt::EndCenter => "[End Cntr/Align]".into(),
            Fmt::DotLeader { ch, spaces } => format!("[Dot Lead Char:{ch},{spaces}]"),
            Fmt::PgNum { which, op } => {
                let w = NUM_CODE[(*which as usize).min(3)];
                match op {
                    NumOp::Set(n) => format!("[{w} Set:{n}]"),
                    NumOp::Method(m) => format!("[{w} Meth:{}]", m.code_name()),
                    NumOp::Inc => format!("[{w} Inc]"),
                    NumOp::Dec => format!("[{w} Dec]"),
                    NumOp::Disp => format!("[{w} Disp]"),
                }
            }
            Fmt::CenterPages(on) => format!("[Cntr Pgs:{}]", if *on { "On" } else { "Off" }),
            Fmt::HfSep { footer, dist } => format!("[{} Sep:{}]", if *footer { "Footer" } else { "Header" }, fmt_inches(*dist)),
            // (the digits as they are, as the real 6.2 shows the code)
            Fmt::BarCode(d) => format!("[Bar Code:{d}]"),
            Fmt::Counter { name, level, op } => crate::counters::reveal(name, *level, *op),
            Fmt::FileName { path } => if *path { "[Filename;Path]" } else { "[Filename]" }.into(),
            Fmt::Nop => String::new(),
        }
    }

    // ------------------------------------------------------------ stream

    /// Lossless one-line encoding (used after `F|` in the stream).
    pub fn to_stream(&self) -> String {
        let b = |x: bool| if x { "1" } else { "0" };
        match self {
            Fmt::HZone { left, right } => format!("HZ;{left};{right}"),
            Fmt::CancelHyph => "CH".into(),
            Fmt::LnHeight(h) => format!("LH;{}", h.map(|v| v.to_string()).unwrap_or_default()),
            Fmt::LnNum(None) => "LN".into(),
            Fmt::LnNum(Some(n)) => format!("LN;{};{};{};{};{}", b(n.count_blank), n.every, n.pos, n.start, b(n.restart)),
            Fmt::JustLim { compress, expand } => format!("JL;{compress};{expand}"),
            Fmt::Force { odd } => format!("FO;{}", b(*odd)),
            Fmt::PgNumRoman(n) => format!("PR;{n}"),
            Fmt::PgNumStyle(s) => format!("PS;{}", esc(s)),
            Fmt::InsertPgNum(s) => format!("IP;{}", esc(s)),
            Fmt::Paper(p) => {
                let mut s = format!("PA;{};{};{}", p.w, p.h, esc(&p.ty));
                if let Some(l) = &p.labels {
                    s.push_str(&format!(
                        ";{};{};{};{};{};{};{};{};{};{};{};{}",
                        l.w, l.h, l.cols, l.rows, l.top, l.left, l.gap_col, l.gap_row, l.ml, l.mr, l.mt, l.mb
                    ));
                }
                s
            }
            Fmt::BlockPro(on) => format!("BP;{}", b(*on)),
            Fmt::CndlEop(n) => format!("CE;{n}"),
            Fmt::Adv(a, v) => format!("AD;{};{v}", a.name()),
            Fmt::DecAlign { dec, thou } => format!("DA;{};{}", esc(&dec.to_string()), esc(&thou.to_string())),
            Fmt::Lang(l) => format!("LG;{}", esc(l)),
            Fmt::Ovrstk(s) => format!("OS;{}", esc(s)),
            Fmt::Kern(on) => format!("KE;{}", b(*on)),
            Fmt::NumForm { figures, width } => format!("NF;{figures};{width}"),
            Fmt::PtrCmnd(s) => format!("PC;{}", esc(s)),
            Fmt::WrdLtr { word, letter } => format!("WL;{};{}", word.name(), letter.name()),
            Fmt::Bline(on) => format!("BL;{}", b(*on)),
            Fmt::LeadingAdj { primary, secondary } => format!("LA;{primary};{secondary}"),
            Fmt::Undrln { spaces, tabs } => format!("UL;{};{}", b(*spaces), b(*tabs)),
            Fmt::BrdrOpt(v) => format!("BO;{}", v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")),
            Fmt::ParaBorder(b) => format!("PB{}", Border::to_stream(b)),
            Fmt::PageBorder(b) => format!("GB{}", Border::to_stream(b)),
            Fmt::ColBorder(b) => b.map_or("CB".into(), |b| format!("CB;{};{};{}{}", b.b.line as usize, b.b.fill, b.sides as usize, b.b.deco.map(|d| format!(";{}", crate::linefill::deco_to_str(d))).unwrap_or_default())),
            Fmt::HardTab(k) => format!(
                "HT;{}",
                match k {
                    TabKind::Left => "L",
                    TabKind::Center => "C",
                    TabKind::Right => "R",
                    TabKind::Decimal => "D",
                }
            ),
            Fmt::DecTab => "DT".into(),
            Fmt::ISRt => "IS".into(),
            Fmt::DropCap { lines, margin } => format!("DC;{lines};{}", b(*margin)),
            // (the shift only when there is one: files of earlier versions stay as they were)
            Fmt::DropCapOpt(o) if o.shift != 0 => format!("DO;{};{};{};{};{};{}", o.chars, esc(&o.font), o.attrs.0, o.pct, b(o.wrap), o.shift),
            Fmt::DropCapOpt(o) => format!("DO;{};{};{};{};{}", o.chars, esc(&o.font), o.attrs.0, o.pct, b(o.wrap)),
            Fmt::Subdivide(None) => "SD".into(),
            Fmt::Subdivide(Some((c, r))) => format!("SD;{c};{r}"),
            Fmt::Delay(n, els) => format!("DY;{n};{}", esc(&crate::stream::els_to_string(els))),
            Fmt::Duplex(k) => format!("DU;{k}"),
            Fmt::Binding(w) => format!("BW;{w}"),
            Fmt::Color(r, g, bl) => format!("CO;{r};{g};{bl}"),
            Fmt::NoteNum { end, n } => format!("NN;{};{n}", b(*end)),
            Fmt::NoteOpt(o) => format!(
                "NO;{};{};{};{};{};{};{};{};{};{};{};{}",
                b(o.end),
                o.within,
                o.between,
                o.keep,
                esc(&o.text_style),
                esc(&o.note_style),
                o.method,
                esc(&o.chars),
                b(o.per_page),
                o.line,
                b(o.continued),
                b(o.bottom)
            ),
            Fmt::EndPlace => "EP".into(),
            Fmt::ParaLeft(v) => format!("ML;{v}"),
            Fmt::ParaRight(v) => format!("MR;{v}"),
            Fmt::FirstIndent(v) => format!("FI;{v}"),
            Fmt::ParaSpacing(v) => format!("SP;{v}"),
            Fmt::EndCenter => "EC".into(),
            Fmt::DotLeader { ch, spaces } => format!("DL;{};{spaces}", esc(&ch.to_string())),
            Fmt::PgNum { which, op } => match op {
                NumOp::Set(n) => format!("PN;{which};S;{n}"),
                NumOp::Method(m) => format!("PN;{which};M;{}", *m as u8),
                NumOp::Inc => format!("PN;{which};I"),
                NumOp::Dec => format!("PN;{which};D"),
                NumOp::Disp => format!("PN;{which};P"),
            },
            Fmt::CenterPages(on) => format!("CG;{}", *on as u8),
            Fmt::HfSep { footer, dist } => format!("HS;{};{dist}", *footer as u8),
            Fmt::BarCode(d) => format!("BR;{}", esc(d)),
            Fmt::Counter { name, level, op } => format!("CT;{};{level};{}", esc(name), crate::counters::op_to_stream(*op)),
            Fmt::FileName { path } => format!("FN;{}", *path as u8),
            Fmt::Nop => "NP".into(),
        }
    }

    pub fn from_stream(s: &str) -> Option<Fmt> {
        let p: Vec<String> = split(s);
        let g = |i: usize| p.get(i).map(|x| x.as_str()).unwrap_or("");
        let n = |i: usize| g(i).parse::<i32>().unwrap_or(0);
        let u = |i: usize| g(i).parse::<u32>().unwrap_or(0);
        let b = |i: usize| g(i) == "1";
        let ch = |i: usize, d: char| g(i).chars().next().unwrap_or(d);
        Some(match g(0) {
            "HZ" => Fmt::HZone { left: u(1) as u8, right: u(2) as u8 },
            "CH" => Fmt::CancelHyph,
            "LH" => Fmt::LnHeight(g(1).parse().ok()),
            "LN" if p.len() < 3 => Fmt::LnNum(None),
            "LN" => Fmt::LnNum(Some(LineNum { count_blank: b(1), every: u(2).max(1), pos: n(3), start: u(4), restart: b(5) })),
            "JL" => Fmt::JustLim { compress: u(1) as u16, expand: u(2) as u16 },
            "FO" => Fmt::Force { odd: b(1) },
            "PR" => Fmt::PgNumRoman(u(1)),
            "PS" => Fmt::PgNumStyle(g(1).into()),
            "IP" => Fmt::InsertPgNum(g(1).into()),
            "PA" => Fmt::Paper(Paper {
                w: n(1),
                h: n(2),
                ty: g(3).into(),
                labels: (p.len() >= 16).then(|| Labels {
                    w: n(4),
                    h: n(5),
                    cols: u(6).max(1),
                    rows: u(7).max(1),
                    top: n(8),
                    left: n(9),
                    gap_col: n(10),
                    gap_row: n(11),
                    ml: n(12),
                    mr: n(13),
                    mt: n(14),
                    mb: n(15),
                }),
            }),
            "BP" => Fmt::BlockPro(b(1)),
            "CE" => Fmt::CndlEop(u(1)),
            "AD" => Fmt::Adv(*Adv::ALL.iter().find(|a| a.name() == g(1))?, n(2)),
            "DA" => Fmt::DecAlign { dec: ch(1, '.'), thou: ch(2, ',') },
            "LG" => Fmt::Lang(g(1).into()),
            "OS" => Fmt::Ovrstk(g(1).into()),
            "KE" => Fmt::Kern(b(1)),
            "NF" => Fmt::NumForm { figures: u(1).min(2) as u8, width: u(2).min(2) as u8 },
            "PC" => Fmt::PtrCmnd(g(1).into()),
            "WL" => Fmt::WrdLtr { word: Spacing::parse(g(1)), letter: Spacing::parse(g(2)) },
            "BL" => Fmt::Bline(b(1)),
            "LA" => Fmt::LeadingAdj { primary: n(1), secondary: n(2) },
            "UL" => Fmt::Undrln { spaces: b(1), tabs: b(2) },
            "BO" => Fmt::BrdrOpt(g(1).split(',').filter_map(|x| x.parse().ok()).collect()),
            "PB" => Fmt::ParaBorder(Border::from_stream(g(1), g(2), g(3))),
            "GB" => Fmt::PageBorder(Border::from_stream(g(1), g(2), g(3))),
            "CB" => Fmt::ColBorder(Border::from_stream(g(1), g(2), g(4)).map(|b| ColBorder { b, sides: ColSides::ALL[(n(3).max(0) as usize).min(2)] })),
            "HT" => Fmt::HardTab(match g(1) {
                "C" => TabKind::Center,
                "R" => TabKind::Right,
                "D" => TabKind::Decimal,
                _ => TabKind::Left,
            }),
            "DT" => Fmt::DecTab,
            "IS" => Fmt::ISRt,
            "DC" => Fmt::DropCap { lines: (u(1) as u8).clamp(2, 9), margin: b(2) },
            "DO" => Fmt::DropCapOpt(Box::new(DropOpt { chars: u(1).min(DropOpt::MAX_CHARS as u32) as u8, font: g(2).into(), attrs: AttrSet(u(3)), pct: u(4).min(100) as u8, wrap: b(5), shift: n(6).clamp(-DropOpt::MAX_SHIFT, DropOpt::MAX_SHIFT) })),
            "SD" if p.len() < 3 => Fmt::Subdivide(None),
            "SD" => Fmt::Subdivide(Some((u(1).clamp(1, 32), u(2).clamp(1, 32)))),
            "DY" => Fmt::Delay(u(1), crate::stream::string_to_els(g(2))),
            "DU" => Fmt::Duplex((u(1) as u8).min(2)),
            "BW" => Fmt::Binding(n(1)),
            "CO" => Fmt::Color(u(1).min(100) as u8, u(2).min(100) as u8, u(3).min(100) as u8),
            "NN" => Fmt::NoteNum { end: b(1), n: u(2).max(1) },
            "NO" => Fmt::NoteOpt(Box::new(crate::notes::NoteOpts {
                end: b(1),
                within: u(2).max(1),
                between: n(3).max(0),
                keep: n(4).max(0),
                text_style: g(5).into(),
                note_style: g(6).into(),
                method: (u(7) as u8).min(2),
                chars: g(8).into(),
                per_page: b(9),
                line: (u(10) as u8).min(2),
                continued: b(11),
                bottom: b(12),
            })),
            "EP" => Fmt::EndPlace,
            "ML" => Fmt::ParaLeft(n(1)),
            "MR" => Fmt::ParaRight(n(1)),
            "FI" => Fmt::FirstIndent(n(1)),
            "SP" => Fmt::ParaSpacing(u(1).clamp(1, 2000)),
            "EC" => Fmt::EndCenter,
            "DL" => Fmt::DotLeader { ch: ch(1, '.'), spaces: u(2).min(20) as u8 },
            "PN" => Fmt::PgNum {
                which: u(1).min(3) as u8,
                op: match g(2) {
                    "S" => NumOp::Set(u(3)),
                    "M" => NumOp::Method(NumMethod::from_index(u(3) as usize)),
                    "I" => NumOp::Inc,
                    "D" => NumOp::Dec,
                    _ => NumOp::Disp,
                },
            },
            "CG" => Fmt::CenterPages(g(1) == "1"),
            "HS" => Fmt::HfSep { footer: g(1) == "1", dist: n(2).clamp(0, 12000) },
            "BR" => Fmt::BarCode(g(1).into()),
            "CT" => Fmt::Counter { name: g(1).into(), level: (u(2) as u8).clamp(1, crate::counters::MAX_LEVELS as u8), op: crate::counters::op_from_stream(g(3), u(4))? },
            "FN" => Fmt::FileName { path: g(1) == "1" },
            "NP" => Fmt::Nop,
            _ => return None,
        })
    }
}

fn esc(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            ';' => o.push_str("\\s"),
            '|' => o.push_str("\\p"),
            c => o.push(c),
        }
    }
    o
}

fn split(s: &str) -> Vec<String> {
    let mut v = vec![String::new()];
    let mut it = s.chars();
    while let Some(c) = it.next() {
        match c {
            '\\' => match it.next() {
                Some('n') => v.last_mut().unwrap().push('\n'),
                Some('s') => v.last_mut().unwrap().push(';'),
                Some('p') => v.last_mut().unwrap().push('|'),
                Some(x) => v.last_mut().unwrap().push(x),
                None => {}
            },
            ';' => v.push(String::new()),
            c => v.last_mut().unwrap().push(c),
        }
    }
    v
}

/// `150` → `1.5`, `100` → `1.0`: a number of lines kept in hundredths.
pub fn hundredths(v: u32) -> String {
    let s = format!("{}.{:02}", v / 100, v % 100);
    s.strip_suffix('0').unwrap_or(&s).to_string()
}

/// `^B` as WP shows it (the style text keeps a real Ctrl-B); the other
/// numbers of 6.x by their names: `[chpt #]` …
pub fn caret_text(s: &str) -> String {
    let mut s = s.replace('\u{2}', "^B");
    for k in 1..4 {
        s = s.replace(NUM_CHAR[k], NUM_FIELD[k]);
    }
    s
}

/// A Page Number Format as 6.x shows it: `Chapter [chpt #], page [page #]`.
pub fn format_text(s: &str) -> String {
    caret_text(s).replace("^B", NUM_FIELD[0])
}

/// A Page Number Format (or Style) as typed: `^B` and the names in
/// brackets become the characters that stand for the numbers.
pub fn parse_format(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    'next: while !rest.is_empty() {
        let low = rest.to_ascii_lowercase();
        for (k, name) in NUM_FIELD.iter().enumerate() {
            if low.starts_with(name) {
                out.push(NUM_CHAR[k]);
                rest = &rest[name.len()..];
                continue 'next;
            }
        }
        if low.starts_with("^b") {
            out.push(NUM_CHAR[0]);
            rest = &rest[2..];
            continue;
        }
        let c = rest.chars().next().unwrap();
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    out
}

pub fn roman(mut n: u32) -> String {
    let mut s = String::new();
    for (v, r) in [(1000, "m"), (900, "cm"), (500, "d"), (400, "cd"), (100, "c"), (90, "xc"), (50, "l"), (40, "xl"), (10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i")] {
        while n >= v {
            s.push_str(r);
            n -= v;
        }
    }
    s
}

pub fn parse_roman(s: &str) -> Option<u32> {
    let s = s.trim().to_ascii_lowercase();
    if s.is_empty() || !s.chars().all(|c| "ivxlcdm".contains(c)) {
        return None;
    }
    let val = |c: char| match c {
        'i' => 1,
        'v' => 5,
        'x' => 10,
        'l' => 50,
        'c' => 100,
        'd' => 500,
        _ => 1000,
    };
    let cs: Vec<u32> = s.chars().map(val).collect();
    let mut t = 0i64;
    for (k, &v) in cs.iter().enumerate() {
        if cs.get(k + 1).is_some_and(|&n| n > v) {
            t -= v as i64;
        } else {
            t += v as i64;
        }
    }
    (t > 0).then_some(t as u32)
}

// ============================================================ doc options

/// Document-level settings of Format: Document (kept in the stream header).
#[derive(Clone, Debug, PartialEq)]
pub struct DocOpts {
    /// Redline method: 0 printer dependent, 1 left margin, 2 alternating
    /// (left on even pages, right on odd), 3 right margin (6.x).
    pub redline: u8,
    /// The character printed in the margin beside redlined lines.
    pub redline_char: char,
    pub pitch_auto: bool,
    pub pitch: i32,
    /// Hidden text (the `[HIDDEN]` attribute) is not shown and not printed.
    pub hide_hidden: bool,
    /// What the document is for a merge (6.x): 0 not said, 1 form file,
    /// 2 data file (text), 3 data file (table).
    pub merge_kind: u8,
    /// The document's counters (6.x Format, Character, Counters).
    pub counters: Vec<crate::counters::CounterDef>,
}

impl Default for DocOpts {
    fn default() -> Self {
        DocOpts { redline: 0, pitch_auto: true, pitch: 120, hide_hidden: false, merge_kind: 0, counters: vec![], redline_char: '|' }
    }
}

impl DocOpts {
    pub fn is_default(&self) -> bool {
        *self == DocOpts::default()
    }
    pub fn to_line(&self) -> String {
        // the redline character as its number ('|' is the separator)
        format!("#opts|{}|{}|{}|{}|{}|{}|{}", self.redline, self.pitch_auto as u8, self.pitch, self.hide_hidden as u8, self.merge_kind, crate::counters::defs_to_field(&self.counters), self.redline_char as u32)
    }
    pub fn from_line(rest: &str) -> DocOpts {
        let p: Vec<&str> = rest.split('|').collect();
        DocOpts {
            redline: p.first().and_then(|x| x.parse().ok()).filter(|k| *k <= 3).unwrap_or(0),
            pitch_auto: p.get(1) != Some(&"0"),
            pitch: p.get(2).and_then(|x| x.parse().ok()).unwrap_or(120),
            hide_hidden: p.get(3) == Some(&"1"),
            merge_kind: p.get(4).and_then(|x| x.parse().ok()).filter(|k| *k <= 3).unwrap_or(0),
            counters: p.get(5).map(|x| crate::counters::defs_from_field(x)).unwrap_or_default(),
            redline_char: p.get(6).and_then(|x| x.parse().ok()).and_then(char::from_u32).filter(|c| !c.is_control()).unwrap_or('|'),
        }
    }
    pub fn redline_name(&self) -> &'static str {
        ["Printer Dependent", "Left", "Alternating", "Right"][self.redline.min(3) as usize]
    }
}

// ============================================================ format state

/// Settings of this module in effect at a position.
#[derive(Clone, Debug)]
pub struct FmtState {
    pub hzone: (u8, u8),
    pub ln_height: Option<i32>,
    pub ln_num: Option<LineNum>,
    pub just_lim: (u16, u16),
    pub dec: char,
    pub thou: char,
    pub lang: String,
    pub kern: bool,
    /// `[Num Form]`: its figures and width.
    pub num_form: (u8, u8),
    pub wrd_ltr: (Spacing, Spacing),
    pub bline: bool,
    pub leading: (i32, i32),
    pub undrln: (bool, bool),
    pub paper: Option<Paper>,
    pub pgnum_style: String,
    pub brdr: Vec<i32>,
    pub para_border: Option<Border>,
    pub page_border: Option<Border>,
    /// `[Subdivide Page]`: columns × rows, and the sheet it divides.
    pub subdiv: Option<(u32, u32)>,
    pub sheet: Option<(i32, i32)>,
    pub duplex: u8,
    pub binding: i32,
    /// Print colour `0xRRGGBB` (0 = black).
    pub color: u32,
    /// Paragraph margins: `[Lft Mar Adj]`, `[Rgt Mar Adj]`, `[First Ln Ind]`.
    pub par_left: i32,
    pub par_right: i32,
    pub first_indent: i32,
    /// `[Para Spacing]` in hundredths of a line.
    pub par_spacing: u32,
    /// `[Dot Lead Char]`: the character and the spaces between two of
    /// them (None: dots set close, as without the code).
    pub dot_leader: Option<(char, u8)>,
    /// `[Cntr Pgs]`: every page is centred top to bottom.
    pub center_pages: bool,
    /// `[Header Sep]`, `[Footer Sep]`.
    pub hf_sep: [i32; 2],
    /// `[Drop Cap Def]`: how the drop caps from here on are made.
    pub drop_opt: Option<std::rc::Rc<DropOpt>>,
}

impl Default for FmtState {
    fn default() -> Self {
        FmtState {
            hzone: (10, 4),
            ln_height: None,
            ln_num: None,
            just_lim: (60, 400),
            dec: '.',
            thou: ',',
            lang: crate::spell::base_lang(),
            kern: false,
            num_form: (0, 0),
            wrd_ltr: (Spacing::Optimal, Spacing::Optimal),
            bline: false,
            leading: (0, 0),
            undrln: (true, false),
            paper: None,
            pgnum_style: "\u{2}".into(),
            brdr: default_borders(),
            para_border: None,
            page_border: None,
            subdiv: None,
            sheet: None,
            duplex: 0,
            binding: 0,
            color: 0,
            par_left: 0,
            par_right: 0,
            first_indent: 0,
            par_spacing: 100,
            dot_leader: None,
            center_pages: false,
            hf_sep: [crate::layout::HF_GAP; 2],
            drop_opt: None,
        }
    }
}

impl FmtState {
    pub fn apply(&mut self, f: &Fmt) {
        match f {
            Fmt::HZone { left, right } => self.hzone = (*left, *right),
            Fmt::LnHeight(h) => self.ln_height = *h,
            Fmt::LnNum(n) => self.ln_num = n.clone(),
            Fmt::JustLim { compress, expand } => self.just_lim = (*compress, *expand),
            Fmt::DecAlign { dec, thou } => {
                self.dec = *dec;
                self.thou = *thou
            }
            Fmt::Lang(l) => self.lang = l.clone(),
            Fmt::Kern(k) => self.kern = *k,
            Fmt::NumForm { figures, width } => self.num_form = (*figures, *width),
            Fmt::WrdLtr { word, letter } => self.wrd_ltr = (*word, *letter),
            Fmt::Bline(b) => self.bline = *b,
            Fmt::LeadingAdj { primary, secondary } => self.leading = (*primary, *secondary),
            Fmt::Undrln { spaces, tabs } => self.undrln = (*spaces, *tabs),
            Fmt::Paper(p) => self.paper = Some(p.clone()),
            Fmt::PgNumStyle(s) => self.pgnum_style = s.clone(),
            Fmt::BrdrOpt(v) => self.brdr = v.clone(),
            Fmt::ParaBorder(b) => self.para_border = *b,
            Fmt::PageBorder(b) => self.page_border = *b,
            Fmt::Subdivide(s) => self.subdiv = *s,
            Fmt::Duplex(k) => self.duplex = *k,
            Fmt::Binding(w) => self.binding = *w,
            Fmt::Color(r, g, b) => self.color = crate::pcolor::rgb(*r, *g, *b),
            Fmt::ParaLeft(v) => self.par_left = *v,
            Fmt::ParaRight(v) => self.par_right = *v,
            Fmt::FirstIndent(v) => self.first_indent = *v,
            Fmt::ParaSpacing(v) => self.par_spacing = (*v).max(1),
            Fmt::DotLeader { ch, spaces } => self.dot_leader = Some((*ch, *spaces)),
            Fmt::CenterPages(on) => self.center_pages = *on,
            Fmt::HfSep { footer, dist } => self.hf_sep[*footer as usize] = *dist,
            Fmt::DropCapOpt(o) => self.drop_opt = (**o != DropOpt::default()).then(|| std::rc::Rc::new((**o).clone())),
            _ => {}
        }
    }
}

/// The bits of an `AttrSet` for the choices of a `[Num Form]`.
pub fn num_forms(figures: u8, width: u8) -> u32 {
    [0, AttrSet::LINING, AttrSet::OLD_STYLE][figures.min(2) as usize] | [0, AttrSet::PROPORTIONAL, AttrSet::TABULAR][width.min(2) as usize]
}

pub fn state_at(doc: &Document, idx: usize) -> FmtState {
    let mut s = FmtState::default();
    for e in doc.initial_codes.iter().chain(doc.els[..idx.min(doc.els.len())].iter()) {
        if let El::Code(Code::Fmt(f)) = e {
            s.apply(f);
        }
    }
    s
}

/// WP's default border options: width, shading per style (+ extras).
pub fn default_borders() -> Vec<i32> {
    // single w,shade; double w,shade,spacing; dashed w,shade,space,len;
    // dotted w,shade,space; thick w,shade; extra thick w,shade
    vec![12, 100, 12, 100, 36, 12, 100, 36, 72, 12, 100, 36, 60, 100, 120, 100]
}

// ============================================================ page numbers

/// What printing needs to know per physical page: number text, and
/// suppression bits (`Code::Suppress`).
#[derive(Clone, Debug, Default)]
pub struct PageInfo {
    pub num: u32,
    pub style: String,
    pub suppress: u8,
    pub center: bool,
    /// The four numbers of 6.x page numbering (page, secondary page,
    /// chapter, volume) and how each is written.
    pub nums: [u32; 4],
    pub meth: [NumMethod; 4],
}

impl PageInfo {
    pub fn num_text(&self) -> String {
        self.meth[0].text(self.num)
    }
    /// One of the four numbers as it prints.
    pub fn text(&self, which: u8) -> String {
        let w = (which as usize).min(3);
        self.meth[w].text(self.nums[w])
    }
    /// A Page Number Format with this page's numbers filled in.
    pub fn fill(&self, style: &str) -> String {
        let mut s = style.replace("^B", "\u{2}");
        for k in 0..4 {
            if s.contains(NUM_CHAR[k]) {
                s = s.replace(NUM_CHAR[k], &self.text(k as u8));
            }
        }
        s
    }
    /// Page number as printed by `[Pg Numbering]` (with the style).
    pub fn styled(&self) -> String {
        self.fill(&self.style)
    }
}

/// The four numbers of page numbering while walking a document: the page
/// number and the secondary page number go up with every page, chapter
/// and volume only where a code says so.
#[derive(Clone, Debug)]
pub struct NumState {
    /// Page and secondary page: what to add to the physical page number;
    /// chapter and volume: the number.
    val: [i64; 4],
    pub meth: [NumMethod; 4],
    pub style: String,
}

impl Default for NumState {
    fn default() -> Self {
        NumState { val: [0, 0, 1, 1], meth: [NumMethod::Numbers; 4], style: "\u{2}".into() }
    }
}

impl NumState {
    /// The state behind the document's initial codes.
    pub fn start(doc: &Document) -> NumState {
        let mut s = NumState::default();
        for e in &doc.initial_codes {
            if let El::Code(c) = e {
                s.apply(c, 1);
            }
        }
        s
    }
    /// The state at an element of the text that lies on `page`: codes on
    /// earlier pages counted where they stand (`page_of`: the physical
    /// page of an element).
    pub fn at(doc: &Document, idx: usize, page_of: impl Fn(usize) -> u32) -> NumState {
        let mut s = NumState::start(doc);
        for (k, e) in doc.els.iter().enumerate().take(idx) {
            if let El::Code(c) = e {
                if NumState::cares(c) {
                    s.apply(c, page_of(k));
                }
            }
        }
        s
    }
    /// Does this code change one of the numbers?
    pub fn cares(c: &Code) -> bool {
        matches!(c, Code::PageNumber(_) | Code::Fmt(Fmt::PgNumRoman(_) | Fmt::PgNum { .. } | Fmt::Force { .. } | Fmt::PgNumStyle(_)))
    }
    pub fn num(&self, which: u8, page: u32) -> u32 {
        let w = (which as usize).min(3);
        (if w < 2 { self.val[w] + page as i64 } else { self.val[w] }).clamp(0, u32::MAX as i64) as u32
    }
    fn set(&mut self, w: usize, n: i64, page: u32) {
        self.val[w] = if w < 2 { n - page as i64 } else { n };
    }
    /// A code met on physical page `page`.
    pub fn apply(&mut self, c: &Code, page: u32) {
        match c {
            Code::PageNumber(n) => {
                self.set(0, *n as i64, page);
                self.meth[0] = NumMethod::Numbers;
            }
            Code::Fmt(Fmt::PgNumRoman(n)) => {
                self.set(0, *n as i64, page);
                self.meth[0] = NumMethod::LowerRoman;
            }
            Code::Fmt(Fmt::Force { odd }) => {
                if (self.num(0, page) % 2 == 1) != *odd {
                    self.val[0] += 1;
                }
            }
            Code::Fmt(Fmt::PgNumStyle(s)) => self.style = s.clone(),
            Code::Fmt(Fmt::PgNum { which, op }) => {
                let w = (*which as usize).min(3);
                match op {
                    NumOp::Set(n) => self.set(w, *n as i64, page),
                    NumOp::Method(m) => self.meth[w] = *m,
                    NumOp::Inc => self.val[w] += 1,
                    NumOp::Dec => {
                        if self.num(*which, page) > 0 {
                            self.val[w] -= 1
                        }
                    }
                    NumOp::Disp => {}
                }
            }
            _ => {}
        }
    }
    pub fn text(&self, which: u8, page: u32) -> String {
        self.meth[(which as usize).min(3)].text(self.num(which, page))
    }
    /// A Page Number Format with the numbers of `page` filled in.
    pub fn fill(&self, style: &str, page: u32) -> String {
        self.info(page).fill(style)
    }
    fn info(&self, page: u32) -> PageInfo {
        let nums = [self.num(0, page), self.num(1, page), self.num(2, page), self.num(3, page)];
        PageInfo { num: nums[0], style: self.style.clone(), suppress: 0, center: false, nums, meth: self.meth }
    }
}

/// The page number the status line shows at element `idx` (as 5.1 and
/// 6.2): the number of the physical page as the codes before `idx` leave
/// it (a New Page Number code counts from where it stands; the number is
/// always written in digits there).
pub fn page_num_at(doc: &Document, layout: &crate::layout::Layout, idx: usize) -> u32 {
    let page_of = |k: usize| layout.lines.get(layout.line_of(k)).map_or(1, |l| l.page.max(1));
    let page = page_of(idx);
    let cares = |e: &El| matches!(e, El::Code(c) if NumState::cares(c));
    // (the status line is drawn on every key: the codes are looked for
    // once a layout, not in the whole text each time)
    // (a long text: from the codes the layout lists, not from all its characters)
    let codes = layout.num_codes.get_or_init(|| match layout.codes.of_kind(&doc.els, crate::layout::K_NUM).filter(|_| layout.lines.last().is_some_and(|l| l.end == doc.els.len())) {
        Some(v) => v,
        None => doc.els.iter().enumerate().filter(|(_, e)| cares(e)).map(|(k, _)| k).collect(),
    });
    let before = &codes[..codes.partition_point(|&k| k < idx)];
    if before.is_empty() && !doc.initial_codes.iter().any(cares) {
        return page;
    }
    let mut s = NumState::start(doc);
    for &k in before {
        if let Some(El::Code(c)) = doc.els.get(k) {
            if NumState::cares(c) {
                s.apply(c, page_of(k));
            }
        }
    }
    s.num(0, page)
}

/// The number the status line shows at the very top of each physical
/// page, before the codes there: what Go To of 5.1 compares.
pub fn page_top_nums(doc: &Document, layout: &crate::layout::Layout) -> Vec<u32> {
    let pages = layout.pages.max(1) as usize;
    let mut st = NumState::start(doc);
    let mut out = Vec::with_capacity(pages);
    let mut k = 0;
    for l in &layout.lines {
        let p = (l.page.max(1) as usize).min(pages);
        while out.len() + 1 < p {
            out.push(st.num(0, out.len() as u32 + 1));
        }
        while k < l.end.min(doc.els.len()) {
            let e = &doc.els[k];
            if out.len() < p {
                out.push(st.num(0, p as u32));
            }
            if let El::Code(c) = e {
                if NumState::cares(c) {
                    st.apply(c, p as u32);
                }
            }
            k += 1;
        }
    }
    while out.len() < pages {
        out.push(st.num(0, out.len() as u32 + 1));
    }
    out
}

/// Suppress bits (WP 5.x): 1 page numbering, 2 page number at bottom
/// centre, 4 header A, 8 header B, 0x10 footer A, 0x20 footer B; from
/// 6.x: 0x40 watermark A, 0x80 watermark B.
pub const SUP_PGNUM: u8 = 1;
pub const SUP_PG_BC: u8 = 2;
pub const SUP_WM_A: u8 = 0x40;
pub const SUP_WM_B: u8 = 0x80;

pub fn suppress_text(bits: u8) -> String {
    let mut p = vec![];
    if bits & SUP_PGNUM != 0 {
        p.push("PgNum");
    }
    if bits & SUP_PG_BC != 0 {
        p.push("Pg BC");
    }
    for (b, n) in [(4, "HA"), (8, "HB"), (0x10, "FA"), (0x20, "FB"), (SUP_WM_A, "WA"), (SUP_WM_B, "WB")] {
        if bits & b != 0 {
            p.push(n);
        }
    }
    format!("[Suppress:{}]", p.join(","))
}

/// Number, style, suppression and centring of every page, from the codes
/// on each page (`[Pg Num]`, `[Force]`, `[Pg Num Style]`, `[Suppress]`,
/// `[Center Pg]`, `[Cntr Pgs]`, the numbers of 6.x).  Codes on a page take
/// effect on that page; a page shows the numbers as they are at its end.
pub fn page_infos(doc: &Document, layout: &crate::layout::Layout) -> Vec<PageInfo> {
    let pages = layout.pages.max(1) as usize;
    // codes per page
    let mut per_page: Vec<Vec<&Code>> = vec![vec![]; pages];
    for l in &layout.lines {
        let p = (l.page.max(1) as usize - 1).min(pages - 1);
        for k in l.start..l.end.min(doc.els.len()) {
            if let El::Code(c) = &doc.els[k] {
                per_page[p].push(c);
            }
        }
    }
    let mut out = Vec::with_capacity(pages);
    let mut st = NumState::start(doc);
    let mut center_all = doc.initial_codes.iter().any(|e| matches!(e, El::Code(Code::Fmt(Fmt::CenterPages(true)))));
    for (pi, codes) in per_page.iter().enumerate() {
        let page = pi as u32 + 1;
        let (mut suppress, mut center) = (0, false);
        for c in codes {
            match c {
                Code::Suppress(b) => suppress |= *b,
                Code::CenterPage => center = true,
                Code::Fmt(Fmt::CenterPages(on)) => center_all = *on,
                c => st.apply(c, page),
            }
        }
        let mut info = st.info(page);
        info.suppress = suppress;
        info.center = center || center_all;
        out.push(info);
    }
    out
}

// ============================================================ paper list

/// A paper definition of Format: Paper Size/Type.
#[derive(Clone, Debug, PartialEq)]
pub struct PaperDef {
    pub name: String,
    pub paper: Paper,
}

pub fn mm(v: f64) -> i32 {
    (v * 1200.0 / 25.4).round() as i32
}

pub fn default_papers() -> Vec<PaperDef> {
    let d = |name: &str, w: i32, h: i32, ty: &str| PaperDef { name: name.into(), paper: Paper { w, h, ty: ty.into(), labels: None } };
    let mut v = vec![
        d("Standard", 10200, 13200, "Standard"),
        d("Standard Landscape", 13200, 10200, "Standard"),
        d("A4", mm(210.0), mm(297.0), "Standard"),
        d("A4 Landscape", mm(297.0), mm(210.0), "Standard"),
        d("A5", mm(148.0), mm(210.0), "Standard"),
        d("Legal", 10200, 16800, "Standard"),
        d("Legal Landscape", 16800, 10200, "Standard"),
        d("Envelope", 11400, 4800, "Envelope"),
        d("Envelope DL", mm(220.0), mm(110.0), "Envelope"),
        d("Envelope C5", mm(229.0), mm(162.0), "Envelope"),
        d("Half Sheet", 6600, 10200, "Standard"),
        d("US Government", 9600, 13200, "Standard"),
        d("Letterhead", mm(210.0), mm(297.0), "Letterhead"),
        d("Bond", mm(210.0), mm(297.0), "Bond"),
        d("Transparency", mm(210.0), mm(297.0), "Transparency"),
        d("Cardstock", mm(210.0), mm(297.0), "Cardstock"),
    ];
    v.push(PaperDef {
        name: "Labels 3 x 10 (Letter)".into(),
        paper: Paper { w: 10200, h: 13200, ty: "Labels".into(), labels: Some(Labels::default()) },
    });
    v.push(PaperDef {
        name: "Labels 3 x 8 (A4, 70 x 36 mm)".into(),
        paper: Paper {
            w: mm(210.0),
            h: mm(297.0),
            ty: "Labels".into(),
            labels: Some(Labels { w: mm(70.0), h: mm(36.0), cols: 3, rows: 8, top: mm(4.5), left: 0, gap_col: 0, gap_row: 0, ml: 180, mr: 120, mt: 120, mb: 0 }),
        },
    });
    v.push(d("[ALL OTHERS]", 10200, 13200, "[ALL OTHERS]"));
    v
}

fn papers_file() -> std::path::PathBuf {
    crate::settings::config_dir().join("papers.txt")
}

/// The paper list (user's file, or the defaults).
pub fn load_papers() -> Vec<PaperDef> {
    let Ok(t) = std::fs::read_to_string(papers_file()) else { return default_papers() };
    let v: Vec<PaperDef> = t
        .lines()
        .filter_map(|l| {
            let (name, rest) = l.split_once('\t')?;
            match Fmt::from_stream(rest)? {
                Fmt::Paper(p) => Some(PaperDef { name: name.into(), paper: p }),
                _ => None,
            }
        })
        .collect();
    if v.is_empty() { default_papers() } else { v }
}

pub fn save_papers(v: &[PaperDef]) {
    let t: String = v.iter().map(|d| format!("{}\t{}\n", d.name.replace(['\t', '\n'], " "), Fmt::Paper(d.paper.clone()).to_stream())).collect();
    let _ = std::fs::create_dir_all(crate::settings::config_dir());
    let _ = std::fs::write(papers_file(), t);
}

// ============================================================ WP 5.x import

fn u16le(d: &[u8], k: usize) -> u16 {
    if k + 1 < d.len() { u16::from_le_bytes([d[k], d[k + 1]]) } else { 0 }
}

fn wpu_of(s: &str) -> i32 {
    let s = s.trim().trim_end_matches('"');
    s.parse::<f64>().map(|v| (v * 1200.0).round() as i32).unwrap_or(0)
}

/// Convert a code the WP 5.x reader named (and kept raw) into a real code.
/// `data` is the whole function group, so `data[k]` is offset `k` of the
/// format description.
pub fn from_wp5(name: &str, data: &[u8]) -> Option<Code> {
    let (head, arg) = name.split_once(':').unwrap_or((name, ""));
    let f = match head {
        "ISRt" => Fmt::ISRt,
        "/" => Fmt::CancelHyph,
        "Block Pro" => Fmt::BlockPro(arg == "On"),
        "Ln Height" => Fmt::LnHeight(if arg == "Auto" { None } else { Some(wpu_of(arg)) }),
        "HZone" => {
            let (l, r) = arg.split_once(',')?;
            Fmt::HZone { left: l.trim_end_matches('%').parse().ok()?, right: r.trim_end_matches('%').parse().ok()? }
        }
        "Paper Sz/Typ" => {
            let (size, ty) = arg.split_once(',').unwrap_or((arg, "Standard"));
            let (w, h) = size.split_once(" x ")?;
            let mut p = Paper { w: wpu_of(w), h: wpu_of(h), ty: ty.trim().to_string(), labels: None };
            // 5.1 labels (+197…): flags at +222, then rows/cols, sizes
            if data.len() > 245 && data[222] & 1 != 0 {
                p.labels = Some(Labels {
                    ml: u16le(data, 197) as i32,
                    mr: u16le(data, 199) as i32,
                    mt: u16le(data, 201) as i32,
                    mb: u16le(data, 203) as i32,
                    cols: (data[223] as u32).max(1),
                    rows: (data[224] as u32).max(1),
                    top: u16le(data, 225) as i32,
                    left: u16le(data, 227) as i32,
                    w: u16le(data, 229) as i32,
                    h: u16le(data, 231) as i32,
                    gap_col: u16le(data, 233) as i32,
                    gap_row: u16le(data, 235) as i32,
                });
                p.ty = "Labels".into();
            }
            Fmt::Paper(p)
        }
        "Decml/Algn Char" => {
            let mut c = arg.chars();
            let dec = c.next().unwrap_or('.');
            let _ = c.next();
            Fmt::DecAlign { dec, thou: c.next().unwrap_or(',') }
        }
        "Undrln" => Fmt::Undrln { spaces: arg.contains("Spaces"), tabs: arg.contains("Tabs") },
        "Ln Num" => {
            if arg == "On" && data.len() > 13 {
                let fl = data[9];
                Fmt::LnNum(Some(LineNum {
                    // bit 6 is set when blank lines are NOT counted
                    count_blank: fl & 0x40 == 0,
                    every: ((fl & 0x1F) as u32).max(1),
                    restart: fl & 0x20 != 0,
                    pos: u16le(data, 10) as i32,
                    start: (u16le(data, 12) as u32).max(1),
                }))
            } else if arg == "On" {
                Fmt::LnNum(Some(LineNum::default()))
            } else {
                Fmt::LnNum(None)
            }
        }
        h if h.starts_with("Adv") => {
            let a = *Adv::ALL.iter().find(|a| a.name() == h)?;
            Fmt::Adv(a, wpu_of(arg))
        }
        "Force" => Fmt::Force { odd: arg == "Odd" },
        "Bline" => Fmt::Bline(arg == "On"),
        "Wrd/Ltr Spacing" => {
            let (w, l) = arg.split_once(',')?;
            // (a 5.1 file: 0 is Normal, 100 is Optimal, measured)
            let sp = |s: &str| match s.trim_end_matches('%').parse::<u16>() {
                Ok(0) => Spacing::Normal,
                Ok(100) | Err(_) => Spacing::Optimal,
                Ok(p) => Spacing::Percent(p),
            };
            Fmt::WrdLtr { word: sp(w), letter: sp(l) }
        }
        "Just Lim" => {
            let (a, b) = arg.split_once(',')?;
            Fmt::JustLim { compress: a.parse().ok()?, expand: if b == "Unl" { 0 } else { b.parse().ok()? } }
        }
        "Lang" if !arg.is_empty() => Fmt::Lang(arg.to_string()),
        "Pg Num Style" => Fmt::PgNumStyle(arg.to_string()),
        "Insert Pg Num" => Fmt::InsertPgNum(arg.to_string()),
        "Pg Num" => Fmt::PgNumRoman(parse_roman(arg)?),
        "Ptr Cmnd" => Fmt::PtrCmnd(arg.to_string()),
        "Cndl EOP" => Fmt::CndlEop(arg.parse().ok()?),
        "Kern" => Fmt::Kern(arg == "On"),
        "Leading Adj" => {
            let (a, b) = arg.split_once(',')?;
            Fmt::LeadingAdj { primary: wpu_of(a), secondary: wpu_of(b) }
        }
        "Border Opt" => Fmt::BrdrOpt(default_borders()),
        _ => return None,
    };
    Some(Code::Fmt(f))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stream_roundtrip_all() {
        let all = vec![
            Fmt::HZone { left: 10, right: 4 },
            Fmt::CancelHyph,
            Fmt::LnHeight(None),
            Fmt::LnHeight(Some(200)),
            Fmt::LnNum(None),
            Fmt::LnNum(Some(LineNum::default())),
            Fmt::JustLim { compress: 60, expand: 400 },
            Fmt::Force { odd: true },
            Fmt::PgNumRoman(4),
            Fmt::PgNumStyle("Seite \u{2}; a|b".into()),
            Fmt::InsertPgNum("\u{2}".into()),
            Fmt::Paper(Paper { w: 13200, h: 10200, ty: "Standard".into(), labels: None }),
            Fmt::Paper(Paper { w: 10200, h: 13200, ty: "Labels".into(), labels: Some(Labels::default()) }),
            Fmt::BlockPro(true),
            Fmt::CndlEop(3),
            Fmt::Adv(Adv::ToPos, 3600),
            Fmt::DecAlign { dec: ',', thou: '.' },
            Fmt::Lang("DE".into()),
            Fmt::Ovrstk("e\u{301}".into()),
            Fmt::Kern(true),
            Fmt::NumForm { figures: 2, width: 1 },
            Fmt::NumForm { figures: 0, width: 0 },
            Fmt::PtrCmnd("<27>E".into()),
            Fmt::WrdLtr { word: Spacing::Percent(120), letter: Spacing::Normal },
            Fmt::Bline(true),
            Fmt::LeadingAdj { primary: 24, secondary: -12 },
            Fmt::Undrln { spaces: true, tabs: true },
            Fmt::BrdrOpt(default_borders()),
            Fmt::ParaBorder(None),
            Fmt::ParaBorder(Some(Border { line: LineStyle::Double, fill: 10, deco: None })),
            Fmt::PageBorder(None),
            Fmt::PageBorder(Some(Border { line: LineStyle::None, fill: 20, deco: None })),
            Fmt::ColBorder(None),
            Fmt::ColBorder(Some(ColBorder { b: Border { line: LineStyle::Double, fill: 10, deco: None }, sides: ColSides::All })),
            Fmt::HardTab(TabKind::Center),
            Fmt::DecTab,
            Fmt::ISRt,
            Fmt::BarCode("123456789".into()),
            Fmt::Counter { name: "Figure Box".into(), level: 1, op: crate::counters::CountOp::Disp },
            Fmt::Counter { name: "Step".into(), level: 3, op: crate::counters::CountOp::Set(12) },
            Fmt::Counter { name: "Step".into(), level: 2, op: crate::counters::CountOp::Method(4) },
            Fmt::FileName { path: false },
            Fmt::FileName { path: true },
        ];
        for f in all {
            let s = f.to_stream();
            assert!(!s.contains('\n') && !s.contains('|'), "{s}");
            assert_eq!(Fmt::from_stream(&s), Some(f.clone()), "{s}");
            assert!(f.reveal().starts_with('['));
        }
    }

    #[test]
    fn reveal_names() {
        assert_eq!(Fmt::HZone { left: 10, right: 4 }.reveal(), "[HZone:10%,4%]");
        assert_eq!(Fmt::DecAlign { dec: ',', thou: '.' }.reveal(), "[Decml/Algn Char:,,.]");
        assert_eq!(Fmt::Paper(Paper { w: 10200, h: 13200, ty: "Standard".into(), labels: None }).reveal(), "[Paper Sz/Typ:8.5\" x 11\",Standard]");
        assert_eq!(Fmt::PgNumStyle("Page \u{2}".into()).reveal(), "[Pg Num Style:Page ^B]");
        assert_eq!(suppress_text(1 | 4 | 8 | 0x10 | 0x20), "[Suppress:PgNum,HA,HB,FA,FB]");
        assert_eq!(Fmt::HardTab(TabKind::Left).reveal(), "[TAB]");
        assert_eq!(Fmt::ParaBorder(Some(Border { line: LineStyle::Single, fill: 10, deco: None })).reveal(), "[Para Border:Single;Fill 10%]");
        assert_eq!(Fmt::ParaBorder(None).reveal(), "[Para Border:Off]");
        assert_eq!(Fmt::PageBorder(Some(Border { line: LineStyle::ExtraThick, fill: 0, deco: None })).reveal(), "[Page Border:Extra Thick]");
        assert_eq!(Fmt::Adv(Adv::Down, 120).reveal(), "[AdvDn:0.1\"]");
    }

    #[test]
    fn document_stream_roundtrip() {
        let mut d = Document::from_text("Hallo");
        d.opts.redline = 2;
        d.opts.pitch_auto = false;
        d.els.insert(0, El::Code(Code::Fmt(Fmt::Paper(Paper { w: 10200, h: 13200, ty: "Labels".into(), labels: Some(Labels::default()) }))));
        d.els.push(El::Code(Code::Fmt(Fmt::PgNumStyle("a|b;c\\d".into()))));
        d.els.push(El::Code(Code::Suppress(5)));
        d.initial_codes.push(El::Code(Code::Fmt(Fmt::Lang("FR".into()))));
        let s = crate::stream::write(&d);
        let r = crate::stream::read(&s).unwrap();
        assert_eq!(r.els, d.els);
        assert_eq!(r.initial_codes, d.initial_codes);
        assert_eq!(r.opts, d.opts);
    }

    #[test]
    fn romans() {
        assert_eq!(roman(14), "xiv");
        assert_eq!(parse_roman("xiv"), Some(14));
        assert_eq!(parse_roman("12"), None);
    }

    #[test]
    fn wp5_names() {
        assert_eq!(from_wp5("HZone:10%,4%", &[]), Some(Code::Fmt(Fmt::HZone { left: 10, right: 4 })));
        assert_eq!(from_wp5("Ln Height:Auto", &[]), Some(Code::Fmt(Fmt::LnHeight(None))));
        assert_eq!(from_wp5("AdvRgt:0.5\"", &[]), Some(Code::Fmt(Fmt::Adv(Adv::Right, 600))));
        assert_eq!(from_wp5("Lang:DE", &[]), Some(Code::Fmt(Fmt::Lang("DE".into()))));
        assert_eq!(from_wp5("Block Pro:Off", &[]), Some(Code::Fmt(Fmt::BlockPro(false))));
        assert!(from_wp5("Mrg:FIELD", &[]).is_none());
    }
}
