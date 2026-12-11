//! Table settings that came with 6.x (and the cell attributes and row
//! height of 5.1): text attributes of cells and columns, decimal
//! alignment, fixed column width, row height, single-line rows, row
//! margins, and lines and fills with colours.
//!
//! They live in one code, `Code::TblX`, among the codes at the start of a
//! cell: `Cell` for that cell, `Col` for the cell's column (the first one
//! found in the column counts), `Row` for the cell's row (the first one
//! found in the row counts), `Look` for the lines and the fill of the cell.

use super::*;
use crate::linefill::{Fill, Pen};

/// A cell: its text attributes (`None`: those of its column) and whether
/// its numbers are aligned on the decimal point (`None`: as the column).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct CellX {
    pub attrs: Option<u32>,
    pub dec: Option<bool>,
}

/// Where the decimal point of a decimal aligned cell stands: so many
/// digits, or a distance (WPU), from the right edge of the cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecPos {
    Digits(u8),
    Dist(i32),
}

impl Default for DecPos {
    fn default() -> Self {
        DecPos::Digits(2)
    }
}

/// A column.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ColX {
    /// Text attributes of every cell that has none of its own (bits of `Attr`).
    pub attrs: u32,
    /// Decimal aligned.
    pub dec: bool,
    pub pos: DecPos,
    /// The column keeps its width when other columns are sized.
    pub fixed: bool,
    /// The justification set for the column (Format, Column): its cells
    /// carry it as codes of their own; the cells that have another one
    /// keep theirs when it changes.  `None`: none set.
    pub just: Option<Justify>,
}

/// A row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct RowX {
    /// Fixed height of the row (WPU); `None`: as high as its text.
    pub height: Option<i32>,
    /// One line of text only.
    pub single: bool,
    /// Margins above and below the text; `None`: those of the table.
    pub mar: Option<[i32; 2]>,
}

/// Lines (left, right, top, bottom) and fill of a cell, with colours and
/// the line and fill styles `LineStyle` and the grey shading do not have.
/// A side that is set here counts before the `[Cell Lines]` code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct LookX {
    pub pens: [Option<Pen>; 4],
    pub fill: Option<Fill>,
}

/// The whole table (6.x: Table Lines, Entire Table): the default line of
/// the lines inside, the border around the table (its four sides; kept
/// in the list of linefill.rs) and the fill behind every cell that has
/// none of its own.  The code stands in any one cell (the first found
/// counts).  See tbllook.rs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct TableX {
    pub line: Option<Pen>,
    pub border: Option<&'static crate::linefill::Deco>,
    pub fill: Option<Fill>,
}

impl TableX {
    /// The pen the table gives a line that has no `[Cell Look]` pen: on
    /// the outside of the table (`outer`: 0 left, 1 right, 2 top,
    /// 3 bottom) the border's, inside the default line.  A line style
    /// set in `[Cell Lines]` (`explicit`) counts before it, unless it is
    /// just the nearest of the seven styles to this pen.
    pub fn pen(&self, outer: Option<usize>, explicit: Option<LineStyle>) -> Option<Pen> {
        let p = match outer {
            Some(k) => self.border.map(|d| d.sides[k.min(3)]),
            None => self.line,
        }?;
        (explicit.is_none() || explicit == Some(p.to_line(&[]))).then_some(p)
    }
    /// The line style of such a line, for the room it takes.
    pub fn style(&self, outer: Option<usize>) -> Option<LineStyle> {
        self.pen(outer, None).map(|p| p.to_line(&[]))
    }
    /// The fill of the cells that have none of their own.
    pub fn fill(&self) -> Option<Fill> {
        self.fill.or(self.border.map(|d| d.fill)).filter(|f| !f.is_none())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TblX {
    Cell(CellX),
    Col(ColX),
    Row(RowX),
    Look(LookX),
    Table(TableX),
}

/// The attributes a cell or column can have: appearance, then size.
pub const APPEARANCE: [Attr; 9] = [Attr::Bold, Attr::Underline, Attr::DblUnderline, Attr::Italic, Attr::Outline, Attr::Shadow, Attr::SmallCaps, Attr::Redline, Attr::Strikeout];
pub const SIZES: [Attr; 7] = [Attr::Superscript, Attr::Subscript, Attr::Fine, Attr::Small, Attr::Large, Attr::VeryLarge, Attr::ExtraLarge];
pub const APPEARANCE_NAMES: [&str; 9] = ["Bold", "Underline", "Dbl Underline", "Italic", "Outline", "Shadow", "Small Caps", "Redline", "Strikeout"];
pub const SIZE_NAMES: [&str; 7] = ["Superscript", "Subscript", "Fine", "Small", "Large", "Very Large", "Extra Large"];

pub fn size_mask() -> u32 {
    SIZES.iter().fold(0, |m, a| m | a.bit())
}

/// The names of a set of attributes, in a few words.
pub fn attr_names(bits: u32) -> String {
    let v: Vec<&str> = APPEARANCE.iter().zip(APPEARANCE_NAMES).chain(SIZES.iter().zip(SIZE_NAMES)).filter(|(a, _)| bits & a.bit() != 0).map(|(_, n)| n).collect();
    if v.is_empty() { "Normal".into() } else { v.join(", ") }
}

fn rgb_text(c: crate::linefill::Rgb3) -> String {
    format!("{:02X}{:02X}{:02X}", c.0, c.1, c.2)
}

/// A line in a few words (`Double`, `Single FF0000`).
pub fn pen_text(p: Pen) -> String {
    let name = crate::linefill::PEN_NAMES.get(p.style as usize).map_or_else(|| format!("Style {}", p.style.saturating_sub(crate::linefill::USER) as usize + 1), |s| s.to_string());
    match p.color {
        Some(c) => format!("{name} {}", rgb_text(c)),
        None => name,
    }
}

/// A fill in a few words (`20%`, `Crosshatch FF0000 on FFFF00`).
pub fn fill_text(f: Fill) -> String {
    use crate::linefill::FillKind;
    let mut s = match f.kind {
        FillKind::None => "None".to_string(),
        FillKind::Shade => format!("{}%", f.pct),
        FillKind::Pattern(n) => crate::linefill::PATTERN_NAMES.get(n as usize).copied().unwrap_or("Pattern").to_string(),
        FillKind::Linear => "Gradient".into(),
        FillKind::Radial => "Radial Gradient".into(),
        FillKind::Rect => "Rectangular Gradient".into(),
    };
    if let Some(c) = f.fg {
        s.push_str(&format!(" {}", rgb_text(c)));
    }
    if let Some(c) = f.bg {
        s.push_str(&format!(" on {}", rgb_text(c)));
    }
    s
}

/// The code as Reveal Codes shows it.
pub fn reveal(x: &TblX) -> String {
    match x {
        TblX::Cell(c) => {
            let mut parts = vec![];
            if let Some(a) = c.attrs {
                parts.push(attr_names(a));
            }
            match c.dec {
                Some(true) => parts.push("Dec Align".into()),
                Some(false) => parts.push("No Dec Align".into()),
                None => {}
            }
            format!("[Cell Attr:{}]", parts.join(";"))
        }
        TblX::Col(c) => {
            let mut parts = vec![];
            if c.attrs != 0 {
                parts.push(attr_names(c.attrs));
            }
            if c.dec {
                parts.push("Dec Align".into());
            }
            match c.pos {
                DecPos::Digits(2) => {}
                DecPos::Digits(n) => parts.push(format!("Digits {n}")),
                DecPos::Dist(d) => parts.push(format!("Dec {}", fmt_inches(d))),
            }
            if c.fixed {
                parts.push("Fixed Width".into());
            }
            if let Some(j) = c.just {
                parts.push(crate::tables::tblx::just_name(j).into());
            }
            format!("[Col Fmt:{}]", parts.join(";"))
        }
        TblX::Row(r) => {
            let mut parts = vec![];
            if let Some(h) = r.height {
                parts.push(format!("Hgt {}", fmt_inches(h)));
            }
            if r.single {
                parts.push("Single Line".into());
            }
            if let Some(m) = r.mar {
                parts.push(format!("Margins {},{}", fmt_inches(m[0]), fmt_inches(m[1])));
            }
            format!("[Row Fmt:{}]", parts.join(";"))
        }
        TblX::Look(l) => {
            let mut parts = vec![];
            for (k, side) in CellFmt::SIDES.iter().enumerate() {
                if let Some(p) = l.pens[k] {
                    parts.push(format!("{side} {}", pen_text(p)));
                }
            }
            if let Some(f) = l.fill {
                parts.push(format!("Fill {}", fill_text(f)));
            }
            format!("[Cell Look:{}]", parts.join(";"))
        }
        TblX::Table(t) => {
            let mut parts = vec![];
            if let Some(p) = t.line {
                parts.push(format!("Line {}", pen_text(p)));
            }
            if let Some(d) = t.border {
                parts.push(format!("Border {}", crate::linefill::deco_text(&crate::linefill::Deco { fill: Fill::default(), ..*d })));
            }
            if let Some(f) = t.fill {
                parts.push(format!("Fill {}", fill_text(f)));
            }
            format!("[Tbl Look:{}]", parts.join(";"))
        }
    }
}

// ------------------------------------------------------------ the stream

fn rgb_str(c: Option<crate::linefill::Rgb3>) -> String {
    c.map_or_else(|| "-".into(), rgb_text)
}

fn str_rgb(s: &str) -> Option<crate::linefill::Rgb3> {
    let n = u32::from_str_radix(s, 16).ok().filter(|_| s.len() == 6)?;
    Some(((n >> 16) as u8, (n >> 8) as u8, n as u8))
}

/// `TblX|C|…`, `TblX|O|…`, `TblX|R|…`, `TblX|L|…` — a field that is not
/// set is `-`.
pub fn to_stream(x: &TblX) -> String {
    let opt = |v: Option<i64>| v.map_or_else(|| "-".to_string(), |v| v.to_string());
    match x {
        TblX::Cell(c) => format!("TblX|C|{}|{}", opt(c.attrs.map(i64::from)), opt(c.dec.map(i64::from))),
        TblX::Col(c) => {
            let (k, n) = match c.pos {
                DecPos::Digits(n) => ('D', n as i32),
                DecPos::Dist(d) => ('S', d),
            };
            // (the justification only when one is set: older streams stay as they were)
            let j = c.just.map_or(String::new(), |j| format!("|{}", JUST_ORDER.iter().position(|x| *x == j).unwrap_or(0)));
            format!("TblX|O|{}|{}|{k}|{n}|{}{j}", c.attrs, c.dec as u8, c.fixed as u8)
        }
        TblX::Row(r) => format!("TblX|R|{}|{}|{}|{}", opt(r.height.map(i64::from)), r.single as u8, opt(r.mar.map(|m| m[0] as i64)), opt(r.mar.map(|m| m[1] as i64))),
        TblX::Look(l) => {
            let mut s = String::from("TblX|L");
            for p in l.pens {
                match p {
                    Some(p) => s.push_str(&format!("|{}.{}", p.style, rgb_str(p.color))),
                    None => s.push_str("|-"),
                }
            }
            match l.fill {
                Some(f) => {
                    use crate::linefill::FillKind;
                    let (k, n) = match f.kind {
                        FillKind::None => ('N', 0),
                        FillKind::Shade => ('S', 0),
                        FillKind::Pattern(n) => ('P', n),
                        FillKind::Linear => ('L', 0),
                        FillKind::Radial => ('R', 0),
                        FillKind::Rect => ('Q', 0),
                    };
                    s.push_str(&format!("|{k}.{n}.{}.{}.{}.{}", f.pct, rgb_str(f.fg), rgb_str(f.bg), f.angle));
                }
                None => s.push_str("|-"),
            }
            s
        }
        TblX::Table(t) => format!("TblX|T|{}|{}|{}", t.line.map_or("-".into(), crate::linefill::pen_to_str), t.border.map_or("-".into(), crate::linefill::deco_to_str), t.fill.map_or("-".into(), crate::linefill::fill_to_str)),
    }
}

/// The justifications a column can have, in the order of the stream.
const JUST_ORDER: [Justify; 5] = [Justify::Left, Justify::Full, Justify::Center, Justify::Right, Justify::FullAll];

/// A justification as Reveal Codes names it in `[Col Fmt]`.
pub fn just_name(j: Justify) -> &'static str {
    match j {
        Justify::Left => "Left",
        Justify::Full => "Full",
        Justify::Center => "Center",
        Justify::Right => "Right",
        Justify::FullAll => "Full, All Lines",
    }
}

/// The fields behind `TblX|` (`parts[0]` is the letter).
pub fn from_stream(parts: &[&str]) -> Option<TblX> {
    let p = |i: usize| parts.get(i).copied().unwrap_or("-");
    let num = |i: usize| p(i).parse::<i64>().ok();
    Some(match p(0) {
        "T" => TblX::Table(TableX { line: crate::linefill::pen_from_str(p(1)), border: crate::linefill::deco_from_str(p(2)).map(crate::linefill::intern), fill: crate::linefill::fill_from_str(p(3)) }),
        "C" => TblX::Cell(CellX { attrs: num(1).map(|n| n as u32), dec: num(2).map(|n| n != 0) }),
        "O" => TblX::Col(ColX {
            attrs: num(1).unwrap_or(0) as u32,
            dec: num(2) == Some(1),
            pos: if p(3) == "S" { DecPos::Dist(num(4).unwrap_or(0) as i32) } else { DecPos::Digits(num(4).unwrap_or(2).clamp(0, 15) as u8) },
            fixed: num(5) == Some(1),
            just: num(6).and_then(|k| usize::try_from(k).ok()).and_then(|k| JUST_ORDER.get(k).copied()),
        }),
        "R" => TblX::Row(RowX { height: num(1).map(|n| n as i32), single: num(2) == Some(1), mar: num(3).zip(num(4)).map(|(a, b)| [a as i32, b as i32]) }),
        "L" => {
            let mut l = LookX::default();
            for k in 0..4 {
                if let Some((st, col)) = p(k + 1).split_once('.') {
                    l.pens[k] = Some(Pen { style: st.parse().ok()?, color: str_rgb(col) });
                }
            }
            let f: Vec<&str> = p(5).split('.').collect();
            if f.len() >= 6 {
                use crate::linefill::FillKind;
                let n: u8 = f[1].parse().unwrap_or(0);
                let kind = match f[0] {
                    "S" => FillKind::Shade,
                    "P" => FillKind::Pattern(n),
                    "L" => FillKind::Linear,
                    "R" => FillKind::Radial,
                    "Q" => FillKind::Rect,
                    _ => FillKind::None,
                };
                l.fill = Some(Fill { kind, pct: f[2].parse().unwrap_or(0), fg: str_rgb(f[3]), bg: str_rgb(f[4]), angle: f[5].parse().unwrap_or(0) });
            }
            TblX::Look(l)
        }
        _ => return None,
    })
}

// ------------------------------------------------------- reading a table

/// Everything `Code::TblX` says about one table.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Info {
    pub cols: Vec<ColX>,
    pub rows: Vec<RowX>,
    pub cells: Vec<Vec<CellX>>,
    pub looks: Vec<Vec<LookX>>,
    /// Nothing is set anywhere.
    pub plain: bool,
    /// Default line, border and fill of the whole table.
    pub table: TableX,
}

impl Info {
    pub fn of(els: &[El], t: &Table) -> Info {
        let mut n = Info { cols: vec![ColX::default(); t.cols.len()], rows: vec![RowX::default(); t.rows.len()], cells: vec![], looks: vec![], plain: true, table: TableX::default() };
        if !els[t.def..t.off.min(els.len())].iter().any(|e| matches!(e, El::Code(Code::TblX(_)))) {
            n.cells = t.rows.iter().map(|r| vec![CellX::default(); r.len()]).collect();
            n.looks = t.rows.iter().map(|r| vec![LookX::default(); r.len()]).collect();
            return n;
        }
        n.plain = false;
        let (mut col_set, mut row_set) = (vec![false; t.cols.len()], vec![false; t.rows.len()]);
        let mut table_set = false;
        for r in 0..t.rows.len() {
            n.cells.push(vec![CellX::default(); t.rows[r].len()]);
            n.looks.push(vec![LookX::default(); t.rows[r].len()]);
            for c in 0..t.rows[r].len() {
                let (a, b) = t.cell_range(els, r, c);
                for e in &els[a..b] {
                    match e {
                        El::Code(Code::TblX(TblX::Cell(x))) => n.cells[r][c] = *x,
                        El::Code(Code::TblX(TblX::Look(x))) => n.looks[r][c] = *x,
                        El::Code(Code::TblX(TblX::Table(x))) if !table_set => (n.table, table_set) = (*x, true),
                        El::Code(Code::TblX(TblX::Col(x))) if c < col_set.len() && !col_set[c] => (n.cols[c], col_set[c]) = (*x, true),
                        El::Code(Code::TblX(TblX::Row(x))) if !row_set[r] => (n.rows[r], row_set[r]) = (*x, true),
                        _ => {}
                    }
                }
            }
        }
        n
    }
    pub fn col(&self, c: usize) -> ColX {
        self.cols.get(c).copied().unwrap_or_default()
    }
    pub fn row(&self, r: usize) -> RowX {
        self.rows.get(r).copied().unwrap_or_default()
    }
    pub fn cell(&self, r: usize, c: usize) -> CellX {
        self.cells.get(r).and_then(|row| row.get(c)).copied().unwrap_or_default()
    }
    pub fn look(&self, r: usize, c: usize) -> LookX {
        self.looks.get(r).and_then(|row| row.get(c)).copied().unwrap_or_default()
    }
    /// The text attributes that count in cell (r, c).
    pub fn attrs(&self, r: usize, c: usize) -> u32 {
        self.cell(r, c).attrs.unwrap_or(self.col(c).attrs)
    }
    /// Is cell (r, c) decimal aligned, and where is its decimal point?
    pub fn dec(&self, r: usize, c: usize) -> Option<DecPos> {
        let col = self.col(c);
        self.cell(r, c).dec.unwrap_or(col.dec).then_some(col.pos)
    }
}

/// The `Info` of the table around the cursor, and the cursor's cell.
pub fn cur_info(wp: &Wp) -> Option<(Info, usize, usize)> {
    let e = wp.ed_ref();
    let t = table_at(&e.doc.els, e.cursor)?;
    let (r, c) = t.locate(e.cursor)?;
    Some((Info::of(&e.doc.els, &t), r, c))
}

// ------------------------------------------------------- writing a table

fn same_kind(a: &TblX, b: &TblX) -> bool {
    std::mem::discriminant(a) == std::mem::discriminant(b)
}

/// Take the code of the kind of `like` out of cell (r, c) and, with
/// `put`, write `like` at the start of the cell (behind its `[Join]`).
fn put(els: &mut Vec<El>, t: &Table, r: usize, c: usize, like: TblX, put: bool) {
    let (a, b) = t.cell_range(els, r, c);
    for k in (a..b).rev() {
        if matches!(&els[k], El::Code(Code::TblX(x)) if same_kind(x, &like)) {
            els.remove(k);
        }
    }
    if put {
        let at = t.join_of(els, r, c).map_or(a, |j| j.0 + 1);
        els.insert(at, El::Code(Code::TblX(like)));
    }
}

/// Apply changes to the table whose `[Tbl Def]` is at `def`: every list
/// names cells, columns or rows and what they get.  A value that is the
/// default is not stored.
pub fn write(els: &mut Vec<El>, def: usize, cells: &[((usize, usize), CellX)], cols: &[(usize, ColX)], rows: &[(usize, RowX)], looks: &[((usize, usize), LookX)]) {
    let Some(t) = parse(els, def) else { return };
    // from the last cell backwards: the cells before keep their place
    for r in (0..t.rows.len()).rev() {
        for c in (0..t.rows[r].len()).rev() {
            if let Some((_, x)) = looks.iter().rev().find(|(rc, _)| *rc == (r, c)) {
                put(els, &t, r, c, TblX::Look(*x), *x != LookX::default());
            }
            if let Some((_, x)) = cells.iter().rev().find(|(rc, _)| *rc == (r, c)) {
                put(els, &t, r, c, TblX::Cell(*x), *x != CellX::default());
            }
            if let Some((_, x)) = rows.iter().rev().find(|(rr, _)| *rr == r) {
                put(els, &t, r, c, TblX::Row(*x), c == 0 && *x != RowX::default());
            }
            if let Some((_, x)) = cols.iter().rev().find(|(cc, _)| *cc == c) {
                put(els, &t, r, c, TblX::Col(*x), r == 0 && *x != ColX::default());
            }
        }
    }
}

/// Before rows `rows` or columns `cols` are deleted (or the rows are put
/// in another order): the settings of columns and rows are written again
/// into the first row and column that stay.
pub fn keep(els: &mut Vec<El>, def: usize, rows: std::ops::Range<usize>, cols: std::ops::Range<usize>) {
    let Some(t) = parse(els, def) else { return };
    let n = Info::of(els, &t);
    if n.plain {
        return;
    }
    let Some(r0) = (0..t.rows.len()).find(|r| !rows.contains(r)) else { return };
    let Some(c0) = (0..t.cols.len()).find(|c| !cols.contains(c)) else { return };
    for r in (0..t.rows.len()).rev() {
        for c in (0..t.rows[r].len()).rev() {
            // (the code of the whole table goes to the first cell that stays)
            put(els, &t, r, c, TblX::Table(n.table), r == r0 && c == c0 && n.table != TableX::default());
            put(els, &t, r, c, TblX::Row(n.row(r)), c == c0 && !rows.contains(&r) && n.row(r) != RowX::default());
            put(els, &t, r, c, TblX::Col(n.col(c)), r == r0 && !cols.contains(&c) && n.col(c) != ColX::default());
        }
    }
}

/// Change settings of the table around the cursor in one undo step.
/// `f` gets what is set now and the cursor's cell and fills the lists of
/// `write`.
#[allow(clippy::type_complexity)]
pub fn change(wp: &mut Wp, f: impl FnOnce(&Info, &Table, usize, usize) -> (Vec<((usize, usize), CellX)>, Vec<(usize, ColX)>, Vec<(usize, RowX)>, Vec<((usize, usize), LookX)>)) {
    TableEdit::with_table(wp, |e, t, r, c| {
        let info = Info::of(&e.doc.els, &t);
        let (cells, cols, rows, looks) = f(&info, &t, r, c);
        let mut els = e.doc.els.clone();
        write(&mut els, t.def, &cells, &cols, &rows, &looks);
        if els == e.doc.els {
            return;
        }
        e.snapshot();
        e.doc.els = els;
        e.modified = true;
        e.relayout();
        if let Some(t) = parse(&e.doc.els, t.def) {
            goto_cell(e, &t, r, c);
        }
    });
    wp.after_edit();
}

/// The text attributes of the cells (with Block on: from `from` to the
/// cursor): `f` changes the set that counts in each; `None` = those of
/// the column again (Reset).
pub fn cell_attrs(wp: &mut Wp, from: Option<(usize, usize)>, f: impl Fn(u32) -> Option<u32>) {
    change(wp, |info, t, r, c| {
        let cells = cells_of(t, from, r, c).into_iter().map(|(rr, cc)| ((rr, cc), CellX { attrs: f(info.attrs(rr, cc)), ..info.cell(rr, cc) })).collect();
        (cells, vec![], vec![], vec![])
    });
}

/// The text attributes of the cells as 5.1 sets them (Table Edit,
/// 2 Format, 1 Cell, 2 Attributes): `f` changes the cell's own set,
/// which starts empty (Normal) and not from the attributes of its
/// column.  (Checked on the real 5.1: a cell of an italic column given
/// Underline is underlined only, "Cell: Top;Left;Und".)
pub fn cell_attrs51(wp: &mut Wp, from: Option<(usize, usize)>, f: impl Fn(u32) -> u32) {
    change(wp, |info, t, r, c| {
        let cells = cells_of(t, from, r, c).into_iter().map(|(rr, cc)| ((rr, cc), CellX { attrs: Some(f(info.cell(rr, cc).attrs.unwrap_or(0))), ..info.cell(rr, cc) })).collect();
        (cells, vec![], vec![], vec![])
    });
}

/// The text attributes of the column of the cursor (with Block on: of
/// the columns of the block).  The cells that use the column's
/// attributes take them; a cell that has its own (set with Cell, also
/// Normal) keeps them until Reset (5.1) or Use Column (6.2): so the real
/// 5.1 and 6.2 both do it.
pub fn col_attrs(wp: &mut Wp, from: Option<(usize, usize)>, f: impl Fn(u32) -> u32) {
    change(wp, |info, _, _, c| {
        let (c0, c1) = from.map_or((c, c), |b| (b.1.min(c), b.1.max(c)));
        let cols = (c0..=c1).map(|cc| (cc, ColX { attrs: f(info.col(cc).attrs), ..info.col(cc) })).collect();
        (vec![], cols, vec![], vec![])
    });
}

/// The attributes every column of the table has (6.2's Table Format).
pub fn table_attrs_of(info: &Info) -> u32 {
    info.cols.iter().fold(u32::MAX, |m, x| m & x.attrs) & if info.cols.is_empty() { 0 } else { u32::MAX }
}

/// Change the settings of every column of the table (6.2's Table Format).
pub fn table_cols(wp: &mut Wp, f: impl Fn(&mut ColX)) {
    change(wp, |info, t, _, _| {
        let cols = (0..t.cols.len())
            .map(|cc| {
                let mut x = info.col(cc);
                f(&mut x);
                (cc, x)
            })
            .collect();
        (vec![], cols, vec![], vec![])
    });
}

/// Change the settings of the column of the cursor (with Block on: of
/// the columns of the block).
pub fn change_cols(wp: &mut Wp, from: Option<(usize, usize)>, f: impl Fn(&mut ColX)) {
    change(wp, |info, _, _, c| {
        let (c0, c1) = from.map_or((c, c), |b| (b.1.min(c), b.1.max(c)));
        let cols = (c0..=c1)
            .map(|cc| {
                let mut x = info.col(cc);
                f(&mut x);
                (cc, x)
            })
            .collect();
        (vec![], cols, vec![], vec![])
    });
}

/// Change the settings of the row of the cursor (with Block on: of the
/// rows of the block).
pub fn change_rows(wp: &mut Wp, from: Option<(usize, usize)>, f: impl Fn(&mut RowX)) {
    change(wp, |info, _, r, _| {
        let (r0, r1) = from.map_or((r, r), |b| (b.0.min(r), b.0.max(r)));
        let rows = (r0..=r1)
            .map(|rr| {
                let mut x = info.row(rr);
                f(&mut x);
                (rr, x)
            })
            .collect();
        (vec![], vec![], rows, vec![])
    });
}

/// Decimal alignment of the cells on or off (`None`: as the column).
pub fn cell_dec(wp: &mut Wp, from: Option<(usize, usize)>, dec: Option<bool>) {
    change(wp, |info, t, r, c| {
        let cells = cells_of(t, from, r, c).into_iter().map(|(rr, cc)| ((rr, cc), CellX { dec, ..info.cell(rr, cc) })).collect();
        (cells, vec![], vec![], vec![])
    });
}

/// Decimal alignment of the column on or off; its cells follow.
pub fn col_dec(wp: &mut Wp, from: Option<(usize, usize)>, dec: bool) {
    change(wp, |info, t, _, c| {
        let (c0, c1) = from.map_or((c, c), |b| (b.1.min(c), b.1.max(c)));
        let cols = (c0..=c1).map(|cc| (cc, ColX { dec, ..info.col(cc) })).collect();
        let mut cells = vec![];
        for rr in 0..t.rows.len() {
            for cc in c0..=c1.min(t.rows[rr].len().saturating_sub(1)) {
                if info.cell(rr, cc).dec.is_some() {
                    cells.push(((rr, cc), CellX { dec: None, ..info.cell(rr, cc) }));
                }
            }
        }
        (cells, cols, vec![], vec![])
    });
}

/// Column widths after column `c` got the width `w`.  A table that
/// would get wider than `room` (the width of the text) and than it was
/// takes what is too much from the columns to the right of `c`, the last
/// one first; a column of fixed width keeps its width.
pub fn sized(cols: &[i32], info: &Info, c: usize, w: i32, room: i32) -> Vec<i32> {
    let mut v = cols.to_vec();
    v[c] = w.max(240);
    let mut over = v.iter().sum::<i32>() - room.max(cols.iter().sum());
    for k in (c + 1..v.len()).rev() {
        if over <= 0 {
            break;
        }
        if !info.col(k).fixed {
            let take = over.min(v[k] - 240).max(0);
            v[k] -= take;
            over -= take;
        }
    }
    v
}

/// Set the width of the column of the cursor (Ctrl-Arrows, Width, Size
/// Column to Fit): `f` gets the width it has.
pub fn set_width(wp: &mut Wp, f: impl FnOnce(&Editor, &Table, usize) -> i32) {
    TableEdit::with_table(wp, |e, t, _, c| {
        let fs = e.format_state_at(t.def);
        let room = e.doc.init.page_width - fs.left - fs.right;
        let cols = sized(&t.cols, &Info::of(&e.doc.els, &t), c, f(e, &t, c), room);
        if cols != t.cols {
            set_cols(e, &t, cols);
        }
    });
    wp.after_edit();
}

/// Set the width `w` of the column of the cursor, with Block on of every
/// column of the block (one after the other, from the left).
pub fn set_widths(wp: &mut Wp, from: Option<(usize, usize)>, w: i32) {
    TableEdit::with_table(wp, |e, t, _, c| {
        let fs = e.format_state_at(t.def);
        let room = e.doc.init.page_width - fs.left - fs.right;
        let info = Info::of(&e.doc.els, &t);
        let (c0, c1) = from.map_or((c, c), |b| (b.1.min(c), b.1.max(c)));
        let mut cols = t.cols.clone();
        for cc in c0..=c1.min(cols.len().saturating_sub(1)) {
            cols = sized(&cols, &info, cc, w, room);
        }
        if cols != t.cols {
            set_cols(e, &t, cols);
        }
    });
    wp.after_edit();
}

/// Size Column to Fit: the width the longest line of text in column `c`
/// needs (WPU), with the margins of the cells and the width of the line
/// at their left, which the layout puts in front of the text too.
pub fn fit_width(e: &Editor, t: &Table, c: usize) -> i32 {
    let pad = opt_at(&e.doc.els, t.def).pad;
    // (which of the document's tables this is: its lines as laid out)
    let ti = e.doc.els[..t.def.min(e.doc.els.len())].iter().filter(|el| matches!(el, El::Code(Code::TblDef { .. }))).count();
    let geom = e.layout.tables.get(ti).filter(|g| g.x.len() == t.cols.len() + 1);
    let line = |r: usize| {
        let s = match geom {
            Some(g) => g.style_v(r, c),
            None if c == 0 => crate::doc::LineStyle::Double,
            None => crate::doc::LineStyle::Single,
        };
        crate::layout::line_w(s)
    };
    let mut need = 0;
    for r in 0..t.rows.len() {
        if c >= t.rows[r].len() {
            continue;
        }
        let (a, b) = t.cell_range(&e.doc.els, r, c);
        let (mut widest, mut n) = (0usize, 0usize);
        for el in &e.doc.els[a..b] {
            match el {
                El::Ch(_) | El::Code(Code::HardSpace | Code::HardHyphen) => n += 1,
                El::Code(Code::HRt) => {
                    widest = widest.max(n);
                    n = 0;
                }
                _ => {}
            }
        }
        widest = widest.max(n);
        need = need.max((widest as i32 + 1) * crate::layout::COL_WPU + line(r));
    }
    need + pad[0] + pad[1]
}

// ------------------------------------------------------------ for files

/// For the file formats that know text attributes only: the attributes
/// of cells and columns as `[BOLD]`…`[bold]` around the text of every
/// cell (behind the codes the cell starts with; closed at its end).
/// `None`: no table has any.
pub fn baked(els: &[El]) -> Option<Vec<El>> {
    if !els.iter().any(|e| matches!(e, El::Code(Code::TblX(TblX::Cell(CellX { attrs: Some(_), .. }) | TblX::Col(_))))) {
        return None;
    }
    // (cell start, cell end, attributes), from the last cell backwards
    let mut spots: Vec<(usize, usize, u32)> = vec![];
    for (def, _) in els.iter().enumerate().filter(|(_, e)| matches!(e, El::Code(Code::TblDef { .. }))) {
        let Some(t) = parse(els, def) else { continue };
        let info = Info::of(els, &t);
        if info.plain {
            continue;
        }
        for r in 0..t.rows.len() {
            for c in 0..t.rows[r].len() {
                let bits = info.attrs(r, c);
                if bits != 0 {
                    let (a, b) = t.cell_range(els, r, c);
                    let lead = els[a..b].iter().take_while(|e| matches!(e, El::Code(Code::Join { .. } | Code::CellFmt(_) | Code::TblOpt(_) | Code::NumType { .. } | Code::CellOpt(_) | Code::TblX(_) | Code::NumVal { .. } | Code::TblName { .. } | Code::Formula(_) | Code::Just(_)))).count();
                    spots.push((a + lead, b, bits));
                }
            }
        }
    }
    if spots.is_empty() {
        return None;
    }
    spots.sort_unstable();
    let mut out = els.to_vec();
    for (a, b, bits) in spots.into_iter().rev() {
        let on: Vec<Attr> = Attr::ALL.into_iter().filter(|x| bits & x.bit() != 0).collect();
        out.splice(b..b, on.iter().rev().map(|x| El::Code(Code::AttrOff(*x))));
        out.splice(a..a, on.iter().map(|x| El::Code(Code::AttrOn(*x))));
    }
    Some(out)
}

/// The document as the writers of such formats take it (see `baked`).
pub fn for_export(doc: &Document) -> std::borrow::Cow<'_, Document> {
    match baked(&doc.els) {
        Some(els) => {
            let mut d = doc.clone();
            d.els = els;
            std::borrow::Cow::Owned(d)
        }
        None => std::borrow::Cow::Borrowed(doc),
    }
}

/// The pens (left, right, top, bottom) and the fill every place of the
/// grid of a table shows, where `[Cell Look]` codes set them: a line
/// between two cells is that of the cell behind it first, a joined cell
/// has no lines inside.
/// Set the default line, border and fill of the table whose `[Tbl Def]`
/// is at `def` (all three not set: the code goes).
pub fn write_table(els: &mut Vec<El>, def: usize, x: TableX) {
    let Some(t) = parse(els, def) else { return };
    for r in (0..t.rows.len()).rev() {
        for c in (0..t.rows[r].len()).rev() {
            put(els, &t, r, c, TblX::Table(x), r == 0 && c == 0 && x != TableX::default());
        }
    }
}

pub fn resolved(els: &[El], t: &Table, info: &Info) -> Vec<Vec<LookX>> {
    let slots = t.slots(els);
    let owner = |r: usize, c: usize| match slots.get(r).and_then(|row| row.get(c)) {
        Some(Slot::Covered { r, c }) => Some((*r, *c)),
        Some(_) => Some((r, c)),
        None => None,
    };
    let look = |rc: (usize, usize)| info.look(rc.0, rc.1);
    (0..t.rows.len())
        .map(|r| {
            (0..t.rows[r].len())
                .map(|c| {
                    let Some(o) = owner(r, c) else { return LookX::default() };
                    let left = if c > 0 { owner(r, c - 1) } else { None };
                    let right = owner(r, c + 1);
                    let up = if r > 0 { owner(r - 1, c) } else { None };
                    let down = owner(r + 1, c);
                    let fmt = |rc: (usize, usize)| t.fmt_of(els, rc.0, rc.1).map(|x| x.1).unwrap_or_default();
                    let side = |other: Option<(usize, usize)>, mine: usize, theirs: usize, behind: bool| match other {
                        Some(x) if x == o => None,
                        // (the cell behind the line: this one for left and top, the other for right and bottom)
                        Some(x) if behind => look(o).pens[mine].or(look(x).pens[theirs]).or_else(|| info.table.pen(None, fmt(o).lines[mine].or(fmt(x).lines[theirs]))),
                        Some(x) => look(x).pens[theirs].or(look(o).pens[mine]).or_else(|| info.table.pen(None, fmt(x).lines[theirs].or(fmt(o).lines[mine]))),
                        // (the outside of the table: its border)
                        None => look(o).pens[mine].or_else(|| info.table.pen(Some(mine), fmt(o).lines[mine])),
                    };
                    LookX { pens: [side(left, 0, 1, true), side(right, 1, 0, false), side(up, 2, 3, true), side(down, 3, 2, false)], fill: look(o).fill.or_else(|| info.table.fill().filter(|_| !fmt(o).shade)) }
                })
                .collect()
        })
        .collect()
}
