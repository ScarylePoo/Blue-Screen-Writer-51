//! The code menus of the 5.1 search prompts: Shift-F8, Ctrl-F8 and the
//! other menu keys at `-> Srch:` offer the codes to look for, as measured
//! on the real 5.1 (round 2.0.14).  A choice puts the code into the search
//! text; a key that is no choice takes the menu away and is lost, as in
//! 5.1 (a macro that goes through the menus of the document goes on with
//! its next key at the prompt).

use crate::doc::Attr;
use crate::grid::Grid;
use crate::keys::Func;
use crate::ui::Wp;

/// What a choice does.
#[derive(Clone, Copy)]
pub enum Go {
    /// this code
    C(&'static str),
    /// an attribute: its code, or the one that ends it where it is on
    A(Attr),
    M(&'static Menu),
    /// back to the prompt with nothing
    No,
}
use Go::*;

/// A menu: its one or two lines (`~` before the letters), what its choices
/// do in their order (keys 1 to 9, then A).
pub struct Menu {
    lines: &'static [&'static str],
    go: &'static [Go],
}

const fn m(lines: &'static [&'static str], go: &'static [Go]) -> Menu {
    Menu { lines, go }
}

static LINE_FMT: Menu = m(&["1 Line ~Height; 2 Line ~Numbering; 3 Line ~Spacing: 0"], &[C("Ln Height"), C("Ln Num"), C("Ln Spacing")]);
static HYPH: Menu = m(&["1 ~On; 2 O~ff: 0"], &[C("Hyph On"), C("Hyph Off")]);
static WO: Menu = m(&["1 ~On; 2 O~ff: 0"], &[C("W/O On"), C("W/O Off")]);
static LINE: Menu = m(
    &["1 H~yphen; 2 H~Zone; 3 ~/; 4 ~Justification; 5 ~Line; 6 ~Margins; 7 ~Tab Set; 8 ~W/O: 0"],
    &[M(&HYPH), C("HZone"), C("/"), C("Just"), M(&LINE_FMT), C("L/R Mar"), C("Tab Set"), M(&WO)],
);
static HEADER: Menu = m(&["1 Header ~A; 2 Header ~B: 0"], &[C("Header A"), C("Header B")]);
static FOOTER: Menu = m(&["1 Footer ~A; 2 Footer ~B: 0"], &[C("Footer A"), C("Footer B")]);
static PAGE_NUM: Menu = m(&["Page Number: 1 ~New; 2 ~Style; 3 ~Insert; 4 ~Position: 0"], &[C("Pg Num"), C("Pg Num Style"), C("Insert Pg Num"), C("Pg Numbering")]);
static PAGE: Menu = m(
    &["1 ~Cntr; 2 F~orce; 3 ~Hdr; 4 ~Ftr; 5 T/B ~Mar; 6 Pg~Num; 7 ~Sz/Typ; 8 S~up: 0"],
    &[C("Center Pg"), C("Force"), M(&HEADER), M(&FOOTER), C("T/B Mar"), M(&PAGE_NUM), C("Paper Sz/Typ"), C("Suppress")],
);
static PRINTER: Menu = m(
    &["1 ~Kerning; 2 ~Ptr Cmnd; 3 ~Width Adj; 4 ~Just Lim; 5 ~BLine; 6 ~Leading: 0"],
    &[C("Kern"), C("Ptr Cmnd"), C("Wrd/Ltr Spacing"), C("Just Lim"), C("Bline"), C("Leading Adj")],
);
static OTHER: Menu = m(
    &["1 ~Advance; 2 ~Block Protect; 3 ~Conditional EOP; 4 ~Decimal Char; 5 ~Language;", "6 ~Overstrike; 7 ~Printer Functions; 8 ~Underline Spaces/Tabs; 9 Bo~rder Opt: 0"],
    &[C("Adv"), C("Block Pro"), C("Cndl EOP"), C("Decml/Algn Char"), C("Lang"), C("Ovrstk"), M(&PRINTER), C("Undrln"), C("Brdr Opt")],
);
static FORMAT: Menu = m(&["1 ~Line; 2 ~Page; 3 ~Other: 0"], &[M(&LINE), M(&PAGE), M(&OTHER)]);

static SIZE: Menu = m(
    &["1 Su~prscpt; 2 Su~bscpt; 3 ~Fine; 4 ~Small; 5 ~Large; 6 ~Vry Large; 7 ~Ext Large: 0"],
    &[A(Attr::Superscript), A(Attr::Subscript), A(Attr::Fine), A(Attr::Small), A(Attr::Large), A(Attr::VeryLarge), A(Attr::ExtraLarge)],
);
static LOOK: Menu = m(
    &["1 ~Bold 2 ~Undln 3 ~Dbl Und 4 ~Italc 5 ~Outln 6 Sh~adw 7 Sm ~Cap 8 ~Redln 9 ~Stkout: 0"],
    &[A(Attr::Bold), A(Attr::Underline), A(Attr::DblUnderline), A(Attr::Italic), A(Attr::Outline), A(Attr::Shadow), A(Attr::SmallCaps), A(Attr::Redline), A(Attr::Strikeout)],
);
static FONT: Menu = m(&["1 ~Size; 2 ~Appearance; 3 ~Normal; 4 Base ~Font; 5 Print ~Color: 0"], &[M(&SIZE), M(&LOOK), No, C("Font"), C("Color")]);

static STYLE: Menu = m(&["1 Style ~On; 2 Style O~ff; 3 Open ~Style: 0"], &[C("Style On"), C("Style Off"), C("Open Style")]);

static DEFS: Menu = m(&["1 ~DefMark; 2 ~EndDef; 3 ~Ref; 4 ~Target: 0"], &[C("Def Mark"), C("End Def"), C("Ref"), C("Target")]);
static SUBDOC: Menu = m(&["1 ~Include Subdoc; 2 ~Start of Subdoc; 3 ~End of Subdoc: 0"], &[C("Subdoc"), C("Subdoc Start"), C("Subdoc End")]);
static MARK: Menu = m(
    &["1 To~C/List; 2 ~EndMark; 3 ~Index; 4 To~A; 5 ~Defs and Refs; 6 ~Subdocs: 0"],
    &[C("Mark"), C("End Mark"), C("Index"), C("ToA"), M(&DEFS), M(&SUBDOC)],
);

static COLUMNS: Menu = m(&["Column: 1 ~On; 2 O~ff; 3 ~Def: 0"], &[C("Col On"), C("Col Off"), C("Col Def")]);
static TABLE: Menu = m(&["Table: 1 Tbl ~Def; 2 Tbl ~Off: 0"], &[C("Tbl Def"), C("Tbl Off")]);
static MATH: Menu = m(
    &["Math: 1 ~On; 2 O~ff; 3 ~Def; 4 +; 5 =; 6 *; 7 t; 8 T; 9 !; A N: 0"],
    &[C("Math On"), C("Math Off"), C("Math Def"), C("Math +"), C("Math ="), C("Math *"), C("Math t"), C("Math T"), C("Math !"), C("Math N")],
);
static COLTAB: Menu = m(&["1 ~Columns; 2 ~Tables; 3 ~Math: 0"], &[M(&COLUMNS), M(&TABLE), M(&MATH)]);

static FOOT: Menu = m(&["1 ~Note; 2 Number ~Code; 3 New N~umber; 4 ~Options: 0"], &[C("Footnote"), C("Note Num"), C("New Ftn Num"), C("Ftn Opt")]);
static END: Menu = m(&["1 ~Note; 2 Number ~Code; 3 New N~umber; 4 ~Options: 0"], &[C("Endnote"), C("Note Num"), C("New End Num"), C("End Opt")]);
static NOTE: Menu = m(&["1 ~Footnote; 2 ~Endnote; 3 Endnote ~Placement: 0"], &[M(&FOOT), M(&END), C("Endnote Placement")]);

static FIG: Menu = m(&["1 ~Figure; 2 ~New Figure Number; 3 Figure ~Options; 4 ~Box Number: 0"], &[C("Fig Box"), C("New Fig Num"), C("Fig Opt"), C("Box Num")]);
static TBOX: Menu = m(&["1 ~Table Box; 2 ~New Table Box Number; 3 Table Box ~Options; 4 ~Box Number: 0"], &[C("Tbl Box"), C("New Tbl Num"), C("Tbl Opt"), C("Box Num")]);
static TEXT: Menu = m(&["1 ~Text Box; 2 ~New Text Box Number; 3 Text Box ~Options; 4 ~Box Number: 0"], &[C("Text Box"), C("New Txt Num"), C("Txt Opt"), C("Box Num")]);
static USER: Menu = m(&["1 ~User-defined Box; 2 ~New Usr Box Number; 3 Usr Box ~Options; 4 ~Box Number: 0"], &[C("Usr Box"), C("New Usr Num"), C("Usr Opt"), C("Box Num")]);
static RULE: Menu = m(&["Line: 1 ~Horizontal; 2 ~Vertical: 0"], &[C("HLine"), C("VLine")]);
static EQU: Menu = m(&["1 ~Equation Box; 2 ~New Equation Number; 3 Equation ~Options; 4 ~Box Number: 0"], &[C("Equ Box"), C("New Equ Num"), C("Equ Opt"), C("Box Num")]);
static GRAPHICS: Menu = m(
    &["1 ~Figure; 2 ~Table Box; 3 Text ~Box; 4 ~User Box; 5 ~Line; 6 ~Equation: 0"],
    &[M(&FIG), M(&TBOX), M(&TEXT), M(&USER), M(&RULE), M(&EQU)],
);

static DATE: Menu = m(
    &["1 Date ~Code; 2 ~Para Num; 3 Para Num ~Definition; 4 ~Outline On; 5 Outline O~ff: 0"],
    &[C("Date"), C("Par Num"), C("Par Num Def"), C("Outline On"), C("Outline Off")],
);
static TEXTIO: Menu = m(&["1 ~Comment; 2 Spreadsheet ~Link; 3 Spreadsheet Link ~End: 0"], &[C("Comment"), C("Link"), C("Link End")]);
// (6 More: 5.1 has its list of all merge codes there; here any merge code)
static MERGE: Menu = m(
    &["1 ~Field; 2 ~End Record; 3 ~Input; 4 ~Page Off; 5 ~Next Record; 6 ~More: 0"],
    &[C("Mrg:FIELD"), C("Mrg:END RECORD"), C("Mrg:INPUT"), C("Mrg:PAGE OFF"), C("Mrg:NEXT RECORD"), C("Mrg")],
);

/// The menu `f` opens at a search prompt.
pub fn menu(f: Func) -> Option<&'static Menu> {
    Some(match f {
        Func::Format => &FORMAT,
        Func::Font => &FONT,
        Func::Style => &STYLE,
        Func::MarkText => &MARK,
        Func::ColumnsTable => &COLTAB,
        Func::Footnote => &NOTE,
        Func::Graphics => &GRAPHICS,
        Func::DateOutline => &DATE,
        Func::TextInOut => &TEXTIO,
        Func::MergeCodes => &MERGE,
        _ => return None,
    })
}

/// The codes only these menus know (`search62::NAMES` has the others).
pub const NAMES: &[&str] = &[
    "/", "Adv", "Note Num", "New Fig Num", "New Tbl Num", "New Txt Num", "New Usr Num", "New Equ Num", "Txt Opt", "Subdoc Start", "Subdoc End", "Math +", "Math =", "Math *", "Math t", "Math T", "Math !", "Math N",
];

impl Menu {
    fn keys(&self) -> impl Iterator<Item = char> {
        "123456789A".chars().take(self.go.len())
    }
    /// The choice the key `c` takes: its number, or its letter.
    pub fn pick(&self, c: char) -> Option<Go> {
        let up = c.to_ascii_uppercase();
        let at = self.keys().position(|k| k == up).or_else(|| {
            // (the choices up to this letter: those whose number was passed)
            let all: String = self.lines.concat();
            let v: Vec<char> = all.chars().collect();
            let hit = (1..v.len()).find(|&k| v[k - 1] == '~' && v[k].to_ascii_uppercase() == up)?;
            let plain = &v[..hit];
            self.keys().enumerate().filter(|(_, key)| (0..plain.len().saturating_sub(1)).any(|k| plain[k] == *key && plain[k + 1] == ' ')).map(|(n, _)| n).last()
        })?;
        self.go.get(at).copied()
    }
    pub fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (st, hi) = (wp.theme.normal, wp.theme.bold);
        let n = self.lines.len().min(g.rows);
        for (k, l) in self.lines.iter().rev().take(n).rev().enumerate() {
            let row = g.rows - n + k;
            g.fill_row(row, 0, g.cols, ' ', st);
            let end = g.text_menu(0, row, l, st, hi);
            if k + 1 == n {
                g.cursor = Some((end.saturating_sub(1).min(g.cols - 1), row));
            }
        }
    }
}
