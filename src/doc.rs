//! Document model.
//!
//! A document is, exactly like in WordPerfect 5.1, a flat stream of
//! characters interleaved with codes.  What Reveal Codes shows *is* this
//! stream; soft returns / soft pages are not stored, they are produced by
//! layout and only displayed.
//!
//! Units: WPU = 1/1200 inch (the unit WordPerfect 5.x uses internally).

pub const WPU_PER_INCH: i32 = 1200;

/// Character attributes (Font → Size / Appearance in WP 5.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Attr {
    Bold,
    Underline,
    DblUnderline,
    Italic,
    Outline,
    Shadow,
    SmallCaps,
    Redline,
    Strikeout,
    Superscript,
    Subscript,
    Fine,
    Small,
    Large,
    VeryLarge,
    ExtraLarge,
    /// Hidden text: shown and printed only while the document's "show
    /// hidden text" switch is on (Word's w:vanish).
    Hidden,
}

impl Attr {
    pub const ALL: [Attr; 17] = [
        Attr::Bold,
        Attr::Underline,
        Attr::DblUnderline,
        Attr::Italic,
        Attr::Outline,
        Attr::Shadow,
        Attr::SmallCaps,
        Attr::Redline,
        Attr::Strikeout,
        Attr::Superscript,
        Attr::Subscript,
        Attr::Fine,
        Attr::Small,
        Attr::Large,
        Attr::VeryLarge,
        Attr::ExtraLarge,
        Attr::Hidden,
    ];

    pub fn bit(self) -> u32 {
        1 << (self as u32)
    }

    /// Reveal Codes mnemonic for the "on" code, e.g. `BOLD`.  The "off"
    /// code is the same text in lower case.
    pub fn mnemonic(self) -> &'static str {
        match self {
            Attr::Bold => "BOLD",
            Attr::Underline => "UND",
            Attr::DblUnderline => "DBL UND",
            Attr::Italic => "ITALC",
            Attr::Outline => "OUTLN",
            Attr::Shadow => "SHADW",
            Attr::SmallCaps => "SM CAP",
            Attr::Redline => "REDLN",
            Attr::Strikeout => "STKOUT",
            Attr::Superscript => "SUPRSCPT",
            Attr::Subscript => "SUBSCPT",
            Attr::Fine => "FINE",
            Attr::Small => "SMALL",
            Attr::Large => "LARGE",
            Attr::VeryLarge => "VRY LARGE",
            Attr::ExtraLarge => "EXT LARGE",
            Attr::Hidden => "HIDDEN",
        }
    }

    pub fn from_mnemonic(s: &str) -> Option<Attr> {
        Attr::ALL.into_iter().find(|a| a.mnemonic().eq_ignore_ascii_case(s))
    }
}

/// A set of attributes as a bitmask.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct AttrSet(pub u32);

/// The number forms in force (`[Num Form]`), kept in the high bits of an
/// `AttrSet` so that they go wherever the attributes of a character go;
/// they are no attributes: no `Attr` has these bits.
impl AttrSet {
    pub const LINING: u32 = 1 << 24;
    pub const OLD_STYLE: u32 = 1 << 25;
    pub const PROPORTIONAL: u32 = 1 << 26;
    pub const TABULAR: u32 = 1 << 27;
    pub const FORMS: u32 = 15 << 24;

    pub fn forms(self) -> u32 {
        self.0 & AttrSet::FORMS
    }
    /// What a `[Num Form]` changes (other codes: nothing).
    pub fn follow(&mut self, f: &crate::fmt::Fmt) {
        if let crate::fmt::Fmt::NumForm { figures, width } = f {
            self.0 = self.0 & !AttrSet::FORMS | crate::fmt::num_forms(*figures, *width);
        }
    }
    /// Can characters be drawn with other glyphs than their own (small
    /// capitals, number forms: smallcaps.rs)?
    pub fn shaped(self) -> bool {
        self.0 & (AttrSet::FORMS | 1 << Attr::SmallCaps as u32) != 0
    }
}

impl AttrSet {
    pub fn has(self, a: Attr) -> bool {
        self.0 & a.bit() != 0
    }
    pub fn set(&mut self, a: Attr, on: bool) {
        if on {
            self.0 |= a.bit()
        } else {
            self.0 &= !a.bit()
        }
    }
    pub fn is_empty(self) -> bool {
        self.0 & !AttrSet::FORMS == 0
    }
    pub fn iter(self) -> impl Iterator<Item = Attr> {
        Attr::ALL.into_iter().filter(move |a| self.has(*a))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteKind {
    Foot,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Occurrence {
    Discontinue,
    Every,
    Odd,
    Even,
}

impl Occurrence {
    pub fn name(self) -> &'static str {
        match self {
            Occurrence::Discontinue => "Discontinue",
            Occurrence::Every => "Every page",
            Occurrence::Odd => "Odd pages",
            Occurrence::Even => "Even pages",
        }
    }
    pub fn applies(self, page: u32) -> bool {
        match self {
            Occurrence::Discontinue => false,
            Occurrence::Every => true,
            Occurrence::Odd => page % 2 == 1,
            Occurrence::Even => page % 2 == 0,
        }
    }
}

/// The kinds of `Code::HeadFoot`: Header A/B, Footer A/B, Watermark A/B.
pub const HF_KINDS: usize = 6;
/// First watermark kind: `which >= HF_WATERMARK` is text behind the body.
pub const HF_WATERMARK: u8 = 4;

/// Name of a `Code::HeadFoot` kind, as Reveal Codes shows it.
pub fn hf_name(which: u8) -> &'static str {
    ["Header A", "Header B", "Footer A", "Footer B", "Watermark A", "Watermark B"][(which as usize).min(HF_KINDS - 1)]
}

/// Text column type (Alt-F7, 1 Columns, 3 Define, 1 Type).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColKind {
    /// Text snakes down one column and continues at the top of the next.
    Newspaper,
    /// Newspaper, and where the columns end (`[Col Off]`, the end of the
    /// text) they are made equally long (a 6.x type).
    Balanced,
    /// Side-by-side groups; Ctrl-Enter moves to the next column.
    Parallel,
    /// Parallel, and a group is never split by a page break.
    ParallelProtect,
}

impl ColKind {
    /// Newspaper or balanced newspaper: the text flows from column to column.
    pub fn newspaper(self) -> bool {
        matches!(self, ColKind::Newspaper | ColKind::Balanced)
    }
}

/// A table line (Table Edit, 3 Lines).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LineStyle {
    None,
    #[default]
    Single,
    Double,
    Dashed,
    Dotted,
    Thick,
    ExtraThick,
}

impl LineStyle {
    pub const ALL: [LineStyle; 7] = [LineStyle::None, LineStyle::Single, LineStyle::Double, LineStyle::Dashed, LineStyle::Dotted, LineStyle::Thick, LineStyle::ExtraThick];
    pub fn name(self) -> &'static str {
        ["None", "Single", "Double", "Dashed", "Dotted", "Thick", "Extra Thick"][self as usize]
    }
    pub fn from_index(n: usize) -> Option<LineStyle> {
        Self::ALL.get(n).copied()
    }
}

/// The lines and shading one table cell was given.  Sides: 0 left,
/// 1 right, 2 top, 3 bottom; `None` = not set (the table's default line:
/// double on the outside of the table, single inside).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct CellFmt {
    pub lines: [Option<LineStyle>; 4],
    pub shade: bool,
}

impl CellFmt {
    pub const SIDES: [&'static str; 4] = ["Left", "Right", "Top", "Bottom"];
    pub fn is_default(&self) -> bool {
        *self == CellFmt::default()
    }
}

/// Where a table stands between the margins (Table Options, 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TblPos {
    #[default]
    Left,
    Right,
    Center,
    /// Columns stretched (or shrunk) in proportion to fill the margins.
    Full,
    /// Left edge of the table, WPU from the left edge of the paper.
    Set(i32),
}

/// Table-wide settings (Table Edit: 4 Header, 6 Options).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TblOpt {
    /// The first rows are repeated at the top of every page the table
    /// continues on.
    pub header_rows: u16,
    /// Spacing between text and lines: left, right, top, bottom (WPU);
    /// 5.1's defaults 0.083", 0.083", 0.1", 0" (`PAD_51`).  The layout
    /// adds the width of the lines (`layout::line_w`), as 5.1 does.
    pub pad: [i32; 4],
    /// Negative results of table math in parentheses instead of with a
    /// minus sign.
    pub neg_paren: bool,
    pub pos: TblPos,
    /// Darkness of shaded cells, % of black.
    pub gray: u8,
    /// 6.2's Table Format, Auto Row Insert switched off: Tab in the last
    /// cell leaves the table instead of adding a row (6.2 interface).
    pub no_auto_row: bool,
}

impl Default for TblOpt {
    fn default() -> Self {
        TblOpt { header_rows: 0, pad: PAD_51, neg_paren: false, pos: TblPos::Left, gray: 10, no_auto_row: false }
    }
}

/// The spacing between text and lines of a new table, as 5.1 (and 6.2)
/// set it: left 0.083", right 0.083", top 0.1", bottom 0".
pub const PAD_51: [i32; 4] = [100, 100, 120, 0];

/// The spacing of a default table in the versions of this program before
/// 2.0.9 (their layout had no top spacing and counted the lines 0.05"
/// high): a file of theirs holding it means the default table.
pub const PAD_OLD: [i32; 4] = [120, 120, 0, 0];

impl TblOpt {
    pub fn is_default(&self) -> bool {
        *self == TblOpt::default()
    }
}

/// How the numbers of a table cell are shown (Table Edit, 2 Format,
/// Number Type).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum NumKind {
    #[default]
    General,
    Integer,
    Fixed,
    Percent,
    Currency,
    Accounting,
    Commas,
    Scientific,
    Date,
    Text,
}

impl NumKind {
    pub const ALL: [NumKind; 10] = [NumKind::General, NumKind::Integer, NumKind::Fixed, NumKind::Percent, NumKind::Currency, NumKind::Accounting, NumKind::Commas, NumKind::Scientific, NumKind::Date, NumKind::Text];
    pub fn name(self) -> &'static str {
        ["General", "Integer", "Fixed", "Percent", "Currency", "Accounting", "Commas", "Scientific", "Date", "Text"][self as usize]
    }
}

/// How a negative number is marked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum NegStyle {
    #[default]
    Minus,
    Paren,
    /// `DR` behind a negative number, `CR` behind the others.
    CrDr,
}

/// A number type with its options.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct CellNum {
    pub kind: NumKind,
    /// Digits behind the decimal point (0 to 15).
    pub digits: u8,
    /// Thousands separators.
    pub commas: bool,
    /// Formulas that use this cell get the number as it is shown.
    pub round: bool,
    pub neg: NegStyle,
    /// The currency symbol is shown …
    pub cur_on: bool,
    /// … at the left edge of the cell instead of beside the number.
    pub cur_align: bool,
    /// Which symbol: index into `math::CURRENCIES`.
    pub currency: u8,
    /// Which date format: index into `math::DATE_FORMATS`.
    pub date: u8,
}

impl CellNum {
    /// A number type with the options it starts with.
    pub fn of(kind: NumKind) -> CellNum {
        let money = matches!(kind, NumKind::Currency | NumKind::Accounting);
        CellNum {
            kind,
            digits: if matches!(kind, NumKind::General | NumKind::Integer | NumKind::Date | NumKind::Text) { 0 } else { 2 },
            commas: money || kind == NumKind::Commas,
            neg: if money || kind == NumKind::Commas { NegStyle::Paren } else { NegStyle::Minus },
            cur_on: money,
            cur_align: kind == NumKind::Accounting,
            ..Default::default()
        }
    }
}

/// What a `[Num Type]` code at the start of a cell is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumScope {
    Cell,
    /// Every cell of this cell's column that has no number type of its own.
    Column,
    /// Every cell of the table whose column has none either.
    Table,
}

/// Where the text of a cell stands in a row that is higher than it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum VAlign {
    #[default]
    Top,
    Center,
    Bottom,
}

/// The further settings of one cell (Table Edit, 2 Format, Cell).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct CellOpt {
    /// The text of the cell cannot be changed in the document.
    pub lock: bool,
    /// Formulas pass over this cell.
    pub ignore: bool,
    pub valign: VAlign,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Justify {
    Left,
    Center,
    Right,
    Full,
    /// Full, All Lines: the last line of a paragraph is stretched too.
    FullAll,
}

impl Justify {
    pub fn name(self) -> &'static str {
        match self {
            Justify::Left => "Left",
            Justify::Center => "Center",
            Justify::Right => "Right",
            Justify::Full => "Full",
            Justify::FullAll => "Full, All Lines",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabKind {
    Left,
    Center,
    Right,
    Decimal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabStop {
    /// Position in WPU, absolute from the left edge of the page.
    pub pos: i32,
    pub kind: TabKind,
    pub dot_leader: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabSet {
    pub stops: Vec<TabStop>,
    /// WP 5.1 "Relative to margin" tabs.  Positions are then relative to
    /// the left margin rather than the page edge.
    pub relative: bool,
}

impl TabSet {
    /// WP 5.1 default: relative tabs every 0.5" from -1" to +... (we only
    /// keep the useful positive part).
    pub fn default_tabs() -> TabSet {
        TabSet {
            stops: (-2..=30)
                .map(|i| TabStop { pos: i * 600, kind: TabKind::Left, dot_leader: false })
                .collect(),
            relative: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontSpec {
    pub name: String,
    /// Point size × 100 (so 12pt = 1200).
    pub size_cpt: u32,
}

impl FontSpec {
    pub fn default_font() -> FontSpec {
        FontSpec { name: "Courier New".into(), size_cpt: 1200 }
    }
}

/// A format code that lives in the text stream.
#[derive(Clone, Debug, PartialEq)]
pub enum Code {
    /// Hard return `[HRt]` — paragraph end.
    HRt,
    /// Hard page `[HPg]`.
    HPg,
    Tab,
    /// `[->Indent]` (F4).
    Indent,
    /// `[->Indent<-]` (Shift-F4).
    DblIndent,
    /// `[<-Mar Rel]` (Shift-Tab).
    MarRel,
    /// `[Center]` (Shift-F6) — centers text up to the next HRt/tab.
    Center,
    /// `[Flsh Rgt]` (Alt-F6).
    FlushRight,
    /// `[ ]` hard space (Home, Space).
    HardSpace,
    /// `[-]` hard hyphen (Home, -)… in WP 5.1 a plain '-' typed is a
    /// "hyphen character" shown as `[-]` too; we store a typed '-' as a
    /// normal char and use this for Home,- "hyphen character".
    HardHyphen,
    /// Soft hyphen `-` shown as `[- ]`… (Ctrl-hyphen).
    SoftHyphen,
    AttrOn(Attr),
    AttrOff(Attr),
    Font(FontSpec),
    /// `[L/R Mar:1",1"]`
    LRMargin { left: i32, right: i32 },
    /// `[T/B Mar:1",1"]`
    TBMargin { top: i32, bottom: i32 },
    /// `[Ln Spacing:1.5]` in hundredths (150).
    LineSpacing(u32),
    /// `[Just:Full]`
    Just(Justify),
    /// `[Tab Set:...]`
    TabSet(TabSet),
    /// `[Center Pg]`
    CenterPage,
    /// `[Comment]`
    Comment(String),
    /// `[Date:...]` — date code (Shift-F5, 2) with the WP format string.
    DateCode(String),
    /// `[Hyph On]` / `[Hyph Off]`
    Hyphenation(bool),
    /// `[W/O On]` / `[W/O Off]` — widow/orphan protection.
    WidowOrphan(bool),
    /// `[Pg Num:n]` new page number.
    PageNumber(u32),
    /// `[Pg Numbering:...]` position 0..9 (0 = none)
    PageNumberPos(u8),
    /// `[Suppress:...]`
    Suppress(u8),
    /// `[Footnote:1;[Note Num]…]` / `[Endnote:…]` — the note text lives
    /// inside the code, exactly like WP.  Numbers are automatic.  The text
    /// leaves out the number (the options' style for the number in the
    /// note goes in front) unless it holds its own `[Note Num]` (see
    /// `notes::with_number`).
    Note { kind: NoteKind, els: Vec<El> },
    /// `[Header A:Every page;…]`, `[Footer B:…]`.
    /// which: 0 Header A, 1 Header B, 2 Footer A, 3 Footer B,
    /// 4 Watermark A, 5 Watermark B (text printed behind the body text).
    HeadFoot { which: u8, occ: Occurrence, els: Vec<El> },
    /// `[Tbl Def:I;3,2",2",2"]` — start of a table; column widths in WPU.
    TblDef { cols: Vec<i32> },
    /// `[Row]` — start of a table row.
    Row,
    /// `[Cell]` — start of a table cell.
    Cell,
    /// `[Join:2x1]` — directly after a `[Cell]`: this cell is joined with
    /// its neighbours and covers `cols` columns and `rows` rows (Table
    /// Edit, 7 Join).  The covered cells stay in the stream, empty.
    Join { cols: u8, rows: u8 },
    /// `[Tbl Opt:Hdr 1;Pos Center]` — directly after a `[Tbl Def]`: the
    /// table-wide settings of Table Edit, 4 Header and 6 Options.  Only
    /// there when something differs from the defaults.
    TblOpt(TblOpt),
    /// `[Cell Lines:Top Double;Shade On]` — after a `[Cell]` (behind its
    /// `[Join]`, if any): the lines of this cell that were set in Table
    /// Edit, 3 Lines, and its shading.  Only there when something is set.
    CellFmt(CellFmt),
    /// `[Num Type:Currency]`, `[Col Num Type:…]`, `[Tbl Num Type:…]` — at
    /// the start of a cell: the number type of this cell, of its column,
    /// or of the whole table (Table Edit, 2 Format and 6 Options).  A
    /// cell's own type goes before its column's, that before the table's.
    NumType { scope: NumScope, fmt: CellNum },
    /// `[Cell Opt:Lock;Ignore;Center]` — at the start of a cell: locked,
    /// ignored when calculating, vertical alignment.  Only there when
    /// something is set.
    CellOpt(CellOpt),
    /// `[Cell Attr:Bold]`, `[Col Fmt:…]`, `[Row Fmt:Hgt 0.5"]`, `[Cell Look:…]`
    /// — at the start of a cell: text attributes and decimal alignment of
    /// the cell or its column, fixed column width, row height and margins,
    /// lines and fills with colours (see `tblx.rs`).
    TblX(crate::tables::tblx::TblX),
    /// `[Value:1234.567]` — at the start of a cell with a number type:
    /// the number that was typed, as exact as it was typed.  The text of
    /// the cell shows it in the cell's number type (`shown`: that text;
    /// when the cell reads differently, something else was typed since).
    NumVal { val: String, shown: String },
    /// `[Tbl Off]` — end of the table.
    TblOff,
    /// `[Col Def:Newspaper;2;1",4";4.5",7.5"]` — text column definition
    /// (Alt-F7, 1 Columns, 3 Define): left and right edge of every column,
    /// WPU from the left paper edge.
    ColDef { kind: ColKind, cols: Vec<(i32, i32)> },
    /// `[Col On]` — text columns on (uses the last [Col Def]).
    ColOn,
    /// `[Col Off]` — text columns off.
    ColOff,
    /// Tracked change start: inserted (`del` = false) or deleted text,
    /// with author and ISO date — Word's w:ins / w:del.
    RevOn { del: bool, author: String, date: String },
    /// Tracked change end.
    RevOff { del: bool },
    /// Merge command (WP 5.1 merge language), e.g. `FIELD`, `END RECORD`.
    /// Shown as `{FIELD}` on screen, `[Mrg:FIELD]` in Reveal Codes; its
    /// parameters follow as ordinary text, each ending with `~`.
    Merge(String),
    /// `[Math Def]` — math column definition (columns A–X).
    MathDef(Vec<MathCol>),
    /// `[Math On]` / `[Math Off]`.
    Math(bool),
    /// Math operator `+ = * t T ! N` (shown, not printed).
    MathOp(char),
    /// Table cell formula (Table Edit, Math, Formula): `A1+B1*2`, `+`,
    /// `=`, `*`.  Sits at the start of the cell; the computed value
    /// follows as ordinary text.
    Formula(String),
    /// `[Name:Wage]` — at the start of a table cell: a name for this cell
    /// (`cols` × `rows` = 1 × 1), for the block of cells that starts here,
    /// for its column (1 × 0), its row (0 × 1) or the whole table (0 × 0),
    /// to be used in formulas (Table Edit, Math, Names).
    TblName { name: String, cols: u16, rows: u16 },
    /// `[Flt Cell Begin:formula]` — a floating cell: a formula in ordinary
    /// text; its result stands between this code and `[Flt Cell End]`.
    FltCell(String),
    /// `[Flt Cell End]`.
    FltCellEnd,
    /// `[Link:file;range]` — start of a spreadsheet link (Ctrl-F5, 5).
    SsLink { file: String, range: String, table: bool },
    /// `[Link End]`.
    SsLinkEnd,
    /// `[Link:url]` — start of a hyperlink (Word's w:hyperlink); `#name`
    /// points to a bookmark in the document.
    Link(String),
    /// `[Link End]` — end of the hyperlink text.
    LinkEnd,
    /// `[Bookmark:name]` — a named place in the document.
    Bookmark(String),
    /// `[Style On:Name]` — start of a paired style (Alt-F8).  The style's
    /// codes live in `Document::styles` and are applied by layout.
    StyleOn(String),
    /// `[Style Off:Name]` — end of a paired style.
    StyleOff(String),
    /// `[Open Style:Name]` — an open (non-paired) style.
    OpenStyle(String),
    /// `[Par Num:Auto]` (None: level from the tab position) or
    /// `[Par Num:3]` (fixed level 1..8).  The number is computed by layout.
    ParNum(Option<u8>),
    /// `[Par Num Def]` — paragraph numbering definition (Shift-F5, 6).
    ParNumDef(ParNumDef),
    /// `[Outline On]` / `[Outline Off]` — outline mode (Shift-F5, 4).
    Outline(bool),
    /// Further Shift-F8 Format codes (hyphenation zone, line height, line
    /// numbering, paper size, advance, language, hard tabs …) — see fmt.rs.
    Fmt(crate::fmt::Fmt),
    /// Graphics box (Alt-F9): `[Fig Box:1;FILE.WPG;]`, `[Tbl Box:…]`,
    /// `[Text Box:…]`, `[Usr Box:…]`, `[Equ Box:…]` — see gfx.rs.
    GBox(Box<crate::gfx::GBox>),
    /// Box options `[Fig Opt]`, `[Tbl Opt]`… for the following boxes.
    BoxOpt(Box<crate::gfx::BoxOpts>),
    /// `[New Fig Num:n]` …
    BoxNewNum(crate::gfx::BoxKind, u32),
    /// `[Box Num]` — the box number inside a caption.
    BoxNum,
    /// `[HLine:…]` / `[VLine:…]` graphic lines.
    GLine(crate::gfx::GLine),
    /// A code we imported but do not (yet) understand.  Kept verbatim so
    /// nothing is lost; shown with its WP name.
    Unknown { name: String, data: Vec<u8> },
    /// Mark Text (Alt-F5) codes: ToC/list/index/ToA marks, definitions,
    /// cross-references and master-document codes — see [`Mark`].
    Mark(Mark),
    /// Flush right with dot leader (`[Dot Flsh Rgt]`), used by generated
    /// tables of contents/lists/indexes.
    FlushRightDot,
    /// Centre with dot leader (`[Dot Center]`: Shift-F6 twice, as in 5.1
    /// and 6.2): the dots from the margin up to the centred text.
    CenterDot,
}

/// Mark Text codes (WP 5.1 Alt-F5; WP 5.x group 0xD7 / 0x9B).
#[derive(Clone, Debug, PartialEq)]
pub enum Mark {
    /// `[Mark:ToC,1]` (list = false: ToC level n) / `[Mark:List,n]`.
    Begin { list: bool, n: u8 },
    /// `[End Mark:ToC,1]` / `[End Mark:List,n]`.
    End { list: bool, n: u8 },
    /// `[Index:heading;subheading]`.
    Index { heading: String, sub: String },
    /// `[ToA:1;short form;full form]` — section 0 = short form only.
    ToA { section: u8, short: String, full: String },
    /// `[Def Mark:ToC,n:…]` — n levels; page-number style per level
    /// (0 none, 1 follows, 2 (follows), 3 flush right, 4 flush right + leader).
    DefToc { levels: u8, wrap_last: bool, styles: [u8; 5] },
    /// `[Def Mark:List,n:s]`.
    DefList { n: u8, style: u8 },
    /// `[Def Mark:Index,s]` with an optional concordance file.
    DefIndex { style: u8, concordance: String },
    /// `[Def Mark:ToA,n]`.
    DefToA { section: u8, dots: bool, underline: bool, blank: bool },
    /// `[End Def]` — end of generated text.
    EndDef,
    /// `[Ref(name):Pg 2]` — kind: 0 page, 1 paragraph, 2 footnote,
    /// 3 endnote, 4 figure, 5 table box, 6 text box, 7 user box, 8 equation;
    /// `text` is the value shown in the document (updated by Generate).
    Ref { name: String, kind: u8, text: String },
    /// `[Target(name)]`.
    Target { name: String },
    /// `[Subdoc:FILE]` (condensed master document).
    Subdoc(String),
    /// `[Subdoc Start:FILE]` / `[Subdoc End:FILE]` around expanded text.
    SubdocStart(String),
    SubdocEnd(String),
}

impl Mark {
    /// The reference kind's short name as WP shows it in `[Ref(..):Pg 2]`.
    pub fn ref_kind_name(kind: u8) -> &'static str {
        ["Pg", "Par", "Ftn", "End", "Fig", "Tbl", "Txt Box", "Usr Box", "Equ Box", "Sec Pg", "Chap", "Vol"].get(kind as usize).copied().unwrap_or("Pg")
    }
}

impl Code {
    /// Is this a paired-attribute code?
    pub fn attr(&self) -> Option<(Attr, bool)> {
        match self {
            Code::AttrOn(a) => Some((*a, true)),
            Code::AttrOff(a) => Some((*a, false)),
            _ => None,
        }
    }
}

/// One column of a math definition (Alt-F7, Math, Define).
#[derive(Clone, Debug, PartialEq)]
pub struct MathCol {
    /// 0 = Calculation, 1 = Text, 2 = Numeric, 3 = Total.
    pub kind: u8,
    /// Negative numbers in parentheses `(50.00)` (else `-50.00`).
    pub paren: bool,
    /// Number of digits to the right (0–4).
    pub digits: u8,
    /// Calculation formula (calculation columns only).
    pub formula: String,
}

impl MathCol {
    /// WP 5.1 default: 24 numeric columns, minus sign, 2 digits.
    pub fn defaults() -> Vec<MathCol> {
        (0..24).map(|_| MathCol { kind: 2, paren: false, digits: 2, formula: String::new() }).collect()
    }
}

/// One element of the document stream.
#[derive(Clone, Debug, PartialEq)]
pub enum El {
    Ch(char),
    Code(Code),
}

impl El {
    pub fn is_char(&self) -> bool {
        matches!(self, El::Ch(_))
    }
    pub fn code(&self) -> Option<&Code> {
        match self {
            El::Code(c) => Some(c),
            _ => None,
        }
    }
}

/// Style type (Alt-F8, Edit, 2 Type).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum StyleKind {
    /// 5.1's paired style: on and off codes around any text.  6.x calls
    /// it a character style.
    #[default]
    Paired,
    Open,
    Outline,
    /// 6.x: a paired style that always covers whole paragraphs.
    Paragraph,
    /// 6.x: a paired style around characters (as `Paired`, made in the
    /// 6.x boxes).
    Character,
}

impl StyleKind {
    /// As the 5.1 screens name it.
    pub fn name(self) -> &'static str {
        match self {
            StyleKind::Paired | StyleKind::Character => "Paired",
            StyleKind::Open => "Open",
            StyleKind::Outline => "Outline",
            StyleKind::Paragraph => "Paragraph",
        }
    }
    /// As the 6.x boxes name it.
    pub fn name62(self) -> &'static str {
        match self {
            StyleKind::Paired | StyleKind::Character => "Character",
            StyleKind::Open => "Open",
            StyleKind::Outline => "Outline",
            StyleKind::Paragraph => "Paragraph",
        }
    }
    /// Has `[Style On]` and `[Style Off]` (everything but an open style).
    pub fn paired(self) -> bool {
        self != StyleKind::Open
    }
}

/// What Enter does inside a paired style (Alt-F8, Edit, 5 Enter).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum EnterAction {
    #[default]
    HRt,
    Off,
    OffOn,
}

impl EnterAction {
    pub fn name(self) -> &'static str {
        match self {
            EnterAction::HRt => "HRt",
            EnterAction::Off => "Off",
            EnterAction::OffOn => "Off/On",
        }
    }
}

/// A style definition (document style list or style library).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct StyleDef {
    pub name: String,
    pub kind: StyleKind,
    pub description: String,
    /// Codes (and text) applied at `[Style On]` / `[Open Style]`.
    pub on: Vec<El>,
    /// Codes applied at `[Style Off]` (paired styles only).
    pub off: Vec<El>,
    pub enter: EnterAction,
    /// Based On: the style whose codes come before this style's own
    /// (empty: none).  See `styles::on_els`.
    pub based: String,
    /// Enter Key Action "off and link to": the style that Enter turns on
    /// after turning this one off (empty: none).
    pub link: String,
}

/// Number style of one paragraph-numbering level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumFmt {
    Decimal,
    LowerLetter,
    UpperLetter,
    LowerRoman,
    UpperRoman,
    Bullet,
    /// 01, 02 … 09, 10 ("Legal 2" of 6.2; Word's `decimalZero`)
    Decimal2,
}

/// One level of a paragraph number definition.  `text` is a pattern in
/// which `%1`…`%8` stand for the numbers of levels 1…8 (Word's lvlText),
/// e.g. `%1.`, `(%2)`, `%1.%2` (legal: attached to the previous level) or
/// a bullet character.
#[derive(Clone, Debug, PartialEq)]
pub struct NumLevel {
    pub fmt: NumFmt,
    pub text: String,
    pub start: u32,
}

/// `[Par Num Def]`: Shift-F5, 6 Define.
#[derive(Clone, Debug, PartialEq)]
pub struct ParNumDef {
    /// Always 8 levels.
    pub levels: Vec<NumLevel>,
    pub enter_inserts: bool,
    pub auto_adjust: bool,
    pub outline_style: String,
}

/// Page setup / "document initial codes".
#[derive(Clone, Debug, PartialEq)]
pub struct InitialFormat {
    pub page_width: i32,
    pub page_height: i32,
    pub left: i32,
    pub right: i32,
    pub top: i32,
    pub bottom: i32,
    pub font: FontSpec,
    pub tabs: TabSet,
    pub justify: Justify,
    pub line_spacing: u32,
}

impl Default for InitialFormat {
    fn default() -> Self {
        // WP 5.1 defaults (1" margins, full justification), paper size from
        // the system locale (A4 in Europe, Letter in the US).
        let (pw, ph) = crate::sys::default_paper();
        InitialFormat {
            page_width: pw,
            page_height: ph,
            left: WPU_PER_INCH,
            right: WPU_PER_INCH,
            top: WPU_PER_INCH,
            bottom: WPU_PER_INCH,
            font: FontSpec::default_font(),
            tabs: TabSet::default_tabs(),
            justify: Justify::Full,
            line_spacing: 100,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Summary {
    pub descriptive_name: String,
    pub subject: String,
    pub author: String,
    pub typist: String,
    pub comments: String,
    /// Descriptive type, account and keywords (the summary of 5.1 and 6.x).
    pub doc_type: String,
    pub account: String,
    pub keywords: String,
}

#[derive(Clone, Debug, Default)]
pub struct Document {
    pub els: Vec<El>,
    pub init: InitialFormat,
    /// Document initial codes (Shift-F8, 3 Document, 2 Initial Codes).
    pub initial_codes: Vec<El>,
    pub summary: Summary,
    /// Permanent document identity (for revision history); kept in the
    /// .docx custom properties, which Word preserves.
    pub id: String,
    /// Track changes is switched on for this document.
    pub track: bool,
    /// Ctrl-F5 Password: saved as an encrypted .docx (never written to disk
    /// in clear; not part of the code stream).
    pub password: Option<String>,
    /// The document's style list (Alt-F8).
    pub styles: Vec<StyleDef>,
    /// The document's own line styles (Graphics, Line Styles): a `Pen`
    /// of style `linefill::USER + n` is the n-th of them.
    pub line_defs: Vec<crate::linefill::LineDef>,
    /// The document's own border styles and fill styles: a name and what
    /// it is (linefill.rs).  A border or fill that is one of them holds
    /// its value, not its name.
    pub deco_defs: Vec<(String, crate::linefill::Deco)>,
    pub fill_defs: Vec<(String, crate::linefill::Fill)>,
    /// The document's own graphics box styles (gbox.rs); a box names
    /// the style it is based on.
    pub box_styles: Vec<crate::gbox::BoxStyle>,
    /// Format: Document settings (redline method, display pitch).
    pub opts: crate::fmt::DocOpts,
    /// The Speller's dictionary of this document (6.2: document dictionary).
    pub sup_words: Vec<crate::suppdict::Entry>,
    /// The full name of the file the document was opened from or last
    /// saved to (empty: never saved); what `[Filename]` shows.  Kept by
    /// the editor, never written into a file.
    pub file_path: String,
    /// On the editing screen of a note: its number as the `[Note Num]`
    /// code in it shows it.  Never written into a file.
    pub note_label: String,
    /// On the editing screen of a header, footer or note, and while one
    /// is laid out to print: the codes it starts with after the initial
    /// ones (the margins, font and tab settings in force where it stands
    /// in its document, `layout::Starts`).  Never written into a file.
    pub nest_start: Vec<El>,
    /// Which document this is while the program runs (what was copied
    /// or cut knows where it came from: carry.rs); a note's text has the
    /// key of its document.  Never written into a file.
    pub key: crate::carry::DocKey,
}

/// A new random-enough 128-bit id as 32 hex digits.
pub fn new_doc_id() -> String {
    use std::hash::{BuildHasher, Hasher};
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let mut out = String::new();
    for k in 0..2u64 {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        h.write_u128(t);
        h.write_u32(std::process::id());
        h.write_u64(COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed) ^ (k << 32));
        out.push_str(&format!("{:016x}", h.finish()));
    }
    out
}

impl Document {
    pub fn new() -> Self {
        Document::default()
    }

    pub fn from_text(s: &str) -> Self {
        let mut d = Document::new();
        for ch in s.chars() {
            match ch {
                '\n' => d.els.push(El::Code(Code::HRt)),
                '\r' => {}
                '\t' => d.els.push(El::Code(Code::Tab)),
                '\u{c}' => d.els.push(El::Code(Code::HPg)),
                c => d.els.push(El::Ch(c)),
            }
        }
        d
    }

    pub fn len(&self) -> usize {
        self.els.len()
    }

    pub fn is_empty(&self) -> bool {
        self.els.is_empty()
    }

    /// Plain text of a range (codes → nothing / \n / \t).
    pub fn plain_text(&self, from: usize, to: usize) -> String {
        let mut s = String::new();
        let from = from.min(self.els.len());
        for (k, e) in self.els[from..to.min(self.els.len())].iter().enumerate() {
            // tables: a tab between cells, a new line for every row
            let after_start = k > 0 && matches!(self.els[from + k - 1], El::Code(Code::Row | Code::TblDef { .. } | Code::TblOpt(_)));
            match e {
                El::Ch(c) => s.push(*c),
                El::Code(Code::Cell) if !after_start && k > 0 => s.push('\t'),
                El::Code(Code::Row) if !after_start && k > 0 => s.push('\n'),
                El::Code(Code::TblDef { .. }) if !s.is_empty() && !s.ends_with('\n') => s.push('\n'),
                El::Code(Code::TblOff) => s.push('\n'),
                El::Code(Code::HRt) => s.push('\n'),
                El::Code(Code::HPg) => s.push('\u{c}'),
                El::Code(Code::Tab | Code::Indent | Code::DblIndent | Code::Fmt(crate::fmt::Fmt::HardTab(_) | crate::fmt::Fmt::DecTab)) => s.push('\t'),
                El::Code(Code::HardSpace) => s.push('\u{a0}'),
                El::Code(Code::HardHyphen) => s.push('-'),
                _ => {}
            }
        }
        s
    }

    /// A file from another program that holds hidden text: that program
    /// did not show it, so it starts out not shown here either.
    pub fn hide_foreign_hidden(&mut self) {
        if self.els.iter().any(|e| matches!(e, El::Code(Code::AttrOn(Attr::Hidden)))) {
            self.opts.hide_hidden = true;
        }
    }

    /// Attribute state in effect *before* element `idx`.
    pub fn attrs_at(&self, idx: usize) -> AttrSet {
        let mut a = AttrSet::default();
        crate::layout::each_code_before(&self.els, idx, crate::layout::K_ATTR, |c| {
            if let Some((at, on)) = c.attr() {
                a.set(at, on);
            }
        });
        a
    }

    /// For a paired attribute code at `idx`, find its partner.
    pub fn partner_of(&self, idx: usize) -> Option<usize> {
        // paired styles: [Style On:X] … [Style Off:X]
        match self.els.get(idx)? {
            El::Code(Code::StyleOn(n)) => {
                let off = El::Code(Code::StyleOff(n.clone()));
                return self.els[idx + 1..].iter().position(|e| *e == off).map(|p| p + idx + 1);
            }
            El::Code(Code::StyleOff(n)) => {
                let on = El::Code(Code::StyleOn(n.clone()));
                return self.els[..idx].iter().rposition(|e| *e == on);
            }
            _ => {}
        }
        let (attr, on) =self.els.get(idx)?.code()?.attr()?;
        if on {
            for (i, e) in self.els.iter().enumerate().skip(idx + 1) {
                match e.code().and_then(|c| c.attr()) {
                    Some((a, false)) if a == attr => return Some(i),
                    Some((a, true)) if a == attr => return None,
                    _ => {}
                }
            }
        } else {
            for i in (0..idx).rev() {
                match self.els[i].code().and_then(|c| c.attr()) {
                    Some((a, true)) if a == attr => return Some(i),
                    Some((a, false)) if a == attr => return None,
                    _ => {}
                }
            }
        }
        None
    }

    /// Remove redundant attribute codes created by editing:
    /// `[BOLD][bold]` with nothing in between, `[bold][BOLD]` adjacent, and
    /// off-codes with no matching on, on-codes left dangling at end.
    pub fn normalize_attrs(&mut self) {
        loop {
            let mut changed = false;
            let mut i = 0;
            while i + 1 < self.els.len() {
                let a = self.els[i].code().and_then(|c| c.attr());
                let b = self.els[i + 1].code().and_then(|c| c.attr());
                if let (Some((x, xon)), Some((y, yon))) = (a, b) {
                    if x == y && xon != yon {
                        self.els.drain(i..i + 2);
                        changed = true;
                        continue;
                    }
                }
                i += 1;
            }
            // Drop off-codes whose attr is not on, and duplicate on-codes.
            // (a note behind `[BOLD][Ftn Opt][bold]` starts with it on)
            let mut state = AttrSet::default();
            for e in &self.nest_start {
                if let El::Code(Code::AttrOn(a)) = e {
                    state.set(*a, true);
                }
            }
            let mut j = 0;
            // (in a style that has an attribute its off-code means
            // something: `ended` are those that such a code ended)
            let mut open: Vec<(String, AttrSet)> = vec![];
            let mut ended = AttrSet::default();
            while j < self.els.len() {
                match &self.els[j] {
                    El::Code(Code::StyleOn(n)) => {
                        let (mut has, mut said) = (AttrSet::default(), AttrSet::default());
                        let mut name = n.as_str();
                        for _ in 0..32 {
                            let Some(s) = self.styles.iter().find(|s| s.name == name) else { break };
                            // (the style itself counts before the one it is based on)
                            for (a, on) in s.on.iter().filter_map(|e| e.code()?.attr()) {
                                if !said.has(a) {
                                    said.set(a, true);
                                    has.set(a, on);
                                }
                            }
                            name = &s.based;
                        }
                        open.push((n.clone(), has));
                    }
                    El::Code(Code::StyleOff(n)) => {
                        if let Some(k) = open.iter().rposition(|o| o.0 == *n) {
                            // (its off-codes end them in a style around it too)
                            let had = open.remove(k).1.0;
                            ended.0 = ended.0 & !had | open.iter().fold(0, |x, o| x | o.1.0) & had;
                        }
                    }
                    _ => {}
                }
                if let Some((at, on)) = self.els[j].code().and_then(|c| c.attr()) {
                    if !state.has(at) && ended.has(at) == on && open.iter().any(|o| o.1.has(at)) {
                        ended.set(at, !on);
                        j += 1;
                        continue;
                    }
                    if state.has(at) == on {
                        self.els.remove(j);
                        changed = true;
                        continue;
                    }
                    state.set(at, on);
                }
                j += 1;
            }
            if !changed {
                break;
            }
        }
    }
}

/// Setup → Environment → Units of Measure: '"' inches, 'c' cm, 'p' points,
/// 'w' 1200ths, 'u' WP 4.2 units.  (entry/display of numbers, status line)
pub static UNIT_ENTRY: Setting = Setting::new(b'"' as usize);
pub static UNIT_STATUS: Setting = Setting::new(b'"' as usize);

/// A setting of the program that is read far from its window (the units
/// of measure, Comments Display, …): one for the process.  Under test
/// each thread has its own, with the value the program starts with: the
/// tests run at the same time in one process, and one that goes through
/// Setup changed what the others measured and laid out (found by the
/// second review of round 2.0.14: tables with "1u" for 0.083").
pub struct Setting {
    #[cfg(not(test))]
    all: std::sync::atomic::AtomicUsize,
    #[cfg(test)]
    start: usize,
}

#[cfg(test)]
thread_local! {
    /// The settings this thread has changed, by the address of each.
    static OWN_SETTINGS: std::cell::RefCell<Vec<(usize, usize)>> = const { std::cell::RefCell::new(Vec::new()) };
}

impl Setting {
    pub const fn new(start: usize) -> Setting {
        #[cfg(not(test))]
        return Setting { all: std::sync::atomic::AtomicUsize::new(start) };
        #[cfg(test)]
        Setting { start }
    }

    pub fn get(&self) -> usize {
        #[cfg(not(test))]
        return self.all.load(std::sync::atomic::Ordering::Relaxed);
        #[cfg(test)]
        OWN_SETTINGS.with(|o| o.borrow().iter().find(|x| x.0 == self as *const Setting as usize).map_or(self.start, |x| x.1))
    }

    /// Sets it; returns what it was.
    pub fn set(&self, v: usize) -> usize {
        #[cfg(not(test))]
        return self.all.swap(v, std::sync::atomic::Ordering::Relaxed);
        #[cfg(test)]
        OWN_SETTINGS.with(|o| {
            let mut o = o.borrow_mut();
            let me = self as *const Setting as usize;
            match o.iter_mut().find(|x| x.0 == me) {
                Some(x) => std::mem::replace(&mut x.1, v),
                None => {
                    o.push((me, v));
                    self.start
                }
            }
        })
    }

    // (as the atomic types they stand for are used)
    pub fn load(&self, _: std::sync::atomic::Ordering) -> u8 {
        self.get() as u8
    }

    pub fn store(&self, v: u8, _: std::sync::atomic::Ordering) {
        self.set(v as usize);
    }
}

/// A `Setting` that is on or off.
pub struct Switch(Setting);

impl Switch {
    pub const fn new(on: bool) -> Switch {
        Switch(Setting::new(on as usize))
    }

    pub fn load(&self, _: std::sync::atomic::Ordering) -> bool {
        self.0.get() != 0
    }

    pub fn store(&self, on: bool, _: std::sync::atomic::Ordering) {
        self.0.set(on as usize);
    }

    pub fn swap(&self, on: bool, _: std::sync::atomic::Ordering) -> bool {
        self.0.set(on as usize) != 0
    }
}

pub fn fmt_unit(wpu: i32, unit: u8) -> String {
    match unit {
        b'c' => fmt_dec(wpu as f64 * 2.54 / 1200.0, 2) + "c",
        b'p' => fmt_dec(wpu as f64 * 72.0 / 1200.0, 1) + "p",
        b'w' => format!("{wpu}w"),
        b'u' => fmt_dec(wpu as f64 / 120.0, 0) + "u",
        b'i' => fmt_inches_raw(wpu).replace('"', "i"),
        _ => fmt_inches_raw(wpu),
    }
}

fn fmt_dec(v: f64, places: usize) -> String {
    let s = format!("{v:.places$}");
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

/// A measurement in the user's chosen unit (WP calls it "inches" but it
/// follows Setup: Units of Measure).
pub fn fmt_inches(wpu: i32) -> String {
    fmt_unit(wpu, UNIT_ENTRY.load(std::sync::atomic::Ordering::Relaxed))
}

/// `fmt_inches`, but in inches a value between two hundredths to the
/// thousandth, as 5.1 shows the spacing of table cells (`0.083"`): typed
/// again as it stands it gives the same value.
pub fn fmt_inches_fine(wpu: i32) -> String {
    let s = fmt_inches(wpu);
    if !s.ends_with('"') || (wpu as i64 * 100) % WPU_PER_INCH as i64 == 0 {
        return s;
    }
    let th = ((wpu as i64 * 1000) as f64 / WPU_PER_INCH as f64).round() as i64;
    let t = format!("{}.{:03}", th.abs() / 1000, th.abs() % 1000);
    format!("{}{}\"", if th < 0 { "-" } else { "" }, t.trim_end_matches('0').trim_end_matches('.'))
}

/// For the status line (Ln / Pos).
pub fn fmt_status(wpu: i32) -> String {
    fmt_unit(wpu, UNIT_STATUS.load(std::sync::atomic::Ordering::Relaxed))
}

/// Render a WPU distance in inches as WP shows it: `1"`, `1.5"`, `0.33"`.
pub fn fmt_inches_raw(wpu: i32) -> String {
    let hundredths = ((wpu as i64 * 100) as f64 / WPU_PER_INCH as f64).round() as i64;
    let neg = hundredths < 0;
    let h = hundredths.abs();
    let mut s = format!("{}", h / 100);
    let frac = h % 100;
    if frac != 0 {
        if frac % 10 == 0 {
            s.push_str(&format!(".{}", frac / 10));
        } else {
            s.push_str(&format!(".{:02}", frac));
        }
    }
    if neg {
        s.insert(0, '-');
    }
    s.push('"');
    s
}

/// Parse a measurement typed by the user (`1.5`, `1.5"`, `1 1/2`, `3c`
/// cm, `36p` points, `10m` mm…) into WPU.
pub fn parse_measure(s: &str) -> Option<i32> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    let (num, unit) = match s.char_indices().find(|(_, c)| c.is_ascii_alphabetic() || *c == '"' || *c == '\'') {
        Some((i, _)) => (s[..i].trim(), s[i..].trim()),
        None => (s, ""),
    };
    let mut val = 0f64;
    // Support "1 1/2"
    for part in num.split_whitespace() {
        if let Some((a, b)) = part.split_once('/') {
            let a: f64 = a.trim().replace(',', ".").parse().ok()?;
            let b: f64 = b.trim().replace(',', ".").parse().ok()?;
            if b == 0.0 {
                return None;
            }
            val += a / b;
        } else {
            val += part.replace(',', ".").parse::<f64>().ok()?;
        }
    }
    let default_unit = UNIT_ENTRY.load(std::sync::atomic::Ordering::Relaxed);
    let unit = if unit.is_empty() { (default_unit as char).to_string() } else { unit.to_string() };
    let inches = match unit.to_ascii_lowercase().as_str() {
        "\"" | "i" | "in" => val,
        "c" | "cm" => val / 2.54,
        "m" | "mm" => val / 25.4,
        "p" | "pt" => val / 72.0,
        "w" => val / 1200.0,
        "u" => val / 6.0, // WP 4.2 units: lines/columns — approx
        _ => return None,
    };
    Some((inches * WPU_PER_INCH as f64).round() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inches_format() {
        assert_eq!(fmt_inches(1200), "1\"");
        assert_eq!(fmt_inches(1800), "1.5\"");
        assert_eq!(fmt_inches(1400), "1.17\"");
        assert_eq!(fmt_inches(0), "0\"");
    }

    #[test]
    fn measure_parse() {
        assert_eq!(parse_measure("1.5"), Some(1800));
        assert_eq!(parse_measure("1 1/2\""), Some(1800));
        assert_eq!(parse_measure("2,54c"), Some(1200));
        assert_eq!(parse_measure("72p"), Some(1200));
    }

    #[test]
    fn normalize() {
        let mut d = Document::new();
        d.els = vec![
            El::Code(Code::AttrOn(Attr::Bold)),
            El::Code(Code::AttrOff(Attr::Bold)),
            El::Ch('a'),
            El::Code(Code::AttrOff(Attr::Italic)),
        ];
        d.normalize_attrs();
        assert_eq!(d.els, vec![El::Ch('a')]);
    }
}
