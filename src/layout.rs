//! Text-mode layout, WordPerfect 5.1 style.
//!
//! Line breaking uses real (printer) font metrics in WPU, while the screen
//! shows one character per cell — exactly like WP 5.1 did.  The screen
//! column of the left margin is `margin / 0.1"`.

use crate::doc::*;

/// Supplies character advance widths in WPU.
pub trait Metrics {
    fn width(&self, font: &FontSpec, size_cpt: u32, ch: char) -> i32;
}

/// Fixed-pitch fallback: 0.6 em (Courier-like).  12pt → 0.1" (10 cpi).
pub struct MonoMetrics;

impl Metrics for MonoMetrics {
    fn width(&self, _font: &FontSpec, size_cpt: u32, ch: char) -> i32 {
        // pt * 1200/72 * 0.6  ==  cpt * 12 * 0.6 / 72 == cpt / 10
        (size_cpt as i32) / 10 * if crate::cjk::is_wide(ch) { 2 } else { 1 }
    }
}

pub const COL_WPU: i32 = 120; // one screen column = 0.1"

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineEnd {
    /// Word-wrapped: `[SRt]`.
    Soft,
    /// `[HRt]`.
    Hard,
    /// `[HPg]`.
    HardPage,
    /// End of document.
    Eof,
    /// Ends because a table code ([Cell], [Row], [Tbl Off]) follows.
    Cell,
}

/// A visual row on the editing screen / page: one or more lines side by
/// side (table cells) or a table border.
#[derive(Clone, Debug)]
pub enum VRow {
    Lines(Vec<usize>),
    /// `row`: the table row that follows this border (0 for the top
    /// border, the number of rows for the bottom one).
    Border { table: usize, kind: BorderKind, row: usize },
    /// An empty row of this height (WPU): text continues below a
    /// graphics box that leaves no room beside it.
    Gap(i32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BorderKind {
    Top,
    Mid,
    Bottom,
}

/// Display rows of the editing screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DRow {
    V(usize),
    Break(PageBreak),
    /// One screen row of the double-line box showing the comment at
    /// element `el` (edit screen only; comments are not printed).
    Comment { el: usize, row: u16 },
}

/// Setup: Display → Comments Display (show comment boxes on the edit screen).
pub static COMMENTS_DISPLAY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

#[derive(Clone, Debug)]
pub struct TableGeom {
    /// Column boundaries (WPU, absolute), ncols + 1 entries.
    pub x: Vec<i32>,
    /// Per row, which lines it has (joined cells have none inside) and
    /// which cells are shaded.
    pub rows: Vec<RowGeom>,
    /// The line above the first row, per column.
    pub top: Vec<LineStyle>,
    /// Spacing between text and lines: left, right, top, bottom.
    pub pad: [i32; 4],
    /// Darkness of shaded cells, % of black.
    pub gray: u8,
    /// Rows repeated at the top of every page the table continues on.
    pub header_rows: usize,
    /// Attributes of cells and columns, row heights and margins (`tblx.rs`).
    pub fx: crate::tables::tblx::Info,
    /// The line above the first row, per column, where it has a colour
    /// or a style of 6.x.
    pub top_pen: Vec<Option<crate::linefill::Pen>>,
}

#[derive(Clone, Debug, Default)]
pub struct RowGeom {
    /// The vertical line at column boundary k beside this row (ncols + 1
    /// entries; `None` = no line).
    pub open: Vec<LineStyle>,
    /// The horizontal line below column c of this row (ncols entries).
    pub below: Vec<LineStyle>,
    /// Column c of this row is (part of) a shaded cell.
    pub shade: Vec<bool>,
    /// Lines that have a colour or a style of 6.x (`tblx::LookX`): beside
    /// this row at boundary k, below column c; `None`: as `open` / `below`.
    pub open_pen: Vec<Option<crate::linefill::Pen>>,
    pub below_pen: Vec<Option<crate::linefill::Pen>>,
    /// The fill of column c of this row when it is not the grey shading.
    pub fill: Vec<Option<crate::linefill::Fill>>,
}

impl TableGeom {
    /// Vertical rule at boundary `k` beside row `r`?  (Rows the table
    /// doesn't know have all rules.)
    pub fn rule_v(&self, r: usize, k: usize) -> bool {
        self.style_v(r, k) != LineStyle::None
    }
    /// Horizontal rule below column `c` of row `r`?
    pub fn rule_h(&self, r: usize, c: usize) -> bool {
        self.style_h(r, c) != LineStyle::None
    }
    /// The line at boundary `k` beside row `r`.
    pub fn style_v(&self, r: usize, k: usize) -> LineStyle {
        let outer = k == 0 || k + 1 == self.x.len();
        self.rows.get(r).and_then(|g| g.open.get(k).copied()).unwrap_or(if outer { LineStyle::Double } else { LineStyle::Single })
    }
    /// The line below column `c` of row `r`.
    pub fn style_h(&self, r: usize, c: usize) -> LineStyle {
        self.rows.get(r).and_then(|g| g.below.get(c).copied()).unwrap_or(LineStyle::Single)
    }
    /// The line of the border in front of row `row` (0 = the top of the
    /// table, the number of rows = its bottom) at column `c`.
    pub fn line_above(&self, row: usize, c: usize) -> LineStyle {
        match row {
            0 => self.top.get(c).copied().unwrap_or(LineStyle::Double),
            _ => self.style_h(row - 1, c),
        }
    }
    /// The pen of the line at boundary `k` beside row `r`, where one is set.
    pub fn pen_v(&self, r: usize, k: usize) -> Option<crate::linefill::Pen> {
        self.rows.get(r).and_then(|g| g.open_pen.get(k).copied()).flatten()
    }
    /// The pen of the border in front of row `row` at column `c`, where one is set.
    pub fn pen_above(&self, row: usize, c: usize) -> Option<crate::linefill::Pen> {
        match row {
            0 => self.top_pen.get(c).copied().flatten(),
            _ => self.rows.get(row - 1).and_then(|g| g.below_pen.get(c).copied()).flatten(),
        }
    }
    /// The fill of column `c` of row `r` when it is not the grey shading.
    pub fn fill_of(&self, r: usize, c: usize) -> Option<crate::linefill::Fill> {
        self.rows.get(r).and_then(|g| g.fill.get(c).copied()).flatten()
    }
    /// Is column `c` of row `r` shaded?
    pub fn shaded(&self, r: usize, c: usize) -> bool {
        self.rows.get(r).and_then(|g| g.shade.get(c).copied()).unwrap_or(false)
    }
    /// Height a border row takes on paper: the line itself (the widest of
    /// it, `line_w`), the bottom spacing of the row above it and the top
    /// spacing of the row below (5.1, measured).
    pub fn border_height(&self, kind: BorderKind, row: usize) -> i32 {
        self.line_h(row) + if kind != BorderKind::Top { self.row_pad(row.saturating_sub(1))[1] } else { 0 } + if kind != BorderKind::Bottom { self.row_pad(row)[0] } else { 0 }
    }
    /// How high the line in front of row `row` is (0 = the top of the
    /// table, the number of rows = its bottom): its widest part.
    pub fn line_h(&self, row: usize) -> i32 {
        (0..self.x.len().saturating_sub(1)).map(|c| line_w(self.line_above(row, c))).max().unwrap_or(0)
    }
    /// What a table that goes on at the top of a page puts in front of
    /// the text of row `row` there: its line again and its top spacing
    /// (5.1, measured: a row cut by the page as well as a row that starts
    /// the page).
    pub fn page_lead(&self, row: usize) -> i32 {
        self.line_h(row) + self.row_pad(row)[0]
    }
    /// The margins above and below the text of row `r`: its own (Row
    /// Format) or those of the table.
    pub fn row_pad(&self, r: usize) -> [i32; 2] {
        self.fx.row(r).mar.unwrap_or([self.pad[2], self.pad[3]])
    }
    /// The room for the text of row `r` of the fixed height `h` (Row
    /// Format): the height is the whole row's, with its line above and the
    /// spacing above and below the text (5.1, measured: it offers 0.307"
    /// for the first row of a new table, and a row of 0.5" puts the text
    /// of the next one 0.5" + its line + its top spacing below the top of
    /// the row, also with a bottom spacing of 0.1"); in the last row the
    /// table's bottom line as well (5.1: a last row of 0.5" ends the table
    /// 0.18" lower than its 0.32" did).  A height below that leaves the
    /// text no room (5.1 then starts the next row that height below the
    /// top of this one, over its text; `paginate_pass` keeps the next
    /// row's text below this one's).
    pub fn text_room(&self, r: usize, h: i32) -> i32 {
        let [top, bottom] = self.row_pad(r);
        (h - self.line_h(r) - top - bottom - self.bottom_line(r)).max(0)
    }
    /// The table's bottom line when `r` is its last row, else 0.
    pub fn bottom_line(&self, r: usize) -> i32 {
        if r + 1 == self.rows.len() { self.line_h(r + 1) } else { 0 }
    }
    /// Where the line is inside its border row (its middle, from the top
    /// of the row).
    pub fn rule_offset(&self, kind: BorderKind, row: usize) -> i32 {
        self.line_h(row) / 2 + if kind != BorderKind::Top { self.row_pad(row.saturating_sub(1))[1] } else { 0 }
    }
}

/// The header rows of a table printed again at the top of a page the
/// table continues on (Table Edit, 4 Header).  The edit screen does not
/// show them; they take room on the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TblRepeat {
    pub table: usize,
    pub page: u32,
    /// Where the repeated rows start on that page.
    pub y: i32,
    /// The visual rows that are repeated (`first_v..=last_v`).
    pub first_v: usize,
    pub last_v: usize,
}

/// The lines of the table starting at `def` (plus the line above its first
/// row), its shaded cells, and how many columns every cell covers (0 =
/// hidden under a joined cell).
///
/// A line between two cells is shared.  Which setting counts:
///  1. the `Left` of the cell on the right / the `Top` of the cell below,
///     if set;
///  2. otherwise the `Right` of the cell on the left / the `Bottom` of
///     the cell above, if set;
///  3. otherwise the default: double on the outside of the table, single
///     inside.
/// (Table Edit always writes a line where rule 1 looks and clears the
/// other side, so there the setting made last counts.)  A joined cell
/// counts as one cell: its own `[Cell Lines]`, no lines inside.
fn table_rules(els: &[El], def: usize, ncols: usize) -> (Vec<RowGeom>, Vec<LineStyle>, Vec<Vec<usize>>, Vec<Option<crate::linefill::Pen>>) {
    use crate::tables::Slot;
    let Some(t) = crate::tables::parse(els, def) else { return (vec![], vec![], vec![], vec![]) };
    let fx = crate::tables::tblx::Info::of(els, &t);
    let look = |(r, c): (usize, usize)| fx.look(r, c);
    // default line, border and fill of the whole table (tbllook.rs)
    let tx = fx.table;
    let side_v = |k: usize| if k == 0 { Some(0) } else if k == ncols { Some(1) } else { None };
    let slots = t.slots(els);
    let owner = |r: usize, c: usize| match slots.get(r).and_then(|row| row.get(c)) {
        Some(Slot::Covered { r, c }) => (*r, *c),
        _ => (r, c),
    };
    let fmts: Vec<Vec<CellFmt>> = (0..t.rows.len()).map(|r| (0..t.rows[r].len()).map(|c| t.fmt_of(els, r, c).map(|x| x.1).unwrap_or_default()).collect()).collect();
    let fmt = |(r, c): (usize, usize)| fmts.get(r).and_then(|row| row.get(c)).copied().unwrap_or_default();
    let nrows = slots.len();
    let mut geom = Vec::with_capacity(nrows);
    let mut spans = Vec::with_capacity(nrows);
    for r in 0..nrows {
        let open = (0..=ncols)
            .map(|k| {
                let left = (k > 0).then(|| owner(r, k - 1));
                let right = (k < ncols).then(|| owner(r, k));
                if left.is_some() && left == right {
                    return LineStyle::None;
                }
                let outer = if k == 0 || k == ncols { LineStyle::Double } else { LineStyle::Single };
                right.and_then(|o| fmt(o).lines[0]).or(left.and_then(|o| fmt(o).lines[1])).unwrap_or(tx.style(side_v(k)).unwrap_or(outer))
            })
            .collect();
        let below = (0..ncols)
            .map(|c| {
                let up = owner(r, c);
                let down = (r + 1 < nrows).then(|| owner(r + 1, c));
                if down == Some(up) {
                    return LineStyle::None;
                }
                let outer = if down.is_none() { LineStyle::Double } else { LineStyle::Single };
                down.and_then(|o| fmt(o).lines[2]).or(fmt(up).lines[3]).unwrap_or(tx.style(down.is_none().then_some(3)).unwrap_or(outer))
            })
            .collect();
        let shade = (0..ncols).map(|c| fmt(owner(r, c)).shade).collect();
        // (the pens stand where the styles stand: the left or top side of
        // the cell behind the line first)
        let (mut open_pen, mut below_pen, mut fill) = (vec![], vec![], vec![]);
        if !fx.plain {
            open_pen = (0..=ncols)
                .map(|k| {
                    let left = (k > 0).then(|| owner(r, k - 1));
                    let right = (k < ncols).then(|| owner(r, k));
                    if left.is_some() && left == right {
                        return None;
                    }
                    right.and_then(|o| look(o).pens[0]).or(left.and_then(|o| look(o).pens[1])).or_else(|| tx.pen(side_v(k), right.and_then(|o| fmt(o).lines[0]).or(left.and_then(|o| fmt(o).lines[1]))))
                })
                .collect();
            below_pen = (0..ncols)
                .map(|c| {
                    let up = owner(r, c);
                    let down = (r + 1 < nrows).then(|| owner(r + 1, c));
                    if down == Some(up) {
                        return None;
                    }
                    down.and_then(|o| look(o).pens[2]).or(look(up).pens[3]).or_else(|| tx.pen(down.is_none().then_some(3), down.and_then(|o| fmt(o).lines[2]).or(fmt(up).lines[3])))
                })
                .collect();
            fill = (0..ncols).map(|c| look(owner(r, c)).fill.or_else(|| tx.fill().filter(|_| !fmt(owner(r, c)).shade))).collect();
        }
        geom.push(RowGeom { open, below, shade, open_pen, below_pen, fill });
        spans.push(
            slots[r]
                .iter()
                .map(|s| match s {
                    Slot::Normal => 1,
                    Slot::Anchor { cols, .. } => *cols,
                    Slot::Covered { .. } => 0,
                })
                .collect(),
        );
    }
    let top = (0..ncols).map(|c| fmt(owner(0, c)).lines[2].unwrap_or(tx.style(Some(2)).unwrap_or(LineStyle::Double))).collect();
    let top_pen = if fx.plain { vec![] } else { (0..ncols).map(|c| look(owner(0, c)).pens[2].or_else(|| tx.pen(Some(2), fmt(owner(0, c)).lines[2]))).collect() };
    (geom, top, spans, top_pen)
}

/// Where the columns of a table stand: its boundaries (WPU from the left
/// paper edge) for the column widths `cols` between the margins
/// `left..right_edge` (Table Options, 3 Position of Table).
fn table_columns(cols: &[i32], pos: TblPos, left: i32, right_edge: i32) -> Vec<i32> {
    let mut widths: Vec<i32> = cols.iter().map(|w| (*w).max(COL_WPU * 2)).collect();
    let total: i32 = widths.iter().sum();
    let avail = right_edge - left;
    if pos == TblPos::Full && total > 0 && avail > 0 && total != avail {
        // every column keeps its share of the width
        let mut used = 0;
        let n = widths.len();
        for (k, w) in widths.iter_mut().enumerate() {
            *w = if k + 1 == n { avail - used } else { (*w as i64 * avail as i64 / total as i64) as i32 }.max(COL_WPU);
            used += *w;
        }
    }
    let total: i32 = widths.iter().sum();
    let x0 = match pos {
        TblPos::Left | TblPos::Full => left,
        TblPos::Right => (right_edge - total).max(left),
        TblPos::Center => (left + (avail - total) / 2).max(left),
        TblPos::Set(x) => x.max(0),
    };
    let mut x = vec![x0];
    for w in widths {
        x.push(x.last().unwrap() + w);
    }
    x
}

/// The room a line of a table takes, across (a line between rows) or
/// beside the text (a line between columns: the text of a cell starts
/// behind the line on its left and its spacing).  Measured on the real
/// 5.1 (Ln and Pos in the cells): single, dashed and dotted 0.013",
/// double 0.04", thick 0.063", extra thick 0.125".
pub fn line_w(s: LineStyle) -> i32 {
    match s {
        LineStyle::None => 0,
        LineStyle::Single | LineStyle::Dashed | LineStyle::Dotted => 16,
        LineStyle::Double => 48,
        LineStyle::Thick => 75,
        LineStyle::ExtraThick => 150,
    }
}

struct TblState {
    id: usize,
    x: Vec<i32>,
    /// rows finished so far (= index of the current row)
    done: usize,
    /// columns covered by every cell (0 = hidden under a joined cell)
    spans: Vec<Vec<usize>>,
    col: Option<usize>,
    row_open: bool,
    row_base: usize,
    row_max: usize,
    cell_lines: usize,
    /// attributes of the cell (Cell and Column Format) that are in `State::attrs`
    cell_bits: u32,
    /// how many lines of text the cells of this row show (0: all)
    limit: usize,
    /// a row of fixed height: the visual rows it takes
    fixed: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageBreak {
    Soft,
    Hard,
}

#[derive(Clone, Debug)]
pub struct LCell {
    pub col: i32,
    pub ch: char,
    pub attrs: AttrSet,
    pub el: usize,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub start: usize,
    pub end: usize,
    pub term: LineEnd,
    pub cells: Vec<LCell>,
    /// For every element index in `start..=end`: (screen col, pos WPU)
    /// where the cursor is shown when placed *before* that element.
    pub caret: Vec<(i32, i32)>,
    pub page: u32,
    /// Vertical position of the line (top) from top of page, WPU.
    pub y: i32,
    pub height: i32,
    /// Height (at single spacing) of the tallest character of the line;
    /// 0 = nothing taller than the font the line starts in.  The baseline
    /// goes below it, so that a larger font does not print into the line
    /// above.
    pub tall: i32,
    /// Page break drawn *after* this line.
    pub break_after: Option<PageBreak>,
    /// Which kind of tab each [Tab] element on this line landed on.
    pub tab_kinds: Vec<(usize, TabKind)>,
    /// Right edge available to this line (WPU) — margin or table cell.
    pub right: i32,
    /// The line ends in a hyphenated word (soft hyphen or automatic
    /// hyphenation): a '-' is shown/printed at its end.
    pub hyph: bool,
}

impl Line {
    pub fn tab_kind(&self, el: usize) -> TabKind {
        self.tab_kinds.iter().find(|(i, _)| *i == el).map(|x| x.1).unwrap_or(TabKind::Left)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SegKind {
    Center,
    Right,
    Decimal,
}

/// Text after a centre/right/decimal tab or [Center]/[Flsh Rgt] that is
/// positioned once its extent is known.
struct Seg {
    fc: usize,
    fk: usize,
    start_pos: i32,
    start_col: i32,
    kind: SegKind,
    target: i32,
    tcol: i32,
    /// (pos, cells index) of the alignment character for decimal tabs
    dec: Option<(i32, usize)>,
    /// Fill the gap with a dot leader (`[Dot Flsh Rgt]`, dot-leader tabs).
    leader: bool,
    /// `[Dot Lead Char]`: its character and the spaces between two.
    dots: Option<(char, u8)>,
    /// Element index of the tab / flush-right code (owner of leader cells).
    el: usize,
}

fn finish_seg(sg: &Seg, cells: &mut Vec<LCell>, caret: &mut [(i32, i32)], pos: &mut i32, col: &mut i32) {
    let seg_w = *pos - sg.start_pos;
    let seg_cols = cells.len().saturating_sub(sg.fc) as i32;
    let (w_before, c_before) = match sg.kind {
        SegKind::Center => (seg_w / 2, seg_cols / 2),
        SegKind::Right => (seg_w, seg_cols),
        SegKind::Decimal => match sg.dec {
            Some((p, ci)) => (p - sg.start_pos, (ci - sg.fc) as i32),
            None => (seg_w, seg_cols),
        },
    };
    let dpos = (sg.target - w_before - sg.start_pos).max(0);
    let dcol = (sg.tcol - c_before - sg.start_col).max(0);
    for c in cells.iter_mut().skip(sg.fc) {
        c.col += dcol;
    }
    for k in caret.iter_mut().skip(sg.fk + 1) {
        k.0 += dcol;
        k.1 += dpos;
    }
    *pos += dpos;
    *col += dcol;
    if sg.leader && dcol >= 3 {
        let (dch, gap) = sg.dots.unwrap_or(('.', 0));
        // (counted from the right end, so that leaders line up from line to line)
        let last = sg.start_col + dcol - 2;
        let dots: Vec<LCell> = (sg.start_col + 1..=last)
            .map(|c| LCell { col: c, ch: if (last - c) % (gap as i32 + 1) == 0 { dch } else { ' ' }, attrs: AttrSet::default(), el: sg.el })
            .collect();
        cells.splice(sg.fc..sg.fc, dots);
    }
}

impl Line {
    pub fn caret_of(&self, idx: usize) -> (i32, i32) {
        let k = idx.saturating_sub(self.start).min(self.caret.len().saturating_sub(1));
        self.caret.get(k).copied().unwrap_or((0, 0))
    }
}

/// A footnote at the foot of a page — or, of a footnote split between
/// pages, its lines `from..to` (lines of the note as it prints, see
/// `notes::foot_block`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotePiece {
    /// Element index of the note.
    pub el: usize,
    pub from: usize,
    pub to: usize,
    /// The note ends with this piece.
    pub last: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Layout {
    pub lines: Vec<Line>,
    pub pages: u32,
    /// Per page (index = page-1): element index of the header/footer code
    /// in effect for Header A, Header B, Footer A, Footer B, Watermark A,
    /// Watermark B.
    pub page_hf: Vec<[Option<usize>; HF_KINDS]>,
    /// Per page: the footnotes, and parts of footnotes, printed at its
    /// bottom (the last pages may hold nothing else: the rest of a note
    /// referenced on the document's last page of text).
    pub page_notes: Vec<Vec<NotePiece>>,
    /// Footnote/endnote number for a Note element index.
    pub note_nums: std::collections::HashMap<usize, u32>,
    pub vrows: Vec<VRow>,
    pub tables: Vec<TableGeom>,
    pub line_vrow: Vec<usize>,
    pub vrow_y: Vec<i32>,
    pub vrow_page: Vec<u32>,
    pub drows: Vec<DRow>,
    pub vrow_drow: Vec<usize>,
    /// Text columns: per line, where it sits (None outside columns).
    pub line_col: Vec<Option<crate::columns::LineCol>>,
    /// Text column regions ([Col On] … [Col Off]).
    pub col_blocks: Vec<crate::columns::ColBlock>,
    /// Words the user should be asked to hyphenate (Setup: Prompt for
    /// Hyphenation): (first letter, end of word, suggested break), element indices.
    pub hyph_ask: Vec<(usize, usize, usize)>,
    /// Per page: the `[Paper Sz/Typ]` in effect (None = document page size).
    pub page_paper: Vec<Option<crate::fmt::Paper>>,
    /// Graphics boxes and where they landed (gfx.rs).
    pub boxes: Vec<crate::gfx::BoxGeom>,
    /// Table header rows printed again on following pages.
    pub tbl_repeats: Vec<TblRepeat>,
    /// Screen columns needed by the widest line that contains double-width
    /// (CJK) characters; 0 when there are none.
    pub wide_cols: i32,
    /// Where the codes that change the page number stand (element
    /// indices, `fmt::page_num_at`), found the first time it is asked
    /// for this layout.
    pub num_codes: std::cell::OnceCell<Vec<usize>>,
}

impl Layout {
    /// Display row of a line.
    pub fn drow_of_line(&self, li: usize) -> usize {
        self.line_vrow.get(li).and_then(|v| self.vrow_drow.get(*v)).copied().unwrap_or(li)
    }

    /// The height of row `r` of table `t` as laid out, as 5.1 offers it
    /// for a fixed height (Table Edit, Format, Row Height): the line above
    /// it, its spacing above and below the text, the text, and in the last
    /// row the table's bottom line (5.1, measured: 0.307" for the first row
    /// of a new table, 0.28" for the next, 0.32" for the last); a row of a
    /// fixed height, that height.
    pub fn row_height(&self, t: usize, r: usize) -> Option<i32> {
        let g = self.tables.get(t)?;
        if let Some(h) = g.fx.row(r).height {
            return Some(h);
        }
        let (mut cur, mut text, mut seen) = (None, 0, false);
        for vr in &self.vrows {
            match vr {
                VRow::Border { table, kind, row } => cur = (*table == t && *kind != BorderKind::Bottom).then_some(*row),
                VRow::Lines(ls) if cur == Some(r) => {
                    seen = true;
                    text += ls.iter().filter_map(|&li| self.lines.get(li)).map(|l| l.height).max().unwrap_or(0);
                }
                _ => {}
            }
        }
        seen.then(|| g.line_h(r) + g.row_pad(r).iter().sum::<i32>() + text + g.bottom_line(r))
    }
}

impl Layout {
    /// Index of the line containing cursor position `idx`.
    pub fn line_of(&self, idx: usize) -> usize {
        // binary search: last line with start <= idx
        let mut lo = 0usize;
        let mut hi = self.lines.len();
        while lo + 1 < hi {
            let mid = (lo + hi) / 2;
            if self.lines[mid].start <= idx {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        // A cursor at line.end of a soft-wrapped line belongs to next line
        // (handled because next line starts at that index) — but at the end
        // of a table cell it stays in that cell.
        if lo > 0 && self.lines[lo].start == idx && self.lines[lo - 1].term == LineEnd::Cell && self.lines[lo - 1].end == idx {
            return lo - 1;
        }
        lo
    }

    /// Find the element index closest to screen column `col` on line `li`.
    pub fn idx_at_col(&self, li: usize, col: i32) -> usize {
        let line = &self.lines[li];
        let last = if matches!(line.term, LineEnd::Soft | LineEnd::Eof | LineEnd::Cell) {
            line.end
        } else {
            line.end.saturating_sub(1).max(line.start)
        };
        let mut best = line.start;
        for idx in line.start..=last {
            let (c, _) = line.caret_of(idx);
            if c <= col {
                best = idx;
            } else {
                break;
            }
        }
        // For soft lines, the end belongs to the next line; step back.
        if line.term == LineEnd::Soft && best == line.end && line.end > line.start {
            best = line.end - 1;
        }
        best
    }
}

#[derive(Clone)]
struct State {
    /// inside a hyperlink (shown underlined; a button bold and shadowed)
    link: bool,
    button: bool,
    /// tracked change in effect: 0 none, 1 inserted, 2 deleted
    rev: u8,
    left: i32,
    right: i32,
    top: i32,
    bottom: i32,
    page_w: i32,
    page_h: i32,
    font: std::rc::Rc<FontSpec>,
    tabs: std::rc::Rc<TabSet>,
    just: Justify,
    spacing: u32,
    attrs: AttrSet,
    /// `[Hyph On]`
    hyph: bool,
    /// Further format settings (fmt.rs): zone, line height, language …
    fx: crate::fmt::FmtState,
}

/// Line height for the state, for text of `size_cpt`.
fn st_line_height(st: &State, size_cpt: u32) -> i32 {
    match st.fx.ln_height {
        Some(h) => (h as i64 * st.spacing as i64 / 100) as i32,
        None => line_height(&FontSpec { name: String::new(), size_cpt }, st.spacing),
    }
}

fn size_for(attrs: AttrSet, base: u32) -> u32 {
    crate::fontsetup::scaled(attrs, base)
}

/// Drop cap: the size (centi-points) of a letter of `size_cpt` enlarged
/// to stand `lines` lines high — its top level with the capitals of the
/// first line, its foot on the base line of the last — for lines `line_h`
/// WPU apart.  (Capitals are taken as 0.7 em high.)
pub fn drop_cap_size(size_cpt: u32, lines: u8, line_h: i32) -> u32 {
    let em = size_cpt as i64 * 12 / 72;
    let cap = em * 7 / 10 + (lines.max(1) as i64 - 1) * line_h.max(0) as i64;
    (cap * 10 / 7 * 72 / 12).clamp(size_cpt as i64, 99_900) as u32
}

/// Space between a drop cap and the text beside it (WPU).
pub fn drop_cap_gap(size_cpt: u32) -> i32 {
    size_cpt as i32 * 12 / 72 / 5
}

/// Attributes as displayed/printed: tracked insertions show as redline
/// + underline, deletions as strikeout.
fn shown_attrs(st: &State) -> AttrSet {
    let mut a = st.attrs;
    if st.link && st.button {
        a.set(Attr::Bold, true);
        a.set(Attr::Shadow, true);
    } else if st.link {
        a.set(Attr::Underline, true);
    }
    match st.rev {
        1 => {
            a.set(Attr::Redline, true);
            a.set(Attr::Underline, true);
        }
        2 => {
            a.set(Attr::Redline, true);
            a.set(Attr::Strikeout, true);
        }
        _ => {}
    }
    a
}

fn line_height(font: &FontSpec, spacing: u32) -> i32 {
    // pt → WPU is *1200/72; cpt = pt*100.
    let h = font.size_cpt as i64 * 12 / 72; // WPU for 100 % spacing
    (h * spacing as i64 / 100) as i32
}

fn apply_code(st: &mut State, c: &Code) {
    match c {
        Code::AttrOn(a) => st.attrs.set(*a, true),
        Code::AttrOff(a) => st.attrs.set(*a, false),
        Code::RevOn { del, .. } => st.rev = if *del { 2 } else { 1 },
        Code::RevOff { .. } => st.rev = 0,
        Code::Link(_) => {
            st.link = true;
            st.button = false;
        }
        Code::Unknown { data, .. } if data == crate::hyper62::BUTTON => st.button = true,
        Code::LinkEnd => st.link = false,
        Code::Font(f) => st.font = std::rc::Rc::new(f.clone()),
        Code::LRMargin { left, right } => {
            st.left = *left;
            st.right = *right;
        }
        Code::TBMargin { top, bottom } => {
            st.top = *top;
            st.bottom = *bottom;
        }
        Code::LineSpacing(s) => st.spacing = *s,
        Code::Just(j) => st.just = *j,
        Code::TabSet(t) => st.tabs = std::rc::Rc::new(t.clone()),
        Code::Hyphenation(h) => st.hyph = *h,
        Code::Fmt(f) => {
            st.fx.apply(f);
            if let crate::fmt::Fmt::Paper(p) = f {
                match &p.labels {
                    Some(l) => {
                        st.page_w = l.w;
                        st.page_h = l.h;
                        st.left = l.ml;
                        st.right = l.mr;
                        st.top = l.mt;
                        st.bottom = l.mb;
                    }
                    None => {
                        st.page_w = p.w;
                        st.page_h = p.h;
                    }
                }
            }
            crate::pagex::page_size(&mut st.fx, f, &mut st.page_w, &mut st.page_h);
        }
        _ => {}
    }
}

/// Lay out the whole document.
pub fn layout(doc: &Document, m: &dyn Metrics) -> Layout {
    // delayed codes, binding width: laid out on a copy that has them in
    // place (pagex.rs)
    if let Some(l) = crate::pagex::layout(doc, m) {
        return l;
    }
    // Styles and paragraph numbers: lay out the expanded copy and map it
    // back onto the document (see styles.rs).
    let styled = |v: &crate::styles::Virtual| {
        let hints = std::collections::HashMap::new();
        let mut l = layout_lines(&v.doc, m, &hints);
        crate::styles::remap_layout(&mut l, v);
        paginate(doc, &mut l, m);
        crate::gfx::finish(&mut l);
        l
    };
    if let Some(v) = crate::styles::virtual_stream(doc) {
        let _folded = crate::outline::for_virtual(doc, &v);
        let l = styled(&v);
        // (footnote numbers that start again on each page: once more)
        return crate::notes::with_page_numbers(doc, l, || styled(&v));
    }
    layout_flat(doc, m)
}

/// Layout without style expansion (the document has none, or is already
/// expanded).  Newspaper columns of different widths: lines are wrapped
/// for the column pagination puts them in, which may take another pass.
pub fn layout_flat(doc: &Document, m: &dyn Metrics) -> Layout {
    let l = layout_flat_once(doc, m);
    // "Start Footnote Numbers each Page": the numbers follow the pages
    crate::notes::with_page_numbers(doc, l, || layout_flat_once(doc, m))
}

fn layout_flat_once(doc: &Document, m: &dyn Metrics) -> Layout {
    let mut hints = std::collections::HashMap::new();
    let mut l = layout_pass(doc, m, &hints);
    for _ in 0..3 {
        match crate::columns::rewrap_hints(&l) {
            Some(h) if h != hints => {
                hints = h;
                l = layout_pass(doc, m, &hints);
            }
            _ => break,
        }
    }
    l
}

fn layout_pass(doc: &Document, m: &dyn Metrics, col_hints: &std::collections::HashMap<usize, usize>) -> Layout {
    let mut l = layout_lines(doc, m, col_hints);
    paginate(doc, &mut l, m);
    crate::gfx::finish(&mut l);
    l
}

/// Pass 1: lines and visual rows.  `col_hints` maps the first element of a
/// line in newspaper columns to the column it is wrapped for.
fn layout_lines(doc: &Document, m: &dyn Metrics, col_hints: &std::collections::HashMap<usize, usize>) -> Layout {
    use crate::columns::{ColBlock, ColRun, LineCol};
    let init = &doc.init;
    // right-to-left text anywhere? (otherwise the bidi pass costs nothing)
    let doc_rtl = doc.els.iter().any(|e| matches!(e, El::Ch(c) if crate::bidi::is_rtl_char(*c)));
    // how merge codes are shown (None: as they are)
    let mroles = crate::merge::roles(&doc.els);
    let mut rtl_para_cache: Option<(usize, bool)> = None;
    let mut st = State {
        left: init.left,
        right: init.right,
        top: init.top,
        bottom: init.bottom,
        page_w: init.page_width,
        page_h: init.page_height,
        font: std::rc::Rc::new(init.font.clone()),
        tabs: std::rc::Rc::new(init.tabs.clone()),
        just: init.justify,
        spacing: init.line_spacing,
        attrs: AttrSet::default(),
        rev: 0,
        link: false,
        button: false,
        hyph: false,
        fx: Default::default(),
    };
    for e in &doc.initial_codes {
        if let El::Code(c) = e {
            apply_code(&mut st, c);
        }
    }
    let els = &doc.els;
    let n = els.len();
    // hidden text is not shown: it takes no room (its codes stay in the stream)
    let hide = doc.opts.hide_hidden;
    // … and so is what a collapsed outline folds away on the edit screen (outline.rs)
    let folded = crate::outline::hidden_for(els);
    // drop cap: the code met on this line; the lines still beside the
    // letter and how far it pushes them in; the letter is on this line
    let mut drop_pending: Option<(u8, bool)> = None;
    // the dropped characters still to come: (lines, percent of their
    // width that takes room in the line, how many, the cap's font)
    let mut drop_run: Option<(u8, i32, usize, std::rc::Rc<FontSpec>)> = None;
    let mut drop_rows: (u32, i32) = (0, 0);
    let mut drop_new = false;
    // the next line is the first of its paragraph ([First Ln Ind])
    let mut para_first = true;
    let mut lines: Vec<Line> = Vec::new();
    let mut page: u32 = 1;
    // the codes that change a page, chapter or volume number, with the
    // page each was met on (for the numbers shown in the text)
    let mut num_codes: std::collections::BTreeMap<usize, u32> = Default::default();
    // what the counters (and file names) show, each where it stands
    let counted = if crate::counters::any(els) { crate::counters::shown(doc, els) } else { Default::default() };
    let mut y = st.top;
    let mut i = 0usize;
    // Temporary indent state (F4 / Shift-F4) lasts until HRt.
    let mut indent_left: Option<i32> = None;
    let mut indent_right: Option<i32> = None;
    // note numbers and the reference marks in the text ([New Ftn Num],
    // [Ftn Opt]: numbering method, style for the number in text)
    let crate::notes::Numbering { nums: note_nums, marks: note_marks } = crate::notes::numbering(doc);
    let mut vrows: Vec<VRow> = Vec::new();
    let mut tables: Vec<TableGeom> = Vec::new();
    let mut line_vrow: Vec<usize> = Vec::new();
    let mut next_vrow = 0usize;
    let mut tbl: Option<TblState> = None;
    // table cells whose text stands at the centre or bottom of the row:
    // (first line, first visual row of the row, alignment)
    let mut va_cells: Vec<(usize, usize, VAlign)> = Vec::new();
    // text columns
    let mut coldef: Option<(ColKind, Vec<(i32, i32)>)> = None;
    let mut colrun: Option<ColRun> = None;
    let mut col_blocks: Vec<ColBlock> = Vec::new();
    let mut line_col: Vec<Option<LineCol>> = Vec::new();
    let mut math_on = false;
    let mut hyph_ask: Vec<(usize, usize, usize)> = Vec::new();
    let mut gx = crate::gfx::LayoutState::for_doc(doc, m);
    // text on both sides of a graphics box: the right part of a line
    // still to come (left, right, its row, height of the left part)
    let mut gx_second: Option<(i32, i32, usize, i32)> = None;
    fn ensure(vrows: &mut Vec<VRow>, v: usize) {
        while vrows.len() <= v {
            vrows.push(VRow::Lines(vec![]));
        }
    }
    let finish_row = |t: &mut TblState, next_vrow: &mut usize, vrows: &mut Vec<VRow>, kind: BorderKind| {
        if t.row_open {
            *next_vrow = t.row_base + t.fixed.take().unwrap_or(t.row_max.max(1));
            t.limit = 0;
            ensure(vrows, *next_vrow);
            t.done += 1;
            vrows[*next_vrow] = VRow::Border { table: t.id, kind, row: t.done };
            *next_vrow += 1;
            t.row_open = false;
        }
    };

    loop {
        let line_start = i;
        // Table codes at the start of a line set up the cell first.
        let mut pre_end = i;
        while pre_end < n {
            match &els[pre_end] {
                El::Code(Code::TblDef { cols }) => {
                    if let Some(mut t) = tbl.take() {
                        st.attrs.0 &= !t.cell_bits;
                        finish_row(&mut t, &mut next_vrow, &mut vrows, BorderKind::Bottom);
                    }
                    let opt = crate::tables::opt_at(els, pre_end);
                    let fx = crate::tables::parse(els, pre_end).map(|t| crate::tables::tblx::Info::of(els, &t)).unwrap_or_default();
                    let x = table_columns(cols, opt.pos, st.left, st.page_w - st.right);
                    let (rows, top, spans, top_pen) = table_rules(els, pre_end, cols.len());
                    tables.push(TableGeom { x: x.clone(), rows, top, pad: opt.pad, gray: opt.gray, header_rows: opt.header_rows as usize, fx, top_pen });
                    ensure(&mut vrows, next_vrow);
                    vrows[next_vrow] = VRow::Border { table: tables.len() - 1, kind: BorderKind::Top, row: 0 };
                    next_vrow += 1;
                    tbl = Some(TblState { id: tables.len() - 1, x, done: 0, spans, col: None, row_open: false, row_base: next_vrow, row_max: 0, cell_lines: 0, cell_bits: 0, limit: 0, fixed: None });
                }
                // the table's settings belong to its [Tbl Def]
                El::Code(Code::TblOpt(_)) if pre_end > 0 && matches!(els[pre_end - 1], El::Code(Code::TblDef { .. })) => {}
                El::Code(Code::Row) => {
                    if let Some(t) = tbl.as_mut() {
                        finish_row(t, &mut next_vrow, &mut vrows, BorderKind::Mid);
                        t.row_open = true;
                        t.row_base = next_vrow;
                        t.row_max = 0;
                        t.col = None;
                    }
                }
                El::Code(Code::Cell) => {
                    if let Some(t) = tbl.as_mut() {
                        if !t.row_open {
                            t.row_open = true;
                            t.row_base = next_vrow;
                            t.row_max = 0;
                        }
                        let c = t.col.map(|c| c + 1).unwrap_or(0).min(t.x.len().saturating_sub(2));
                        t.col = Some(c);
                        t.cell_lines = 0;
                        // attributes of the cell or its column; the height of the row
                        let fx = &tables[t.id].fx;
                        if !fx.plain {
                            let bits = fx.attrs(t.done, c);
                            st.attrs.0 = st.attrs.0 & !t.cell_bits | bits;
                            t.cell_bits = bits;
                            let row = fx.row(t.done);
                            t.fixed = row.height.map(|h| (tables[t.id].text_room(t.done, h) / line_height(&st.font, st.spacing).max(1)).max(1) as usize);
                            t.limit = if row.single { 1 } else { t.fixed.unwrap_or(0) };
                        }
                        let codes = els[pre_end + 1..].iter().map_while(|e| if let El::Code(c) = e { Some(c) } else { None });
                        let va = codes.take_while(|c| !matches!(c, Code::Cell | Code::Row | Code::TblOff)).find_map(|c| if let Code::CellOpt(o) = c { Some(o.valign) } else { None });
                        if let Some(va) = va.filter(|v| *v != VAlign::Top) {
                            va_cells.push((lines.len(), t.row_base, va));
                        }
                    }
                }
                El::Code(Code::TblOff) => {
                    if let Some(mut t) = tbl.take() {
                        st.attrs.0 &= !t.cell_bits;
                        finish_row(&mut t, &mut next_vrow, &mut vrows, BorderKind::Bottom);
                    }
                }
                El::Code(Code::ColDef { kind, cols }) => coldef = Some((*kind, cols.clone())),
                El::Code(Code::ColOn) => {
                    if let Some(r) = colrun.take() {
                        r.finish(&mut next_vrow);
                    }
                    if tbl.is_none() {
                        colrun = ColRun::start(coldef.as_ref(), &mut col_blocks, next_vrow);
                    }
                }
                El::Code(Code::ColOff) => {
                    if let Some(r) = colrun.take() {
                        r.finish(&mut next_vrow);
                    }
                }
                // format codes right before [Col On]/[Col Off] belong to its line
                El::Code(c) if crate::columns::col_code_ahead(els, pre_end) => apply_code(&mut st, c),
                _ => break,
            }
            pre_end += 1;
            // one cell per line: stop after [Cell] / [Tbl Off]
            if matches!(els[pre_end - 1], El::Code(Code::Cell | Code::TblOff)) {
                break;
            }
        }
        // a paper size or margin code at the very start of a line (e.g.
        // labels, delayed margins) already sets this line's margins
        {
            let mut k = pre_end.max(i);
            while k < n && crate::editor::is_invisible(&els[k]) {
                if let El::Code(
                    c @ (Code::Fmt(
                        crate::fmt::Fmt::Paper(_)
                        | crate::fmt::Fmt::Subdivide(_)
                        | crate::fmt::Fmt::ParaLeft(_)
                        | crate::fmt::Fmt::ParaRight(_)
                        | crate::fmt::Fmt::FirstIndent(_)
                        | crate::fmt::Fmt::ParaSpacing(_),
                    )
                    | Code::LRMargin { .. }),
                ) = &els[k]
                {
                    apply_code(&mut st, c);
                }
                k += 1;
            }
        }
        // (a joined cell reaches over the columns it covers)
        let in_cell = tbl.as_ref().and_then(|t| {
            t.col.map(|c| {
                let span = t.spans.get(t.done).and_then(|r| r.get(c)).copied().unwrap_or(1).max(1);
                (t.x[c], t.x[(c + span).min(t.x.len() - 1)])
            })
        });
        if in_cell.is_some() {
            indent_left = None;
            indent_right = None;
        }
        let in_col = colrun.as_mut().map(|r| r.edges(line_start, col_hints));
        // spacing between text and lines (Table Options)
        let mut cell_pad = tbl.as_ref().map(|t| tables[t.id].pad).unwrap_or([0; 4]);
        // (5.1: the text of a cell starts behind the line on its left)
        cell_pad[0] += tbl.as_ref().and_then(|t| t.col.map(|c| line_w(tables[t.id].style_v(t.done, c)))).unwrap_or(0);
        // paragraph margins ([Lft Mar Adj], [Rgt Mar Adj], [First Ln Ind])
        let par_l = st.fx.par_left + if para_first { st.fx.first_indent } else { 0 };
        let par_r = st.fx.par_right;
        let mut lm = match (in_cell, in_col) {
            (Some((a, _)), _) => a + cell_pad[0],
            (None, Some((a, _))) => indent_left.unwrap_or((a + par_l).max(0)),
            (None, None) => indent_left.unwrap_or((st.left + par_l).max(0)),
        };
        let mut rm_limit = match (in_cell, in_col) {
            (Some((a, b)), _) => (b - cell_pad[1]).max(a + cell_pad[0] + COL_WPU),
            (None, Some((_, b))) => b - par_r - indent_right.unwrap_or(0),
            (None, None) => st.page_w - st.right - par_r - indent_right.unwrap_or(0),
        };
        if in_cell.is_none() && rm_limit < lm + 4 * COL_WPU {
            // (adjustments wider than the line: keep room for a few characters)
            rm_limit = lm + 4 * COL_WPU;
        }
        // graphics boxes: text wraps around them (or continues below)
        // (this line is the right part of a row / the left part, with
        // the right part to come)
        let mut gx_right: Option<(usize, i32)> = None;
        let mut gx_left: Option<(i32, i32)> = None;
        if let Some((a, b, v, h0)) = gx_second.take() {
            if tbl.is_none() && pre_end == i && i < n {
                lm = a;
                rm_limit = b;
                gx_right = Some((v, h0));
            } else {
                y += h0;
                gx.consume(h0, page);
            }
        }
        if tbl.is_none() && pre_end == i && i < n && gx_right.is_none() {
            let cx = crate::gfx::Ctx { left: st.left, right: st.right, top: st.top, bottom: st.bottom, page_w: st.page_w, page_h: st.page_h, page, y, vrow: Some(next_vrow), line: lines.len() };
            gx.activate_leading(doc, i, &cx, m);
            if gx.has_zones() {
                let lh = line_height(&st.font, st.spacing);
                match gx.narrow2(lm, rm_limit, page, y, lh) {
                    crate::gfx::Narrow::One(a, b) => {
                        lm = a;
                        rm_limit = b;
                    }
                    crate::gfx::Narrow::Two((a, b), right) => {
                        lm = a;
                        rm_limit = b;
                        if colrun.is_none() {
                            gx_left = Some(right);
                        }
                    }
                    crate::gfx::Narrow::None => {
                        if y + lh > st.page_h - st.bottom && y > st.top {
                            page += 1;
                            y = st.top;
                        }
                        ensure(&mut vrows, next_vrow);
                        vrows[next_vrow] = VRow::Gap(lh);
                        next_vrow += 1;
                        y += lh;
                        gx.consume(lh, page);
                        continue;
                    }
                }
            }
        }
        let mut pos = lm; // current x in WPU
        // (on screen the text of a cell never stands on its left line)
        let first_col = match in_cell {
            Some((a, _)) => (lm / COL_WPU).max(a / COL_WPU + 1),
            None => lm / COL_WPU,
        };
        // beside a drop cap the text starts right of the letter (on paper;
        // the edit screen shows the paragraph as usual)
        if drop_rows.0 > 0 {
            lm = (lm + drop_rows.1).min(rm_limit - COL_WPU);
            pos = lm;
        }
        let mut col = first_col;
        let mut cells: Vec<LCell> = Vec::new();
        let mut caret: Vec<(i32, i32)> = Vec::new();
        let mut max_h = st_line_height(&st, st.font.size_cpt);
        let mut max_sz = 0u32;
        let mut hyph_end = false;
        // last break opportunity: (element index to start next line, cells len, caret len, state snapshot)
        let mut last_break: Option<(usize, usize, usize, State)> = None;
        let mut term = LineEnd::Eof;
        // pending aligned segment (centre/right/decimal tab, [Center], [Flsh Rgt])
        let mut seg: Option<Seg> = None;
        // a decimal aligned cell (Cell and Column Format): its text is
        // aligned like text behind a decimal tab
        let mut cell_dec = false;
        if let Some(t) = tbl.as_ref().filter(|t| !tables[t.id].fx.plain) {
            if let Some(dp) = t.col.and_then(|c| tables[t.id].fx.dec(t.done, c)) {
                let (target, tcol) = match dp {
                    // (so many digits after the decimal point: the point
                    // and the digits fit before the right margin of the cell)
                    crate::tables::tblx::DecPos::Digits(n) => (rm_limit - n as i32 * m.width(&st.font, st.font.size_cpt, '0') - m.width(&st.font, st.font.size_cpt, st.fx.dec), rm_limit / COL_WPU - n as i32),
                    crate::tables::tblx::DecPos::Dist(d) => (rm_limit + cell_pad[1] - d, (rm_limit + cell_pad[1] - d) / COL_WPU),
                };
                seg = Some(Seg { fc: 0, fk: 0, start_pos: pos, start_col: col, kind: SegKind::Decimal, target: target.max(pos), tcol: tcol.max(col), dec: None, leader: false, dots: None, el: line_start });
                cell_dec = true;
            }
        }
        // an [End Cntr/Align] ended one: the line is not aligned again
        let mut seg_ended = false;
        let mut tab_kinds: Vec<(usize, TabKind)> = Vec::new();
        // justification in effect at the first character of the line (a [Just]
        // code later on the line applies from the next line)
        let mut first_just: Option<Justify> = None;
        let lm_col = first_col;
        let rm_col = rm_limit / COL_WPU;

        while i < n {
            match &els[i] {
                e if folded.as_ref().is_some_and(|f| f[i]) && crate::outline::takes_room(e) => {
                    caret.push((col, pos));
                    i += 1;
                }
                El::Ch(_) if hide && st.attrs.has(Attr::Hidden) => {
                    caret.push((col, pos));
                    i += 1;
                }
                El::Code(Code::HRt | Code::Tab | Code::Indent | Code::DblIndent | Code::MarRel | Code::HardSpace | Code::HardHyphen | Code::Merge(_) | Code::MathOp(_) | Code::Mark(Mark::Ref { .. }))
                    if hide && st.attrs.has(Attr::Hidden) =>
                {
                    // (a hidden [HRt] joins its paragraph to the next one)
                    caret.push((col, pos));
                    i += 1;
                }
                El::Ch(_) | El::Code(Code::Merge(_)) if mroles.as_ref().is_some_and(|r| r[i] == crate::merge::role::HIDE) => {
                    // merge codes that are not shown (Display of Merge Codes)
                    caret.push((col, pos));
                    i += 1;
                }
                El::Ch(ch) => {
                    // the 6.x way of writing merge codes: `;` and `)` for the `~`
                    let ch = match mroles.as_ref().map(|r| r[i]) {
                        Some(crate::merge::role::SEP) => ';',
                        Some(crate::merge::role::CLOSE) => ')',
                        _ => *ch,
                    };
                    // ^B, the page number of 5.1: shown as it is typed
                    let pg_num = ch == '\u{2}';
                    let ch = if pg_num { '^' } else { ch };
                    let sz = size_for(st.attrs, st.font.size_cpt);
                    let w = m.width(&st.font, sz, ch);
                    let is_space = ch == ' ';
                    // Format: Printer Functions — word/letter spacing
                    let mut w = w * if is_space { st.fx.wrd_ltr.0.pct() } else { st.fx.wrd_ltr.1.pct() } / 100;
                    // the letter after [Drop Cap] at the start of a line: as
                    // wide as it prints, or no room at all out in the margin
                    if let Some((dl, margin)) = drop_pending.take() {
                        if cells.is_empty() && !is_space && dl > 1 {
                            // [Drop Cap Def]: several characters or the first
                            // word, partly in the margin, the text through it
                            let o = st.fx.drop_opt.clone();
                            let n = o.as_ref().map_or(1, |o| {
                                o.count(els[i..].iter().map_while(|e| match e {
                                    El::Ch(c) => Some(*c),
                                    _ => None,
                                }))
                            });
                            let room = match &o {
                                _ if margin => 0,
                                Some(o) if !o.wrap => 0,
                                Some(o) => 100 - o.pct.min(100) as i32,
                                None => 100,
                            };
                            let font = match &o {
                                Some(o) if !o.font.is_empty() => std::rc::Rc::new(FontSpec { name: o.font.clone(), size_cpt: st.font.size_cpt }),
                                _ => st.font.clone(),
                            };
                            drop_run = Some((dl, room, n.max(1), font));
                            drop_rows = (dl.max(1) as u32 - 1, 0);
                            drop_new = true;
                        }
                    }
                    if let Some((dl, room, left, font)) = drop_run.take() {
                        let gap = if left <= 1 { drop_cap_gap(sz) } else { 0 };
                        w = (m.width(&font, drop_cap_size(sz, dl, st_line_height(&st, sz)), ch) + gap) * room / 100;
                        drop_rows.1 += w;
                        if left > 1 {
                            drop_run = Some((dl, room, left - 1, font));
                        }
                    }
                    // Chinese/Japanese: a line may break between characters
                    // (no spaces), except where kinsoku rules forbid it
                    if let Some(prev) = cells.last().map(|c| c.ch) {
                        if crate::cjk::break_between(prev, ch) {
                            last_break = Some((i, cells.len(), caret.len(), st.clone()));
                        }
                    }
                    // full justification: the spaces of the line may
                    // shrink down to the compression limit to take in more
                    // ([Just Lim], 60 % unless changed), as 5.1 fits text
                    let squeeze = if seg.is_none() && matches!(first_just.unwrap_or(st.just), Justify::Full | Justify::FullAll) && st.fx.just_lim.0 < 100 {
                        let spaces = cells.iter().filter(|c| c.ch == ' ').count() as i32;
                        spaces * m.width(&st.font, sz, ' ') * (100 - st.fx.just_lim.0 as i32) / 100
                    } else {
                        0
                    };
                    if !is_space && pos + w > rm_limit + squeeze && !cells.is_empty() {
                        if st.hyph && in_cell.is_none() {
                            let ws = last_break.as_ref().map(|b| b.0).unwrap_or(line_start);
                            let hw = m.width(&st.font, sz, '-');
                            let hz = crate::hyph::Zone { lm, rm: rm_limit, left_pct: st.fx.hzone.0 };
                            match crate::hyph::decide(els, line_start, ws, i, &caret, pos, hw, &hz, &st.fx.lang) {
                                crate::hyph::Decision::Break(e) => {
                                    let hcol = if e < i { caret[e - line_start].0 } else { col };
                                    let cut = cells.iter().position(|c| c.el >= e).unwrap_or(cells.len());
                                    cells.truncate(cut);
                                    caret.truncate(e - line_start);
                                    cells.push(LCell { col: hcol, ch: '-', attrs: shown_attrs(&st), el: e.saturating_sub(1) });
                                    col = hcol;
                                    pos = caret.last().map(|k| k.1).unwrap_or(pos);
                                    i = e;
                                    term = LineEnd::Soft;
                                    hyph_end = true;
                                    break;
                                }
                                crate::hyph::Decision::Ask(a, b, sug) => {
                                    if !hyph_ask.iter().any(|x| x.0 == a) {
                                        hyph_ask.push((a, b, sug));
                                    }
                                }
                                crate::hyph::Decision::Wrap => {}
                            }
                        }
                        if let Some((bi, cl, kl, snap)) = last_break.take() {
                            if bi > 0 && matches!(els[bi - 1], El::Code(Code::SoftHyphen)) {
                                let hcol = caret.get(bi - 1 - line_start).map(|k| k.0).unwrap_or(col);
                                cells.truncate(cl);
                                cells.push(LCell { col: hcol, ch: '-', attrs: shown_attrs(&snap), el: bi - 1 });
                                caret.truncate(kl);
                                // (the line ends at the hyphen, not where
                                // the word that did not fit would have ended)
                                col = hcol;
                                pos = caret.last().map(|k| k.1).unwrap_or(pos);
                                st = snap;
                                i = bi;
                                term = LineEnd::Soft;
                                hyph_end = true;
                                break;
                            }
                            // wrap at last opportunity
                            cells.truncate(cl);
                            caret.truncate(kl);
                            st = snap;
                            i = bi;
                            term = LineEnd::Soft;
                            break;
                        } else {
                            // no break opportunity: break mid-word
                            term = LineEnd::Soft;
                            break;
                        }
                    }
                    if let Some(sg) = seg.as_mut() {
                        let dc = st.fx.dec;
                        // (a comma stands for the decimal point only in a
                        // number without one: 567,845.56 aligns on the point)
                        let point_later = || els[i + 1..].iter().map_while(|e| if let El::Ch(c) = e { Some(*c) } else { None }).take_while(|c| c.is_ascii_digit() || *c == ',' || *c == dc).any(|c| c == dc);
                        if sg.kind == SegKind::Decimal && sg.dec.is_none() && (ch == dc || dc == '.' && ch == ',' && !point_later()) {
                            sg.dec = Some((pos, cells.len()));
                        }
                    }
                    caret.push((col, pos));
                    first_just.get_or_insert(st.just);
                    cells.push(LCell { col, ch, attrs: shown_attrs(&st), el: i });
                    pos += w;
                    // CJK characters take two screen columns
                    col += if crate::cjk::is_wide(ch) { 2 } else { 1 };
                    if pg_num {
                        cells.push(LCell { col, ch: 'B', attrs: shown_attrs(&st), el: i });
                        pos += m.width(&st.font, sz, 'B');
                        col += 1;
                    }
                    let lh = st_line_height(&st, sz);
                    if lh > max_h {
                        max_h = lh;
                    }
                    max_sz = max_sz.max(sz);
                    i += 1;
                    if is_space || ch == '-' || ch == '\u{2014}' || ch == '\u{2013}' || ch == '/' && false {
                        last_break = Some((i, cells.len(), caret.len(), st.clone()));
                    }
                }
                El::Code(c) => {
                    caret.push((col, pos));
                    if crate::fmt::NumState::cares(c) {
                        num_codes.insert(i, page);
                    }
                    match c {
                        Code::TblDef { .. } | Code::Row | Code::Cell | Code::TblOff if i >= pre_end => {
                            // a new cell/row starts: end this line before it
                            caret.pop();
                            term = LineEnd::Cell;
                            break;
                        }
                        Code::TblDef { .. } | Code::Row | Code::Cell | Code::TblOff => {}
                        Code::ColOn | Code::ColOff if i >= pre_end => {
                            // columns switch on/off: end this line before it
                            caret.pop();
                            term = LineEnd::Cell;
                            break;
                        }
                        Code::ColOn | Code::ColOff => {}
                        Code::ColDef { kind, cols } => coldef = Some((*kind, cols.clone())),
                        Code::HRt => {
                            i += 1;
                            term = LineEnd::Hard;
                            break;
                        }
                        Code::HPg => {
                            i += 1;
                            term = LineEnd::HardPage;
                            break;
                        }
                        Code::HardSpace => {
                            let sz = size_for(st.attrs, st.font.size_cpt);
                            let w = m.width(&st.font, sz, ' ');
                            cells.push(LCell { col, ch: ' ', attrs: st.attrs, el: i });
                            pos += w;
                            col += 1;
                        }
                        Code::HardHyphen => {
                            let sz = size_for(st.attrs, st.font.size_cpt);
                            let w = m.width(&st.font, sz, '-');
                            cells.push(LCell { col, ch: '-', attrs: st.attrs, el: i });
                            pos += w;
                            col += 1;
                        }
                        Code::SoftHyphen | Code::Fmt(crate::fmt::Fmt::ISRt) => {
                            // break opportunity, invisible unless at line end
                            last_break = Some((i + 1, cells.len(), caret.len(), st.clone()));
                        }
                        Code::Fmt(crate::fmt::Fmt::Adv(a, v)) if matches!(a, crate::fmt::Adv::Left | crate::fmt::Adv::Right | crate::fmt::Adv::ToPos) => {
                            let np = match a {
                                crate::fmt::Adv::Left => pos - v,
                                crate::fmt::Adv::Right => pos + v,
                                _ => *v,
                            }
                            .max(0);
                            // the screen has one cell per character: an advance right
                            // leaves its width of cells free, one to a position farther
                            // on goes there; nothing goes back over characters already
                            // shown (the printed position of proportional text lags
                            // behind the cells, so a column worked out from it would)
                            col = match a {
                                crate::fmt::Adv::Right => col + (v + COL_WPU / 2) / COL_WPU,
                                _ => col.max((np + COL_WPU / 2) / COL_WPU),
                            };
                            pos = np;
                        }
                        Code::Fmt(crate::fmt::Fmt::Ovrstk(s)) => {
                            // the text screen shows the last character (as 5.1);
                            // the widest one, in its own size, sets the room
                            let w = crate::ovrstk::chars(s, st.attrs).into_iter().map(|(c, a)| m.width(&st.font, size_for(a, st.font.size_cpt), c)).max().unwrap_or(0);
                            let (ch, a) = crate::ovrstk::last(s, st.attrs);
                            let mut last = st.clone();
                            last.attrs = a;
                            cells.push(LCell { col, ch, attrs: shown_attrs(&last), el: i });
                            pos += w;
                            col += 1;
                        }
                        Code::Fmt(f @ (crate::fmt::Fmt::InsertPgNum(_) | crate::fmt::Fmt::PgNum { op: crate::fmt::NumOp::Disp, .. })) => {
                            // the number(s) as they are here: the codes
                            // before this one, each on the page it was met on
                            let sz = size_for(st.attrs, st.font.size_cpt);
                            let mut ns = crate::fmt::NumState::start(doc);
                            for (&k, &pg) in num_codes.range(..i) {
                                if let El::Code(c) = &els[k] {
                                    ns.apply(c, pg);
                                }
                            }
                            let shown = match f {
                                crate::fmt::Fmt::InsertPgNum(style) => ns.fill(style, page),
                                crate::fmt::Fmt::PgNum { which, .. } => ns.text(*which, page),
                                _ => String::new(),
                            };
                            for d in shown.chars() {
                                cells.push(LCell { col, ch: d, attrs: shown_attrs(&st), el: i });
                                pos += m.width(&st.font, sz, d);
                                col += 1;
                            }
                        }
                        Code::Fmt(crate::fmt::Fmt::Counter { op: crate::counters::CountOp::Disp, .. } | crate::fmt::Fmt::FileName { .. }) => {
                            // a counter or the file name: its text, wrapping as typed text
                            let sz = size_for(st.attrs, st.font.size_cpt);
                            let text = crate::counters::code_text(doc, &counted, i, c).unwrap_or_default();
                            let w: i32 = text.chars().map(|d| m.width(&st.font, sz, d)).sum();
                            if pos + w > rm_limit && !cells.is_empty() {
                                if let Some((bi, cl, kl, snap)) = last_break.take() {
                                    cells.truncate(cl);
                                    caret.truncate(kl);
                                    st = snap;
                                    i = bi;
                                    term = LineEnd::Soft;
                                    break;
                                }
                            }
                            for d in text.chars() {
                                cells.push(LCell { col, ch: d, attrs: shown_attrs(&st), el: i });
                                pos += m.width(&st.font, sz, d);
                                col += 1;
                            }
                        }
                        Code::Fmt(crate::fmt::Fmt::BarCode(d)) => {
                            // [Bar Code]: blank room as wide as the bars, the line as tall as they are
                            let w = crate::barcode::width(d);
                            if pos + w > rm_limit && !cells.is_empty() {
                                if let Some((bi, cl, kl, snap)) = last_break.take() {
                                    cells.truncate(cl);
                                    caret.truncate(kl);
                                    st = snap;
                                    i = bi;
                                    term = LineEnd::Soft;
                                    break;
                                }
                            }
                            let ncols = ((w + COL_WPU / 2) / COL_WPU).max(1);
                            for k in 0..ncols {
                                cells.push(LCell { col: col + k, ch: '\u{a0}', attrs: st.attrs, el: i });
                            }
                            pos += w;
                            col += ncols;
                            max_sz = max_sz.max((crate::barcode::TALL * 5 / 4 * 6) as u32);
                            max_h = max_h.max(crate::barcode::TALL * 3 / 2);
                        }
                        Code::Note { .. } => {
                            // the number in its style (superscript, unless
                            // the options say otherwise)
                            let mut a = st.attrs;
                            for e in note_marks.get(&i).map(|v| v.as_slice()).unwrap_or(&[]) {
                                match e {
                                    El::Code(Code::AttrOn(x)) => a.set(*x, true),
                                    El::Code(Code::AttrOff(x)) => a.set(*x, false),
                                    El::Ch(d) => {
                                        let w = m.width(&st.font, size_for(a, st.font.size_cpt), *d);
                                        cells.push(LCell { col, ch: *d, attrs: a, el: i });
                                        pos += w;
                                        col += 1;
                                    }
                                    _ => {}
                                }
                            }
                        }
                        Code::Tab | Code::Indent | Code::DblIndent | Code::Fmt(crate::fmt::Fmt::HardTab(_) | crate::fmt::Fmt::DecTab) => {
                            if let Some(sg) = seg.take() {
                                finish_seg(&sg, &mut cells, &mut caret, &mut pos, &mut col);
                            }
                            let base = if st.tabs.relative { st.left } else { 0 };
                            let stop = st.tabs.stops.iter().map(|t| (t.pos + base, t.kind, t.dot_leader)).find(|&(p, _, _)| p > pos);
                            let (next, kind, leader) = stop.unwrap_or((pos + 600, TabKind::Left, false));
                            let next = next.min(rm_limit.max(pos));
                            let tcol = (next + COL_WPU / 2) / COL_WPU;
                            let kind = match c {
                                Code::Tab => kind,
                                Code::Fmt(f) => f.tab_kind().unwrap_or(kind),
                                _ => TabKind::Left,
                            };
                            // Math On: tab stops align numbers on the decimal point
                            let kind = if math_on && matches!(c, Code::Tab) { TabKind::Decimal } else { kind };
                            tab_kinds.push((i, kind));
                            if kind == TabKind::Left {
                                pos = next;
                                col = col.max(tcol);
                            } else {
                                let k = match kind {
                                    TabKind::Center => SegKind::Center,
                                    TabKind::Right => SegKind::Right,
                                    _ => SegKind::Decimal,
                                };
                                seg = Some(Seg {
                                    fc: cells.len(),
                                    fk: caret.len() - 1,
                                    start_pos: pos,
                                    start_col: col,
                                    kind: k,
                                    target: next,
                                    tcol,
                                    dec: None,
                                    leader: leader && matches!(c, Code::Tab),
                                    dots: st.fx.dot_leader,
                                    el: i,
                                });
                            }
                            if matches!(c, Code::Indent | Code::DblIndent) && indent_left.is_none_or(|l| l < next) {
                                indent_left = Some(next);
                                if matches!(c, Code::DblIndent) {
                                    indent_right = Some(next - lm.min(next));
                                }
                            }
                            last_break = Some((i + 1, cells.len(), caret.len() + 0, st.clone()));
                        }
                        Code::MarRel => {
                            let base = if st.tabs.relative { st.left } else { 0 };
                            let prev = st
                                .tabs
                                .stops
                                .iter()
                                .rev()
                                .map(|t| t.pos + base)
                                .find(|&p| p < pos)
                                .unwrap_or(0)
                                .max(0);
                            pos = prev;
                            col = prev / COL_WPU;
                        }
                        Code::GBox(b) if b.anchor == crate::gfx::Anchor::Char => {
                            gx.visit(i, c);
                            let (w, h, ncols, label) = gx.char_box(doc, i, b, m);
                            if pos + w > rm_limit && !cells.is_empty() {
                                if let Some((bi, cl, kl, snap)) = last_break.take() {
                                    cells.truncate(cl);
                                    caret.truncate(kl);
                                    st = snap;
                                    i = bi;
                                    term = LineEnd::Soft;
                                    break;
                                }
                            }
                            let lab: Vec<char> = format!("[{label}]").chars().collect();
                            for k in 0..ncols as usize {
                                let ch = if k + 1 == ncols as usize && ncols > 1 { ']' } else { lab.get(k).copied().unwrap_or(' ') };
                                cells.push(LCell { col: col + k as i32, ch, attrs: st.attrs, el: i });
                            }
                            pos += w;
                            col += ncols;
                            let desc = (st.font.size_cpt as i32 * 12 / 72) / 5;
                            max_h = max_h.max(h + desc);
                        }
                        Code::GBox(_) | Code::BoxOpt(_) | Code::BoxNewNum(..) | Code::Fmt(crate::fmt::Fmt::Counter { .. }) => gx.visit(i, c),
                        Code::Center | Code::FlushRight | Code::FlushRightDot => {
                            if let Some(sg) = seg.take() {
                                finish_seg(&sg, &mut cells, &mut caret, &mut pos, &mut col);
                            }
                            let (k, target, tcol) = if matches!(c, Code::Center) {
                                (SegKind::Center, (lm + rm_limit) / 2, (lm_col + rm_col) / 2)
                            } else {
                                (SegKind::Right, rm_limit, rm_col)
                            };
                            let leader = matches!(c, Code::FlushRightDot);
                            seg = Some(Seg { fc: cells.len(), fk: caret.len() - 1, start_pos: pos, start_col: col, kind: k, target, tcol, dec: None, leader, dots: st.fx.dot_leader, el: i });
                        }
                        Code::Fmt(crate::fmt::Fmt::EndCenter) => {
                            if let Some(sg) = seg.take() {
                                finish_seg(&sg, &mut cells, &mut caret, &mut pos, &mut col);
                                seg_ended = true;
                            }
                        }
                        Code::Unknown { name, .. } if name == crate::notes::NUM_NAME && !doc.note_label.is_empty() => {
                            // [Note Num] on the editing screen of a note: its number
                            let sz = size_for(st.attrs, st.font.size_cpt);
                            for d in doc.note_label.chars() {
                                cells.push(LCell { col, ch: d, attrs: shown_attrs(&st), el: i });
                                pos += m.width(&st.font, sz, d);
                                col += 1;
                            }
                        }
                        Code::DateCode(f) => {
                            // [Date]: today's date (and time) in its format
                            let german = matches!(st.fx.lang.as_str(), "DE" | "SD") || GERMAN_DATES.load(std::sync::atomic::Ordering::Relaxed);
                            let sz = size_for(st.attrs, st.font.size_cpt);
                            for d in crate::menus::format_date(f, german).chars() {
                                let w = m.width(&st.font, sz, d);
                                cells.push(LCell { col, ch: d, attrs: shown_attrs(&st), el: i });
                                pos += w;
                                col += 1;
                            }
                        }
                        Code::Mark(Mark::Ref { text, .. }) => {
                            // the referenced number is shown in the text
                            let t = if text.is_empty() { "?" } else { text.as_str() };
                            let sz = size_for(st.attrs, st.font.size_cpt);
                            for d in t.chars() {
                                let w = m.width(&st.font, sz, d);
                                cells.push(LCell { col, ch: d, attrs: shown_attrs(&st), el: i });
                                pos += w;
                                col += 1;
                            }
                        }
                        Code::Merge(_) | Code::MathOp(_) => {
                            // merge codes / math operators show as text-like codes
                            let sz = size_for(st.attrs, st.font.size_cpt);
                            let icon = mroles.as_ref().is_some_and(|r| r[i] == crate::merge::role::ICON);
                            for ch in if icon { crate::merge::ICON.to_string() } else { crate::merge::screen_text(c) }.chars() {
                                let w = m.width(&st.font, sz, ch);
                                cells.push(LCell { col, ch, attrs: st.attrs, el: i });
                                pos += w;
                                col += 1;
                            }
                            if matches!(c, Code::Merge(_)) {
                                last_break = Some((i + 1, cells.len(), caret.len(), st.clone()));
                            }
                        }
                        Code::Math(on) => math_on = *on,
                        Code::LineSpacing(s) => {
                            // the spacing in effect at the end of a line is
                            // the line's own (as 5.1 prints "…text[Ln
                            // Spacing:1][HRt]" single spaced)
                            if st.spacing > 0 {
                                max_h = (max_h as i64 * *s as i64 / st.spacing as i64) as i32;
                            }
                            apply_code(&mut st, c);
                        }
                        Code::Fmt(crate::fmt::Fmt::DropCap { lines, margin }) => drop_pending = Some((*lines, *margin)),
                        other => apply_code(&mut st, other),
                    }
                    i += 1;
                }
            }
        }
        if i >= n && term == LineEnd::Eof {
            // cursor can sit at the very end
        }
        // caret entry for the end position
        caret.push((col, pos));
        let had_seg = seg.is_some() || seg_ended;
        let line_just = first_just.unwrap_or(st.just);
        if let Some(sg) = seg.take() {
            // the end caret belongs to the segment too
            let before = (col, pos);
            let whole = cell_dec && sg.fc == 0 && sg.fk == 0;
            finish_seg(&sg, &mut cells, &mut caret, &mut pos, &mut col);
            if let (true, Some(k)) = (whole, caret.first_mut()) {
                // (the place in front of the first character moves too)
                k.0 += col - before.0;
                k.1 += pos - before.1;
            }
        }
        let shift_seg = |cells: &mut Vec<LCell>, caret: &mut Vec<(i32, i32)>, from_c: usize, from_k: usize, dpos: i32, dcol: i32| {
            for c in cells.iter_mut().skip(from_c) {
                c.col += dcol;
            }
            for k in caret.iter_mut().skip(from_k + 1) {
                k.0 += dcol;
                k.1 += dpos;
            }
        };
        if had_seg {
        } else if matches!(line_just, Justify::Center | Justify::Right) && !cells.is_empty() {
            // trailing spaces don't count
            let mut used_cols = 0;
            for c in cells.iter().rev() {
                if c.ch != ' ' {
                    used_cols = c.col - lm_col + 1;
                    break;
                }
            }
            let free = (rm_col - lm_col) - used_cols;
            if free > 0 {
                let d = if line_just == Justify::Center { free / 2 } else { free };
                shift_seg(&mut cells, &mut caret, 0, 0, d * COL_WPU, d);
                // shift caret[0] too
                if let Some(k) = caret.first_mut() {
                    k.0 += d;
                    k.1 += d * COL_WPU;
                }
            } else if let Some(last) = cells.iter().rev().find(|c| c.ch != ' ') {
                // more characters than screen columns (small print, a long
                // [Date]): centred or flush right by its width on paper
                let end = caret.get(last.el + 1 - line_start).map_or(pos, |k| k.1);
                let room = rm_limit - end;
                if room > 0 {
                    let d = if line_just == Justify::Center { room / 2 } else { room };
                    shift_seg(&mut cells, &mut caret, 0, 0, d, 0);
                    if let Some(k) = caret.first_mut() {
                        k.1 += d;
                    }
                }
            }
        }

        // a line that holds nothing but horizontal graphics lines on the
        // baseline is as high as the thickest of them (as 5.1 prints it:
        // lines on lines of their own stack into one bar)
        if cells.is_empty() && in_cell.is_none() && tbl.is_none() {
            let bar = els[line_start..i.min(n)]
                .iter()
                .filter_map(|e| match e {
                    El::Code(Code::GLine(g)) if !g.vertical && g.valign == 0 => Some(g.width.max(1) + 2 * g.space.max(0)),
                    _ => None,
                })
                .max();
            if let Some(h) = bar {
                max_h = h;
            }
        }
        // Pagination
        // Format: Printer Functions — leading adjustment ([SRt] / [HRt] lines)
        let height = max_h
            + match term {
                LineEnd::Soft => st.fx.leading.0,
                LineEnd::Hard | LineEnd::HardPage => st.fx.leading.1,
                _ => 0,
            }
            // [Para Spacing]: room after the last line of a paragraph
            + match term {
                LineEnd::Hard if in_cell.is_none() && st.fx.par_spacing != 100 => (max_h as i64 * (st.fx.par_spacing as i64 - 100) / 100).max(-(max_h as i64) / 2) as i32,
                _ => 0,
            };
        if y + height > st.page_h - st.bottom && !lines.is_empty() && y > st.top {
            if let Some(prev) = lines.last_mut() {
                if prev.break_after.is_none() {
                    prev.break_after = Some(PageBreak::Soft);
                }
            }
            page += 1;
            y = st.top;
        }
        if doc_rtl {
            // paragraph direction, cached per paragraph start
            let mut ps = line_start.min(els.len());
            while ps > 0 && !matches!(els[ps - 1], El::Code(Code::HRt | Code::HPg | Code::Cell | Code::Row | Code::TblDef { .. } | Code::TblOff)) {
                ps -= 1;
            }
            let rtl = match rtl_para_cache {
                Some((p, r)) if p == ps => r,
                _ => {
                    let r = crate::bidi::para_is_rtl(els, ps);
                    rtl_para_cache = Some((ps, r));
                    r
                }
            };
            let b = crate::bidi::Bounds { lm_col, rm_col, lm, rm: rm_limit };
            crate::bidi::reorder_line(&mut cells, &mut caret, line_start, rtl, &b);
        }
        let line = Line {
            tall: (max_sz as i64 * 12 / 72) as i32,
            start: line_start,
            end: i,
            term,
            cells,
            caret,
            page,
            y,
            height,
            break_after: if term == LineEnd::HardPage { Some(PageBreak::Hard) } else { None },
            tab_kinds,
            right: rm_limit,
            hyph: hyph_end,
        };
        lines.push(line);
        // drop cap: one line less beside the letter
        if !std::mem::take(&mut drop_new) {
            drop_rows.0 = drop_rows.0.saturating_sub(1);
        }
        if term != LineEnd::Soft {
            drop_pending = None;
        }
        drop_run = None;
        para_first = term != LineEnd::Soft;
        if term == LineEnd::Cell {
            drop_rows.0 = 0;
        }
        let mut row_grows = true;
        {
            let li = lines.len() - 1;
            line_col.push(colrun.as_ref().map(|r| r.line_col()));
            let par = if tbl.is_none() { colrun.as_mut().filter(|r| r.parallel()) } else { None };
            let desc = (st.font.size_cpt as i32 * 12 / 72) / 5;
            gx.record_char_boxes(doc, &lines[li], li, desc, m);
            let v = match tbl.as_mut() {
                _ if par.is_some() => par.unwrap().next_vrow(),
                Some(t) if t.col.is_some() => {
                    if t.limit > 0 && t.cell_lines >= t.limit {
                        // a single-line row, a row of fixed height: what
                        // does not fit is not shown
                        lines[li].cells.clear();
                        row_grows = false;
                        t.row_base + t.limit - 1
                    } else {
                        let v = t.row_base + t.cell_lines;
                        t.cell_lines += 1;
                        // (the cells of a row stand side by side: the
                        // page goes down only where a cell makes the row
                        // taller)
                        row_grows = t.cell_lines > t.row_max;
                        t.row_max = t.row_max.max(t.cell_lines);
                        v
                    }
                }
                _ if gx_right.is_some() => gx_right.unwrap().0,
                _ => {
                    let v = next_vrow;
                    next_vrow += 1;
                    v
                }
            };
            ensure(&mut vrows, v);
            if let VRow::Lines(ls) = &mut vrows[v] {
                ls.push(li);
            }
            line_vrow.push(v);
            // the left part of a row beside a graphics box: the right
            // part follows on the same row
            if let Some((a, b)) = gx_left.filter(|_| tbl.is_none() && i < n) {
                gx_second = Some((a, b, v, height));
            }
        }
        if gx_second.is_none() && row_grows {
            let h = gx_right.map_or(height, |(_, h0)| h0.max(height));
            y += h;
            gx.consume(h, page);
        }
        if tbl.is_none() {
            let cx = crate::gfx::Ctx { left: st.left, right: st.right, top: st.top, bottom: st.bottom, page_w: st.page_w, page_h: st.page_h, page, y, vrow: Some(next_vrow), line: lines.len() };
            gx.activate_range(doc, line_start..i, &cx, m);
        }
        if term == LineEnd::HardPage {
            page += 1;
            y = st.top;
            if let Some(r) = colrun.as_mut() {
                r.column_break();
            }
        }
        if matches!(term, LineEnd::Hard | LineEnd::HardPage) {
            indent_left = None;
            indent_right = None;
        }
        if i >= n && term != LineEnd::Hard && term != LineEnd::HardPage {
            if let Some(mut t) = tbl.take() {
                finish_row(&mut t, &mut next_vrow, &mut vrows, BorderKind::Bottom);
            }
            break;
        }
        if i >= n && matches!(term, LineEnd::Hard | LineEnd::HardPage) {
            // empty last line after a final HRt
            let (lm, rm) = colrun.as_mut().map(|r| r.edges(n, col_hints)).unwrap_or((st.left, st.page_w - st.right));
            // (a new paragraph: paragraph margin and first line indent)
            let (lm, rm) = if tbl.is_none() { ((lm + st.fx.par_left + st.fx.first_indent).max(0), rm - st.fx.par_right) } else { (lm, rm) };
            let pos = lm;
            let col = lm / COL_WPU;
            if y + st_line_height(&st, st.font.size_cpt) > st.page_h - st.bottom && y > st.top {
                if let Some(prev) = lines.last_mut() {
                    if prev.break_after.is_none() {
                        prev.break_after = Some(PageBreak::Soft);
                    }
                }
                page += 1;
                y = st.top;
            }
            lines.push(Line {
                tall: 0,
                start: n,
                end: n,
                term: LineEnd::Eof,
                cells: vec![],
                caret: vec![(col, pos)],
                page,
                y,
                height: st_line_height(&st, st.font.size_cpt),
                break_after: None,
                tab_kinds: vec![],
                right: rm,
                hyph: false,
            });
            if let Some(mut t) = tbl.take() {
                finish_row(&mut t, &mut next_vrow, &mut vrows, BorderKind::Bottom);
            }
            line_col.push(colrun.as_ref().map(|r| r.line_col()));
            let v = match colrun.as_mut() {
                Some(r) if r.parallel() => r.next_vrow(),
                _ => next_vrow,
            };
            ensure(&mut vrows, v);
            if let VRow::Lines(ls) = &mut vrows[v] {
                ls.push(lines.len() - 1);
            }
            line_vrow.push(v);
            break;
        }
        // Safety: a line must consume at least one element.
        if i == line_start {
            i += 1;
        }
    }
    if lines.is_empty() {
        let col = st.left / COL_WPU;
        lines.push(Line {
            tall: 0,
            start: 0,
            end: 0,
            term: LineEnd::Eof,
            cells: vec![],
            caret: vec![(col, st.left)],
            page: 1,
            y: st.top,
            height: st_line_height(&st, st.font.size_cpt),
            break_after: None,
            tab_kinds: vec![],
            right: st.page_w - st.right,
            hyph: false,
        });
        vrows = vec![VRow::Lines(vec![0])];
        line_vrow = vec![0];
        line_col = vec![None];
    }
    // vertical alignment in table cells: the lines of a cell that is
    // lower than its row move down, by whole lines
    for (first, base, va) in va_cells {
        let n = (first..lines.len()).take_while(|&li| line_vrow[li] == base + (li - first)).count();
        let rows = vrows[base.min(vrows.len())..].iter().take_while(|v| matches!(v, VRow::Lines(_))).count();
        let free = rows.saturating_sub(n);
        let off = if va == VAlign::Center { free / 2 } else { free };
        if n == 0 || off == 0 {
            continue;
        }
        for li in (first..first + n).rev() {
            let v = line_vrow[li];
            if let VRow::Lines(ls) = &mut vrows[v] {
                ls.retain(|x| *x != li);
            }
            if let VRow::Lines(ls) = &mut vrows[v + off] {
                let at = ls.partition_point(|x| *x < li);
                ls.insert(at, li);
            }
            line_vrow[li] = v + off;
        }
    }
    let _ = page;
    vrows.retain(|v| !matches!(v, VRow::Lines(ls) if ls.is_empty()) || true);
    let l = Layout {
        pages: 1,
        lines,
        page_hf: vec![],
        page_notes: vec![],
        note_nums,
        vrows,
        tables,
        line_vrow,
        vrow_y: vec![],
        vrow_page: vec![],
        drows: vec![],
        vrow_drow: vec![],
        line_col,
        col_blocks,
        hyph_ask,
        page_paper: vec![],
        boxes: std::mem::take(&mut gx.boxes),
        tbl_repeats: vec![],
        wide_cols: 0,
        num_codes: Default::default(),
    };
    let mut l = l;
    l.wide_cols = l
        .lines
        .iter()
        .filter(|ln| ln.cells.iter().any(|c| crate::cjk::is_wide(c.ch)))
        .filter_map(|ln| ln.cells.iter().map(|c| c.col + if crate::cjk::is_wide(c.ch) { 2 } else { 1 }).max())
        .max()
        .unwrap_or(0);
    l
}

/// Total height of a block of nested text (note, header) laid out with the
/// document's page setup.
pub fn block_height(doc: &Document, els: &[El], m: &dyn Metrics) -> i32 {
    block_line_heights(doc, els, m).iter().sum()
}

/// … and the heights of its lines (`line_slots`).
pub fn block_line_heights(doc: &Document, els: &[El], m: &dyn Metrics) -> Vec<i32> {
    let mut d = Document::new();
    d.init = doc.init.clone();
    d.opts = doc.opts.clone();
    d.file_path = doc.file_path.clone();
    d.init.page_height = i32::MAX / 4;
    // Nested blocks never contain notes/headers, so a plain layout is fine;
    // avoid recursion through paginate by laying out a copy without them.
    d.els = els.iter().filter(|e| !matches!(e, El::Code(Code::Note { .. } | Code::HeadFoot { .. }))).cloned().collect();
    let l = layout(&d, m);
    line_slots(&l, block_lines(&l)).iter().map(|s| s.1).collect()
}

/// How many lines of a laid-out nested text count: the empty line after a
/// trailing HRt does not.
pub fn block_lines(l: &Layout) -> usize {
    let n = l.lines.len();
    if n > 1 && l.lines.last().is_some_and(|x| x.start == x.end) { n - 1 } else { n }
}

/// The room each of the first `n` lines of a laid-out nested text (a
/// note, a header …) takes, as (top, height): its visual row from its top
/// to the top of the next one, the first from where the text starts, the
/// last to where it ends — so that the lines of a table and the spacing
/// around its text (and paragraph borders) take their room there as in
/// the text.  Lines side by side (the cells of a row) share it: the last
/// of them has the height, the others none.  Lines in text columns: each
/// its own height.
pub fn line_slots(l: &Layout, n: usize) -> Vec<(i32, i32)> {
    let lines = &l.lines[..n.min(l.lines.len())];
    let Some(first) = lines.first() else { return vec![] };
    let vr: Vec<Option<usize>> = (0..lines.len()).map(|k| l.line_vrow.get(k).copied().filter(|v| *v < l.vrow_y.len())).collect();
    let down = (1..lines.len()).all(|k| match (vr[k - 1], vr[k]) {
        (Some(a), Some(b)) => b >= a && l.vrow_y[b] >= l.vrow_y[a],
        _ => false,
    });
    if !down || vr.iter().any(|v| v.is_none()) {
        return lines.iter().map(|x| (x.y, x.height)).collect();
    }
    let vr: Vec<usize> = vr.into_iter().flatten().collect();
    let start = l.vrow_y.first().copied().unwrap_or(first.y).min(first.y);
    let mut end = lines.iter().map(|x| x.y + x.height).max().unwrap_or(start);
    // (the line below a table at the end of the text)
    for (v, row) in l.vrows.iter().enumerate() {
        if let (VRow::Border { table, kind, row }, Some(&y)) = (row, l.vrow_y.get(v)) {
            end = end.max(y + l.tables[*table].border_height(*kind, *row));
        }
    }
    let top = |k: usize| if vr[k] == vr[0] { start } else { l.vrow_y[vr[k]] };
    (0..lines.len())
        .map(|k| {
            if k + 1 < lines.len() && vr[k + 1] == vr[k] {
                return (top(k), 0);
            }
            let bottom = (k + 1..lines.len()).map(top).next().unwrap_or(end);
            (top(k), (bottom - top(k)).max(0))
        })
        .collect()
}

/// Space between header/footer and body text (WP: 0.16").
pub const HF_GAP: i32 = 192;
/// Setup: German month and day names in `[Date]` codes (where no
/// `[Lang]` says otherwise).
pub static GERMAN_DATES: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Footnote separator: blank line + 2" rule.
pub const NOTE_SEP: i32 = 300;

/// What pagination knows of a footnote.
struct NoteDim {
    /// Heights of its lines as it prints.
    lines: Vec<i32>,
    /// Room below it, up to the next note.
    between: i32,
    /// "Amount of Note to Keep Together".
    keep: i32,
    /// Height of a continued message (0: none are printed).
    msg: i32,
}

/// Notes placed by `FootArea::fit`.
#[derive(Default)]
struct NoteFit {
    pieces: Vec<NotePiece>,
    /// Height of the pieces, with their messages and the room between notes.
    used: i32,
    /// What is left for the following pages: (note, first line).
    carry: Vec<(usize, usize)>,
}

/// The footnotes at the foot of the page being filled, and what goes on
/// to the following pages of the footnotes that were split.
#[derive(Default)]
struct FootArea {
    dims: std::collections::HashMap<usize, NoteDim>,
    /// Height of the footnotes of this page, separator included.
    h: i32,
    carry: Vec<(usize, usize)>,
    /// A note was split on this page: nothing more goes on it.
    full: bool,
    pages: Vec<Vec<NotePiece>>,
}

impl FootArea {
    fn whole(&self, k: usize) -> i32 {
        self.dims.get(&k).map_or(0, |d| d.lines.iter().sum::<i32>() + d.between)
    }

    /// Place `items` (note, first line) in `avail` of height.  A note that
    /// does not fit whole is split when at least the amount to keep
    /// together fits (the continuation of a note needs no such amount);
    /// the notes after a split one go to the following page.  None: they
    /// do not fit — unless `forced`, which places what fits; `progress`
    /// places one line at least (the notes carried to a new page).
    fn fit(&self, items: &[(usize, usize)], avail: i32, forced: bool, progress: bool) -> Option<NoteFit> {
        let mut f = NoteFit::default();
        for (i, &(k, from)) in items.iter().enumerate() {
            let Some(d) = self.dims.get(&k) else { continue };
            if !f.carry.is_empty() {
                f.carry.push((k, from));
                continue;
            }
            let n = d.lines.len();
            let from = from.min(n);
            let above = if from > 0 { d.msg } else { 0 };
            let rest: i32 = d.lines[from..].iter().sum();
            // (the room below the last note may hang over)
            if f.used + above + rest <= avail || n - from == 0 {
                f.pieces.push(NotePiece { el: k, from, to: n, last: true });
                f.used += above + rest + d.between;
                continue;
            }
            // the lines that fit with the continued message below them
            let (mut take, mut h) = (0, above);
            while from + take + 1 < n && f.used + h + d.lines[from + take] + d.msg <= avail {
                h += d.lines[from + take];
                take += 1;
            }
            let (mut need, mut kept) = (0, 0);
            if from == 0 {
                while need < n && kept < d.keep {
                    kept += d.lines[need];
                    need += 1;
                }
            }
            if take < need.max(1) {
                if !forced {
                    return None;
                }
                if take == 0 && progress && i == 0 {
                    if from + 1 == n {
                        f.pieces.push(NotePiece { el: k, from, to: n, last: true });
                        f.used += above + rest + d.between;
                        continue;
                    }
                    take = 1;
                    h = above + d.lines[from];
                }
            }
            if take > 0 {
                f.pieces.push(NotePiece { el: k, from, to: from + take, last: false });
                f.used += h + d.msg;
            }
            f.carry.push((k, from + take));
        }
        Some(f)
    }

    fn new_page(&mut self) {
        self.pages.push(vec![]);
        self.h = 0;
        self.full = false;
    }

    /// The first row of a page is about to be placed: what was left of
    /// the footnotes of the pages before comes first, in `avail` of height
    /// (the page's room less its first row).
    fn start_page(&mut self, avail: i32) {
        if self.carry.is_empty() || self.h > 0 {
            return;
        }
        let items = std::mem::take(&mut self.carry);
        let f = self.fit(&items, avail - NOTE_SEP, true, true).unwrap_or_default();
        self.add(f);
    }

    /// Notes placed on this page.
    fn add(&mut self, f: NoteFit) {
        if !f.pieces.is_empty() {
            if self.h == 0 {
                self.h = NOTE_SEP;
            }
            self.h += f.used;
            if let Some(p) = self.pages.last_mut() {
                p.extend(f.pieces);
            }
        }
        self.full |= !f.carry.is_empty();
        self.carry.extend(f.carry);
    }
}

/// Pass 2: assign pages and vertical positions (per visual row),
/// honouring T/B margins, headers, footers and footnotes.
fn paginate(doc: &Document, l: &mut Layout, m: &dyn Metrics) {
    // Widow/orphan protection, block protect and conditional end of page:
    // rows that must stay on the page of the row before them.  A pass that
    // would separate them reports where the page should break instead, and
    // pagination is redone with that break forced.
    let keep = crate::fmtlayout::keep_with_prev(doc, l);
    let mut forced: std::collections::HashSet<usize> = Default::default();
    for _ in 0..l.vrows.len() + 1 {
        match paginate_pass(doc, l, m, &keep, &forced) {
            Some(b) if forced.insert(b) => {}
            _ => break,
        }
    }
}

fn paginate_pass(doc: &Document, l: &mut Layout, m: &dyn Metrics, keep: &[bool], forced: &std::collections::HashSet<usize>) -> Option<usize> {
    let init = &doc.init;
    let mut paper: Option<crate::fmt::Paper> = None;
    let mut top = init.top;
    let mut bottom = init.bottom;
    for e in &doc.initial_codes {
        match e {
            El::Code(Code::TBMargin { top: t, bottom: b }) => {
                top = *t;
                bottom = *b;
            }
            El::Code(Code::Fmt(crate::fmt::Fmt::Paper(p))) => {
                if let Some(lb) = &p.labels {
                    top = lb.mt;
                    bottom = lb.mb;
                }
                paper = crate::pagex::set_paper(&paper, p)
            }
            El::Code(Code::Fmt(crate::fmt::Fmt::Subdivide(s))) => paper = crate::pagex::subdivide(init, &paper, *s),
            _ => {}
        }
    }
    let mut page_h;
    let mut page_paper: Vec<Option<crate::fmt::Paper>> = vec![];
    type Hf = [Option<(usize, Occurrence, i32)>; HF_KINDS];
    let mut hf: Hf = [None; HF_KINDS];
    let mut hf_cache: std::collections::HashMap<usize, i32> = Default::default();
    let note_ctx = crate::notes::Ctx::new(doc);
    let mut msg_cache: std::collections::HashMap<u32, i32> = Default::default();
    let mut foot = FootArea { pages: vec![vec![]], ..Default::default() };
    let mut page: u32 = 1;
    let mut page_hf: Vec<[Option<usize>; HF_KINDS]> = vec![];
    // [Header Sep], [Footer Sep]: the room between header and text, text
    // and footer
    let hf_sep = std::cell::Cell::new(crate::fmtpage::hf_sep_start(doc));
    let body_top = |hf: &Hf, page: u32, top: i32| {
        let h = hf[..2].iter().flatten().filter(|x| x.1.applies(page)).map(|x| x.2 + hf_sep.get()[0]).max().unwrap_or(0);
        top + h
    };
    let body_bottom = |hf: &Hf, page: u32, bottom: i32, page_h: i32| {
        let h = hf[2..4].iter().flatten().filter(|x| x.1.applies(page)).map(|x| x.2 + hf_sep.get()[1]).max().unwrap_or(0);
        page_h - bottom - h
    };
    let snap = |hf: &Hf| hf.map(|x| x.map(|x| x.0));
    let scan_codes = |range: std::ops::Range<usize>,
                      hf: &mut Hf,
                      hf_cache: &mut std::collections::HashMap<usize, i32>,
                      top: &mut i32,
                      bottom: &mut i32,
                      paper: &mut Option<crate::fmt::Paper>| {
        for k in range {
            if let El::Code(c) = &doc.els[k] {
                match c {
                    Code::HeadFoot { which, occ, els } => {
                        let w = (*which as usize).min(HF_KINDS - 1);
                        if *occ == Occurrence::Discontinue {
                            hf[w] = None;
                        } else {
                            // a watermark takes no room: it lies behind the text
                            let h = if w >= HF_WATERMARK as usize { 0 } else { *hf_cache.entry(k).or_insert_with(|| block_height(doc, els, m)) };
                            hf[w] = Some((k, *occ, h));
                        }
                    }
                    Code::TBMargin { top: t, bottom: b } => {
                        *top = *t;
                        *bottom = *b;
                    }
                    Code::Fmt(crate::fmt::Fmt::HfSep { footer, dist }) => {
                        let mut s = hf_sep.get();
                        s[*footer as usize] = *dist;
                        hf_sep.set(s);
                    }
                    Code::Fmt(crate::fmt::Fmt::Paper(p)) => {
                        if let Some(lb) = &p.labels {
                            *top = lb.mt;
                            *bottom = lb.mb;
                        }
                        *paper = crate::pagex::set_paper(paper, p);
                    }
                    Code::Fmt(crate::fmt::Fmt::Subdivide(s)) => *paper = crate::pagex::subdivide(init, paper, *s),
                    _ => {}
                }
            }
        }
    };
    let nv = l.vrows.len();
    // tables: for every visual row the table and row it belongs to (for a
    // border: the row that follows it), and where each table's header
    // rows start and end
    let mut vrow_tbl: Vec<Option<(usize, usize)>> = vec![None; nv];
    let mut tbl_top_v: std::collections::HashMap<usize, usize> = Default::default();
    let mut tbl_hdr_v: std::collections::HashMap<usize, usize> = Default::default();
    {
        let mut cur: Option<(usize, usize)> = None;
        for (v, vr) in l.vrows.iter().enumerate() {
            match vr {
                VRow::Border { table, kind, row } => {
                    vrow_tbl[v] = Some((*table, *row));
                    cur = (*kind != BorderKind::Bottom).then_some((*table, *row));
                    if *kind == BorderKind::Top {
                        tbl_top_v.insert(*table, v);
                    } else if *kind == BorderKind::Mid && *row == l.tables[*table].header_rows {
                        tbl_hdr_v.insert(*table, v);
                    }
                }
                VRow::Lines(_) => vrow_tbl[v] = cur,
                VRow::Gap(_) => {}
            }
        }
    }
    // rows of fixed height (Row Format): their visual rows share the room
    // for the text (`TableGeom::text_room`)
    let mut fixed_h: Vec<Option<i32>> = vec![None; nv];
    {
        let mut v = 0;
        while v < nv {
            let Some((t, r)) = vrow_tbl[v].filter(|_| matches!(l.vrows[v], VRow::Lines(_))) else {
                v += 1;
                continue;
            };
            let n = (v..nv).take_while(|&k| vrow_tbl[k] == Some((t, r)) && matches!(l.vrows[k], VRow::Lines(_))).count();
            if let Some(h) = l.tables[t].fx.row(r).height {
                let h = l.tables[t].text_room(r, h);
                for k in 0..n {
                    fixed_h[v + k] = Some(h / n as i32 + if k + 1 == n { h % n as i32 } else { 0 });
                }
                // a row lower than its line, spacing and one line of text:
                // 5.1 starts the next row that height below the top of
                // this one, its text over this one's; here the next row's
                // text starts no higher than where this one's ends (the
                // heights from which that is so are as in 5.1)
                let last = v + n - 1;
                if let (VRow::Lines(ls), Some(VRow::Border { table, kind, row })) = (&l.vrows[last], l.vrows.get(last + 1)) {
                    let text = ls.iter().map(|&li| l.lines[li].height).max().unwrap_or(0);
                    let need = text - l.tables[*table].border_height(*kind, *row);
                    fixed_h[last] = fixed_h[last].map(|f| f.max(need));
                }
            }
            v += n;
        }
    }
    let mut vrow_h = vec![0; nv];
    let border_pads = crate::borders::vrow_pads(doc, l);
    let mut tbl_repeats: Vec<TblRepeat> = vec![];
    let mut vrow_y = vec![0; nv];
    let mut vrow_page = vec![1; nv];
    let mut drows: Vec<DRow> = Vec::with_capacity(nv + 8);
    let mut vrow_drow = vec![0; nv];
    // codes on the first visual row apply to page 1
    if let Some(VRow::Lines(ls)) = l.vrows.first() {
        for &li in ls {
            let (s, e) = (l.lines[li].start, l.lines[li].end);
            scan_codes(s..e, &mut hf, &mut hf_cache, &mut top, &mut bottom, &mut paper);
        }
    }
    page_h = crate::fmtlayout::paper_height(init, &paper);
    let mut y = body_top(&hf, page, top);
    page_hf.push(snap(&hf));
    page_paper.push(paper.clone());
    let mut first_on_page = true;
    // newspaper columns being filled
    let mut flow: Option<crate::columns::Flow> = None;
    let mut page_first_v = 0usize;
    for v in 0..nv {
        let (height, hard_after, line_ids): (i32, bool, Vec<usize>) = match &l.vrows[v] {
            VRow::Lines(ls) => (
                ls.iter().map(|&li| l.lines[li].height).max().unwrap_or(0),
                // inside text columns [HPg] is a column break
                ls.iter().any(|&li| l.lines[li].term == LineEnd::HardPage && l.line_col.get(li).is_none_or(|c| c.is_none())),
                ls.clone(),
            ),
            VRow::Border { table, kind, row } => (l.tables[*table].border_height(*kind, *row), false, vec![]),

            VRow::Gap(h) => (*h, false, vec![]),
        };
        // room for the top and bottom line of a paragraph border
        let pad = border_pads.as_ref().and_then(|p| p.get(v)).copied().unwrap_or((0, 0));
        let height = fixed_h[v].unwrap_or(height) + pad.0 + pad.1;
        vrow_h[v] = height;
        if v > 0 {
            for &li in &line_ids {
                let (s, e) = (l.lines[li].start, l.lines[li].end);
                scan_codes(s..e, &mut hf, &mut hf_cache, &mut top, &mut bottom, &mut paper);
            }
            if first_on_page {
                page_h = crate::fmtlayout::paper_height(init, &paper);
                y = body_top(&hf, page, top);
                page_hf[page as usize - 1] = snap(&hf);
                page_paper[page as usize - 1] = paper.clone();
            }
        }
        let mut row_notes: Vec<(usize, usize)> = vec![];
        for &li in &line_ids {
            for k in l.lines[li].start..l.lines[li].end {
                if let El::Code(Code::Note { kind: NoteKind::Foot, els }) = &doc.els[k] {
                    // the note as it prints (its number in front, its line
                    // spacing) and the room up to the next note
                    foot.dims.entry(k).or_insert_with(|| {
                        let o = note_ctx.foot(k);
                        let msg = if o.continued { *msg_cache.entry(o.within).or_insert_with(|| block_height(doc, &crate::notes::cont_block(o, false), m)) } else { 0 };
                        NoteDim { lines: block_line_heights(doc, &crate::notes::foot_block(o, l.note_nums.get(&k).copied().unwrap_or(0), els), m), between: o.between, keep: o.keep, msg }
                    });
                    row_notes.push((k, 0));
                }
            }
        }
        // (footnotes are split outside text columns only)
        let cols = flow.is_some() || line_ids.iter().any(|&li| l.line_col.get(li).is_some_and(|c| c.is_some()));
        if first_on_page {
            foot.start_page(body_bottom(&hf, page, bottom, page_h) - y - height);
        }
        // where the text of the page must end: above its footnotes, those
        // of this row included — whole, or as much of the last one as must
        // stay with its reference
        let limit = {
            let room = body_bottom(&hf, page, bottom, page_h) - foot.h;
            let sep = if foot.h == 0 { NOTE_SEP } else { 0 };
            if cols {
                room - if row_notes.is_empty() { 0 } else { sep + row_notes.iter().map(|x| foot.whole(x.0)).sum::<i32>() }
            } else if foot.full || (!row_notes.is_empty() && foot.fit(&row_notes, room - sep - y - height, false, false).is_none()) {
                y - 1
            } else {
                room
            }
        };
        let overflow = y + height > limit;
        if overflow && !first_on_page && flow.is_none() {
            // keep-together rows: break before the first of them instead
            let mut b = v;
            while b > page_first_v && keep.get(b).copied().unwrap_or(false) {
                b -= 1;
            }
            if b > page_first_v && b < v && !forced.contains(&b) {
                return Some(b);
            }
        }
        let mut brk = (overflow || forced.contains(&v)) && !first_on_page;
        crate::columns::paginate_row(l, &line_ids, &mut flow, &mut y, height, limit, first_on_page, &mut brk);
        if brk {
            drows.push(DRow::Break(PageBreak::Soft));
            // mark on the last line before this row (for Reveal Codes [SPg])
            if let Some(prev) = (0..v).rev().find_map(|pv| match &l.vrows[pv] {
                VRow::Lines(ls) => ls.iter().max().copied(),
                _ => None,
            }) {
                if l.lines[prev].break_after.is_none() {
                    l.lines[prev].break_after = Some(PageBreak::Soft);
                }
            }
            page += 1;
            foot.new_page();
            page_h = crate::fmtlayout::paper_height(init, &paper);
            y = body_top(&hf, page, top);
            page_hf.push(snap(&hf));
            if let Some(f) = flow.as_mut() {
                f.new_page(y);
            }
            page_paper.push(paper.clone());
            foot.start_page(body_bottom(&hf, page, bottom, page_h) - y - height);
        }
        if first_on_page || vrow_page.get(v.wrapping_sub(1)).is_some_and(|p| *p != page) {
            page_first_v = v;
        }
        // a table continues on this page: room for its header rows
        let mut repeated = false;
        if v > 0 && (brk || first_on_page) && flow.is_none() {
            if let Some((t, row)) = vrow_tbl[v] {
                let n = l.tables[t].header_rows;
                let border = match &l.vrows[v] {
                    VRow::Border { kind, .. } => Some(*kind),
                    _ => None,
                };
                // (not in front of the header rows themselves, nor when
                // only the bottom line of the table is left)
                let wanted = n > 0
                    && match border {
                        None => row >= n,
                        Some(BorderKind::Mid) => row > n,
                        Some(_) => false,
                    };
                if let (true, Some(&first), Some(&end)) = (wanted, tbl_top_v.get(&t), tbl_hdr_v.get(&t)) {
                    // in front of a line between two rows that line closes
                    // the header rows, too
                    let last = if border.is_some() { end - 1 } else { end };
                    let h = vrow_y[last] + vrow_h[last] - vrow_y[first];
                    let room = body_bottom(&hf, page, bottom, page_h) - foot.h - y;
                    // (the header rows must stand on one page themselves
                    // and leave room for text below them)
                    if end < v && last > first && vrow_page[first] == vrow_page[last] && h > 0 && h + height <= room {
                        tbl_repeats.push(TblRepeat { table: t, page, y, first_v: first, last_v: last });
                        y += h;
                        repeated = true;
                    }
                }
            }
            // text of a table row at the top of the page (the row starts
            // here or goes on from the last page): its line again and its
            // top spacing in front of it, as in 5.1 (`page_lead`)
            if let (false, VRow::Lines(_), Some((t, row))) = (repeated, &l.vrows[v], vrow_tbl[v]) {
                y += l.tables[t].page_lead(row);
            }
            // a line between two rows at the top of the page: the bottom
            // spacing of the row above stays on the last page, its line and
            // the top spacing come here, as when a row is cut by the page
            // (5.1, measured with a bottom spacing of 0.1": the text of the
            // row at 1.11" as with none)
            if let (false, VRow::Border { table, kind: BorderKind::Mid, row }) = (repeated, &l.vrows[v]) {
                y -= l.tables[*table].row_pad(row.saturating_sub(1))[1];
            }
        }
        if !row_notes.is_empty() {
            let sep = if foot.h == 0 { NOTE_SEP } else { 0 };
            if cols {
                let f = NoteFit {
                    used: row_notes.iter().map(|x| foot.whole(x.0)).sum(),
                    pieces: row_notes.iter().map(|x| NotePiece { el: x.0, from: 0, to: foot.dims[&x.0].lines.len(), last: true }).collect(),
                    carry: vec![],
                };
                foot.add(f);
            } else if foot.full {
                // (the rest of an earlier note fills the page)
                foot.carry.extend(row_notes);
            } else if let Some(f) = foot.fit(&row_notes, body_bottom(&hf, page, bottom, page_h) - foot.h - sep - y - height, true, false) {
                foot.add(f);
            }
        }
        vrow_y[v] = y;
        vrow_page[v] = page;
        vrow_drow[v] = drows.len();
        drows.push(DRow::V(v));
        if COMMENTS_DISPLAY.load(std::sync::atomic::Ordering::Relaxed) {
            for &li in &line_ids {
                for k in l.lines[li].start..l.lines[li].end.min(doc.els.len()) {
                    if let El::Code(Code::Comment(t)) = &doc.els[k] {
                        let n = crate::comments::box_rows(doc, t);
                        drows.extend((0..n).map(|r| DRow::Comment { el: k, row: r as u16 }));
                    }
                }
            }
        }
        for &li in &line_ids {
            let line = &mut l.lines[li];
            line.page = page;
            line.y = y + pad.0;
            line.break_after = if line.term == LineEnd::HardPage && !hard_after_col(&l.line_col, li) { Some(PageBreak::Hard) } else { None };
        }
        y += height;
        first_on_page = false;
        let col_page_break = crate::columns::placed(l, &line_ids, &mut flow, &mut y) && v + 1 < nv;
        if col_page_break {
            // [HPg] in the last newspaper column: next page
            drows.push(DRow::Break(PageBreak::Hard));
            page += 1;
            foot.new_page();
            y = body_top(&hf, page, top);
            page_hf.push(snap(&hf));
            first_on_page = true;
            if let Some(f) = flow.as_mut() {
                f.new_page(y);
            }
        }
        if hard_after && v + 1 < nv {
            drows.push(DRow::Break(PageBreak::Hard));
            page += 1;
            foot.new_page();
            page_h = crate::fmtlayout::paper_height(init, &paper);
            y = body_top(&hf, page, top);
            page_hf.push(snap(&hf));
            page_paper.push(paper.clone());
            first_on_page = true;
        }
    }
    // what is left of the last footnotes: pages of their own
    while !foot.carry.is_empty() {
        page += 1;
        foot.new_page();
        page_hf.push(snap(&hf));
        page_paper.push(paper.clone());
        foot.start_page(body_bottom(&hf, page, bottom, page_h) - body_top(&hf, page, top));
    }
    l.pages = page;
    l.page_hf = page_hf;
    l.page_notes = foot.pages;
    l.vrow_y = vrow_y;
    l.vrow_page = vrow_page;
    l.drows = drows;
    l.vrow_drow = vrow_drow;
    l.page_paper = page_paper;
    l.tbl_repeats = tbl_repeats;
    crate::columns::regroup(l);
    None
}


fn hard_after_col(line_col: &[Option<crate::columns::LineCol>], li: usize) -> bool {
    line_col.get(li).is_some_and(|c| c.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_words() {
        let text = "word ".repeat(40);
        let mut d = Document::from_text(&text);
        // (left justified: full justification may shrink spaces, below)
        d.init.justify = Justify::Left;
        let l = layout(&d, &MonoMetrics);
        // 6.5" at 10cpi = 65 chars per line; "word " = 5 → 13 words/line
        assert!(l.lines.len() >= 3);
        assert_eq!(l.lines[0].term, LineEnd::Soft);
        assert_eq!(l.lines[0].end - l.lines[0].start, 65);
        assert_eq!(l.lines[0].cells[0].col, 10);
    }

    /// Advances never put a character over one already on the screen (forum:
    /// text around an en dash with an advance looked wrong until View Document).
    #[test]
    fn advances_do_not_overwrite_the_screen() {
        use crate::fmt::{Adv, Fmt};
        let mut d = Document::from_text("abc");
        let n = d.els.len();
        d.els.insert(n, El::Code(Code::Fmt(Fmt::Adv(Adv::Left, 60))));
        d.els.extend("\u{2013}d".chars().map(El::Ch));
        d.els.push(El::Code(Code::Fmt(Fmt::Adv(Adv::Right, 240))));
        d.els.push(El::Ch('e'));
        d.els.push(El::Code(Code::Fmt(Fmt::Adv(Adv::ToPos, 1200))));
        d.els.push(El::Ch('f'));
        for m in [&MonoMetrics as &dyn Metrics, &crate::fonts::TtfMetrics::new()] {
            let l = layout(&d, m);
            let cols: Vec<(char, i32)> = l.lines[0].cells.iter().map(|c| (c.ch, c.col)).collect();
            assert!(cols.windows(2).all(|w| w[1].1 > w[0].1), "{cols:?}");
            let at = |ch: char| cols.iter().find(|c| c.0 == ch).unwrap().1;
            // a 0.05" step left shows nothing; 0.2" right leaves two cells
            assert_eq!(at('\u{2013}'), at('c') + 1, "{cols:?}");
            assert_eq!(at('e'), at('d') + 3, "{cols:?}");
            assert_eq!(at('f'), at('e') + 1, "{cols:?}");
        }
    }

    #[test]
    fn hard_returns() {
        let d = Document::from_text("a\nb\n");
        let l = layout(&d, &MonoMetrics);
        assert_eq!(l.lines.len(), 3);
        assert_eq!(l.lines[0].term, LineEnd::Hard);
        assert_eq!(l.lines[2].term, LineEnd::Eof);
        assert_eq!(l.line_of(2), 1);
        assert_eq!(l.line_of(4), 2);
    }

    #[test]
    fn pages() {
        let d = Document::from_text(&"x\n".repeat(120));
        let l = layout(&d, &MonoMetrics);
        assert!(l.pages >= 3, "pages={}", l.pages);
        assert_eq!(l.lines[54].page, 2);
    }

    #[test]
    fn table_position() {
        // margins 1" and 7.5"; a table of 2" + 1"
        let cols = [2400, 1200];
        assert_eq!(table_columns(&cols, TblPos::Left, 1200, 9000), vec![1200, 3600, 4800]);
        assert_eq!(table_columns(&cols, TblPos::Right, 1200, 9000), vec![5400, 7800, 9000]);
        assert_eq!(table_columns(&cols, TblPos::Center, 1200, 9000), vec![3300, 5700, 6900]);
        assert_eq!(table_columns(&cols, TblPos::Full, 1200, 9000), vec![1200, 6400, 9000]);
        assert_eq!(table_columns(&cols, TblPos::Set(600), 1200, 9000), vec![600, 3000, 4200]);
        // wider than the margins: it starts at the left margin; Full shrinks it
        let wide = [6000, 6000];
        assert_eq!(table_columns(&wide, TblPos::Right, 1200, 9000)[0], 1200);
        assert_eq!(table_columns(&wide, TblPos::Center, 1200, 9000)[0], 1200);
        assert_eq!(table_columns(&wide, TblPos::Full, 1200, 9000), vec![1200, 5100, 9000]);
    }

    #[test]
    fn table_lines_and_spacing() {
        let mut d = Document::new();
        d.els = crate::tables::new_table(2, 2, 4800);
        d.els.extend("after".chars().map(El::Ch));
        let plain = layout(&d, &MonoMetrics);
        let g = &plain.tables[0];
        assert_eq!((g.style_v(0, 0), g.style_v(0, 1), g.style_v(1, 2)), (LineStyle::Double, LineStyle::Single, LineStyle::Double));
        assert_eq!((g.line_above(0, 0), g.line_above(1, 1), g.line_above(2, 0)), (LineStyle::Double, LineStyle::Single, LineStyle::Double));
        assert!(!g.shaded(0, 0) && g.gray == 10 && g.header_rows == 0);
        // [Tbl Opt] behind [Tbl Def] and [Cell Lines] behind a [Cell] make
        // no line of their own
        let opt = TblOpt { pad: [240, 120, 100, 50], header_rows: 1, gray: 20, ..Default::default() };
        d.els.insert(1, El::Code(Code::TblOpt(opt)));
        let fmt = CellFmt { lines: [Some(LineStyle::Thick), None, Some(LineStyle::None), Some(LineStyle::Dotted)], shade: true };
        d.els.insert(4, El::Code(Code::CellFmt(fmt)));
        let l = layout(&d, &MonoMetrics);
        assert_eq!(l.lines.len(), plain.lines.len());
        assert_eq!(l.vrows.len(), plain.vrows.len());
        let g = &l.tables[0];
        assert_eq!((g.style_v(0, 0), g.line_above(0, 0), g.line_above(1, 0), g.line_above(0, 1)), (LineStyle::Thick, LineStyle::None, LineStyle::Dotted, LineStyle::Double));
        assert!(g.rule_v(0, 0) && g.rule_h(0, 0) && g.rule_v(0, 1));
        assert!(g.shaded(0, 0) && !g.shaded(0, 1) && g.gray == 20 && g.header_rows == 1);
        // spacing: text 0.2" from the left line, behind the line (a thick
        // one, 0.063"); borders are as high as their widest line and the
        // spacing above and below the text (5.1, measured)
        assert_eq!(l.lines[0].caret[0].1, g.x[0] + 75 + 240);
        assert_eq!(l.lines[0].right, g.x[1] - 120);
        assert_eq!((g.border_height(BorderKind::Top, 0), g.border_height(BorderKind::Mid, 1), g.border_height(BorderKind::Bottom, 2)), (48 + 100, 16 + 50 + 100, 48 + 50));
        assert_eq!((g.rule_offset(BorderKind::Top, 0), g.rule_offset(BorderKind::Mid, 1)), (24, 50 + 8));
        let (a, b) = (plain.lines.last().unwrap(), l.lines.last().unwrap());
        assert_eq!(b.y, a.y + (100 - 120) + (50 + 100 - 120) + 50);
        // the default table as 5.1 has it: 0.083" behind the double line on
        // the left, 0.1" above the text; a row of one line 0.28" high
        let g = &plain.tables[0];
        assert_eq!(plain.lines[0].caret[0].1, g.x[0] + 48 + 100);
        assert_eq!((g.border_height(BorderKind::Top, 0), g.border_height(BorderKind::Mid, 1), g.border_height(BorderKind::Bottom, 2)), (48 + 120, 16 + 120, 48));
        assert_eq!(plain.lines[2].y - plain.lines[0].y, 336);
    }

    /// A table of 2 columns of 3.25" with `rows` rows as 5.1 makes it
    /// (Alt-F7, Tables, Create), every cell of column A holding `a` (lines
    /// of text), every cell the lines `lines` all round (None: the default
    /// lines), and the spacing `pad` (None: the default).
    fn table_51(rows: usize, a: &[&str], lines: Option<LineStyle>, pad: Option<[i32; 4]>) -> Document {
        let mut d = Document::new();
        let mut els = crate::tables::new_table(2, rows, 7800);
        if let Some(p) = pad {
            els.insert(1, El::Code(Code::TblOpt(TblOpt { pad: p, ..Default::default() })));
        }
        let mut k = 0;
        let mut col = 0;
        while k < els.len() {
            match els[k] {
                El::Code(Code::Row) => col = 0,
                El::Code(Code::Cell) => {
                    let mut add: Vec<El> = vec![];
                    if let Some(s) = lines {
                        add.push(El::Code(Code::CellFmt(CellFmt { lines: [Some(s); 4], shade: false })));
                    }
                    if col == 0 {
                        for (n, t) in a.iter().enumerate() {
                            if n > 0 {
                                add.push(El::Code(Code::HRt));
                            }
                            add.extend(t.chars().map(El::Ch));
                        }
                    }
                    col += 1;
                    let n = add.len();
                    els.splice(k + 1..k + 1, add);
                    k += n;
                }
                _ => {}
            }
            k += 1;
        }
        d.els = els;
        d
    }

    /// Page, Ln and Pos (as the status line shows them) of the first
    /// character of the n-th line of text in column A of every row, and
    /// of column B of the first row.
    fn where_51(d: &Document, line: usize) -> (Vec<(u32, String, String)>, String) {
        let l = layout(d, &MonoMetrics);
        let mut out = vec![];
        let mut b1 = String::new();
        let mut col = 0;
        let mut row = 0;
        for (k, e) in d.els.iter().enumerate() {
            match e {
                El::Code(Code::Row) => {
                    col = 0;
                    row += 1;
                }
                El::Code(Code::Cell) => {
                    col += 1;
                    if col == 1 {
                        let first = d.els[k + 1..].iter().position(|e| matches!(e, El::Ch(_))).unwrap() + k + 1;
                        let li = l.line_of(first) + line;
                        let x = &l.lines[li];
                        out.push((x.page, fmt_inches_raw(x.y), fmt_inches_raw(x.caret[0].1)));
                    } else if col == 2 && row == 1 {
                        let x = &l.lines[l.line_of(k + 1)];
                        b1 = fmt_inches_raw(x.caret[0].1);
                    }
                }
                _ => {}
            }
        }
        (out, b1)
    }

    /// Ln and Pos in the cells of tables, as the real 5.1 shows them
    /// (measured with Courier 10cpi, 1" margins).
    #[test]
    fn rows_and_cells_as_the_real_5_1() {
        let at = |v: &[(u32, String, String)], r: usize| (v[r - 1].0, v[r - 1].1.clone(), v[r - 1].2.clone());
        let s = |p: u32, ln: &str, pos: &str| (p, format!("{ln}\""), format!("{pos}\""));
        // a new table of 2 x 60: 0.28" a row, A1 at 1.14" 1.12", B 4.35";
        // 32 rows on page 1, the 33rd at 1.11" on page 2
        let (v, b) = where_51(&table_51(60, &["a"], None, None), 0);
        assert_eq!((at(&v, 1), at(&v, 2), at(&v, 10), at(&v, 30)), (s(1, "1.14", "1.12"), s(1, "1.42", "1.12"), s(1, "3.66", "1.12"), s(1, "9.26", "1.12")));
        assert_eq!((at(&v, 31), at(&v, 32), at(&v, 33), at(&v, 34), at(&v, 46)), (s(1, "9.54", "1.12"), s(1, "9.82", "1.12"), s(2, "1.11", "1.12"), s(2, "1.39", "1.12"), s(2, "4.75", "1.12")));
        assert_eq!(b, "4.35\"");
        // lines of every kind all round (Table Edit, Lines, All)
        for (style, rows, b1) in [
            (LineStyle::None, ["1.1", "1.37", "1.63", "1.9"], "4.33"),
            (LineStyle::Double, ["1.14", "1.45", "1.75", "2.06"], "4.37"),
            (LineStyle::Dashed, ["1.11", "1.39", "1.67", "1.95"], "4.35"),
            (LineStyle::Dotted, ["1.11", "1.39", "1.67", "1.95"], "4.35"),
            (LineStyle::Thick, ["1.16", "1.49", "1.82", "2.15"], "4.4"),
            (LineStyle::ExtraThick, ["1.23", "1.62", "2.01", "2.4"], "4.46"),
        ] {
            let (v, b) = where_51(&table_51(4, &["a"], Some(style), None), 0);
            let lns: Vec<String> = v.iter().map(|x| x.1.trim_end_matches('"').to_string()).collect();
            assert_eq!((lns, b), (rows.map(String::from).to_vec(), format!("{b1}\"")), "{style:?}");
        }
        let pos = |style| where_51(&table_51(1, &["a"], Some(style), None), 0).0[0].2.clone();
        assert_eq!([pos(LineStyle::None), pos(LineStyle::Dashed), pos(LineStyle::Thick), pos(LineStyle::ExtraThick)], ["1.08\"", "1.1\"", "1.15\"", "1.21\""]);
        // Options, spacing 0.2", 0.15", 0.3", 0.05"
        let (v, b) = where_51(&table_51(3, &["a"], None, Some([240, 180, 360, 60])), 0);
        assert_eq!((at(&v, 1), at(&v, 2), at(&v, 3), b), (s(1, "1.34", "1.24"), s(1, "1.87", "1.24"), s(1, "2.4", "1.24"), "4.46\"".to_string()));
        // rows of three lines: the 15th is cut by the page after its first
        // line; the rest of it goes on below the line again and the
        // spacing on page 2 (at 1.11")
        let d = table_51(20, &["a", "b", "c"], None, None);
        let (v, _) = where_51(&d, 0);
        assert_eq!((at(&v, 14), at(&v, 15), at(&v, 16)), (s(1, "9.11", "1.12"), s(1, "9.73", "1.12"), s(2, "1.56", "1.12")));
        let (v, _) = where_51(&d, 1);
        assert_eq!((at(&v, 1), at(&v, 14), at(&v, 15)), (s(1, "1.31", "1.12"), s(1, "9.28", "1.12"), s(2, "1.11", "1.12")));
        let (v, _) = where_51(&d, 2);
        assert_eq!((at(&v, 2), at(&v, 15)), (s(1, "2.09", "1.12"), s(2, "1.28", "1.12")));
        // a top margin of 1.01": the 32nd row still on page 1 (its line
        // below need not fit), the 33rd at 1.12" on page 2
        let mut d = table_51(40, &["a"], None, None);
        d.init.top = 1212;
        let (v, _) = where_51(&d, 0);
        assert_eq!((at(&v, 1), at(&v, 31), at(&v, 32), at(&v, 33)), (s(1, "1.15", "1.12"), s(1, "9.55", "1.12"), s(1, "9.83", "1.12"), s(2, "1.12", "1.12")));
        // a bottom spacing of 0.1": 0.38" a row; the row that starts page
        // 2 has its line and its top spacing there, the bottom spacing of
        // the row above stays on page 1 (A24 at 1.11")
        let (v, _) = where_51(&table_51(30, &["a"], None, Some([100, 100, 120, 120])), 0);
        assert_eq!((at(&v, 21), at(&v, 22), at(&v, 23), at(&v, 24), at(&v, 25)), (s(1, "8.74", "1.12"), s(1, "9.12", "1.12"), s(1, "9.5", "1.12"), s(2, "1.11", "1.12"), s(2, "1.49", "1.12")));
        // a fixed row height of 0.5" (Row Format) is the whole row's, its
        // line and spacing in it: A2 at 1.61" (also with a bottom spacing of
        // 0.1", A3 then at 1.99"), as 5.1 has it
        for (pad, a3) in [(None, "1.89"), (Some([100, 100, 120, 120]), "1.99")] {
            let mut d = table_51(3, &["a"], None, pad);
            let c = d.els.iter().position(|e| matches!(e, El::Code(Code::Cell))).unwrap();
            d.els.insert(c + 1, El::Code(Code::TblX(crate::tables::tblx::TblX::Row(crate::tables::tblx::RowX { height: Some(600), single: false, mar: None }))));
            let (v, _) = where_51(&d, 0);
            assert_eq!((at(&v, 1), at(&v, 2), at(&v, 3)), (s(1, "1.14", "1.12"), s(1, "1.61", "1.12"), s(1, a3, "1.12")), "{pad:?}");
        }
        // a table in a footnote or header takes its room there as in the
        // text: its lines and the spacing (3 rows: 0.04" + 0.1" + 0.167",
        // twice 0.013" + 0.1" + 0.167", the double line below)
        let t3 = table_51(3, &["a"], None, None).els;
        // (and the line of [Tbl Off] behind it)
        assert_eq!(block_height(&Document::new(), &t3, &MonoMetrics), 368 + 2 * 336 + 48 + 200);
        let mut d = Document::new();
        d.els.push(El::Code(Code::HeadFoot { which: 0, occ: crate::doc::Occurrence::Every, els: t3.clone() }));
        d.els.push(El::Ch('x'));
        let l = layout(&d, &MonoMetrics);
        let x = &l.lines[l.line_of(d.els.len() - 1)];
        assert!(x.y >= 1200 + 368 + 2 * 336 + 48, "the text below the header: {}", x.y);
        let pages = crate::page::build_pages(&d, &l, &MonoMetrics);
        let lowest = pages[0].runs.iter().filter(|r| r.text.iter().collect::<String>() != "x").map(|r| r.y).max().unwrap();
        assert!(lowest + 200 <= x.y, "{lowest} {}", x.y);
        // the text after a table of 4 rows below a line of text: at 2.35",
        // right below the double line
        let mut d = table_51(4, &["a"], None, None);
        d.els.splice(0..0, [El::Ch('x'), El::Code(Code::HRt)]);
        d.els.push(El::Ch('y'));
        let l = layout(&d, &MonoMetrics);
        let after = &l.lines[l.line_of(d.els.len() - 1)];
        assert_eq!((after.page, fmt_inches_raw(after.y)), (1, "2.35\"".to_string()));
    }
}
