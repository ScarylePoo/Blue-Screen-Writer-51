//! Round 2.0.9, the boxes of tables in the 6.2 interface: Tab goes into
//! a field to type in it (Create Table, the format boxes, Delete, Copy
//! Cell, Table Formula) and stops on the groups as 6.2 does; dim choices
//! are passed over; the boxes Fill Styles and Color Selection as 6.2
//! draws them; values in the colour of a value; the Table pull-down menu.

use crate::dlg::{self, MN, SEL};
use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::tables::{goto_cell, parse, table_at};
use crate::ui::Wp;

fn wp62() -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    dlg::set(true);
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = "62".into();
    wp
}

fn grid(wp: &Wp) -> Grid {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g
}

fn screen(wp: &Wp) -> String {
    let g = grid(wp);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

/// Where `w` begins on the screen (column, row): in the lowest line that
/// has it when it ends in a blank (a button), else the first.
fn find(wp: &Wp, w: &str) -> (usize, usize) {
    let s = screen(wp);
    let mut lines = s.lines().enumerate().filter(|(_, l)| l.contains(w));
    let found = if w.ends_with(' ') { lines.last() } else { lines.next() };
    let (r, l) = found.unwrap_or_else(|| panic!("no {w} in\n{s}"));
    (l[..l.find(w).unwrap()].chars().count(), r)
}

/// Is the first character of `w` (plus `off`) in reverse, the focus?
fn focused_at(wp: &Wp, w: &str, off: usize) -> bool {
    let g = grid(wp);
    let (c, r) = find(wp, w);
    g.cells[r * g.cols + c + off].bg == SEL.bg
}

fn focused(wp: &Wp, w: &str) -> bool {
    focused_at(wp, w, 0)
}

/// The colour of the character `off` after the start of `w`.
fn fg_at(wp: &Wp, w: &str, off: usize) -> crate::grid::Rgb {
    let g = grid(wp);
    let (c, r) = find(wp, w);
    g.cells[r * g.cols + c + off].fg
}

fn f(wp: &mut Wp, k: F, n: usize) {
    for _ in 0..n {
        wp.input(Input::Func(k));
    }
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn table_edit_key() -> Input {
    Input::Func(F::Other(crate::keys::K62_TABLE_EDIT))
}

fn in_table_edit(wp: &Wp) -> bool {
    wp.screens.last().is_some_and(|s| s.kind() == crate::ui::ScreenKind::Menu(298))
}

/// A table of `cols` x `rows` after a line of text, the cursor in its
/// first cell, Table Edit open.
fn edit(cols: usize, rows: usize) -> Wp {
    let mut wp = wp62();
    keys(&mut wp, "Maria");
    f(&mut wp, F::Enter, 1);
    crate::tables::create_table(&mut wp, cols, rows);
    let e = wp.ed();
    let def = e.doc.els.iter().position(|el| matches!(el, crate::doc::El::Code(crate::doc::Code::TblDef { .. }))).unwrap();
    let t = parse(&e.doc.els, def).unwrap();
    goto_cell(e, &t, 0, 0);
    wp.after_edit();
    wp.input(table_edit_key());
    assert!(in_table_edit(&wp), "{}", screen(&wp));
    wp
}

fn table(wp: &Wp) -> crate::tables::Table {
    let e = wp.ed_ref();
    table_at(&e.doc.els, e.cursor).unwrap()
}

fn cell_fill(wp: &Wp) -> Option<crate::linefill::Fill> {
    let e = wp.ed_ref();
    let t = table_at(&e.doc.els, e.cursor).unwrap();
    let (r, c) = t.locate(e.cursor).unwrap();
    crate::tables::tblx::Info::of(&e.doc.els, &t).look(r, c).fill
}

// ------------------------------------------------------------ Create Table

/// 6.2 (measured): the box opens typing the columns; Tab goes into Rows
/// to type there (a 3 is the number of rows, not Edit Table); Tab again
/// to Edit Table, OK, Cancel, and round into Columns, typing.  The
/// arrows only move the focus: Up from Columns is on Cancel.
#[test]
fn create_table_tab_types_in_columns_and_rows() {
    let mut wp = wp62();
    wp.push(crate::tables::tblbox::create_box());
    keys(&mut wp, "5");
    f(&mut wp, F::Tab, 1);
    let s = screen(&wp);
    // (typing: no numbers, the rows selected to be typed over)
    assert!(!s.contains("1. Columns") && s.contains("Columns:   5"), "{s}");
    assert!(focused(&wp, "1      ▲▼"), "{s}");
    keys(&mut wp, "3");
    let s = screen(&wp);
    assert!(s.contains("Rows:      3") && s.contains("[X] Edit Table"), "{s}");
    // Tab: to Edit Table, the numbers back
    f(&mut wp, F::Tab, 1);
    assert!(screen(&wp).contains("3. [X] Edit Table") && focused(&wp, "[X] Edit Table"), "{}", screen(&wp));
    // 5 there is nothing
    keys(&mut wp, "5");
    assert!(screen(&wp).contains("[X] Edit Table"));
    // Tab to OK, Cancel, round into Columns (typing again)
    f(&mut wp, F::Tab, 3);
    assert!(!screen(&wp).contains("1. Columns"), "{}", screen(&wp));
    keys(&mut wp, "4");
    // Shift-Tab back from Columns: Cancel; Down to Columns does not type
    f(&mut wp, F::Up, 1);
    assert!(focused(&wp, " Cancel ") && screen(&wp).contains("1. Columns:   4"), "{}", screen(&wp));
    f(&mut wp, F::Down, 1);
    assert!(screen(&wp).contains("1. Columns:   4") && focused(&wp, "Columns:"), "{}", screen(&wp));
    // Shift-Tab: Cancel, OK, Edit Table, into Rows
    f(&mut wp, F::MarRel, 4);
    assert!(!screen(&wp).contains("2. Rows"), "{}", screen(&wp));
    keys(&mut wp, "2");
    f(&mut wp, F::Enter, 1);
    f(&mut wp, F::Enter, 1);
    let t = table(&wp);
    assert_eq!((t.cols.len(), t.rows.len()), (4, 2));
    assert!(in_table_edit(&wp));
    dlg::set(false);
}

/// The values of Create Table in the colour of a value, as 6.2 shows them.
#[test]
fn create_table_shows_values_in_the_value_colour() {
    let mut wp = wp62();
    wp.push(crate::tables::tblbox::create_box());
    f(&mut wp, F::Enter, 2);
    let mn = dlg::resolve(MN.fg);
    let g = grid(&wp);
    let (c, r) = find(&wp, "Rows:      1");
    assert_eq!(dlg::resolve(g.cells[r * g.cols + c + 11].fg), mn);
    let (c, r) = find(&wp, "[X] Edit Table");
    assert_eq!(dlg::resolve(g.cells[r * g.cols + c + 1].fg), mn);
    dlg::set(false);
}

// ---------------------------------------------------- the format boxes

/// Tab in Column Format (6.2, measured): OK, Cancel, Appearance, Size,
/// Normal, Justification, Decimal Align Position, Number Type, (the
/// margins of a column: dim here, passed over), Width typing, Fixed
/// Width, Size Column To Fit, OK.
#[test]
fn column_format_tab_stops_on_the_groups_and_types_in_width() {
    let mut wp = edit(3, 2);
    keys(&mut wp, "2");
    assert!(focused(&wp, " OK "), "{}", screen(&wp));
    let stops = ["Cancel", "Appearance", "Size  ", "Normal", "Justification", "Decimal Align Position", "Number Type..."];
    for w in stops {
        f(&mut wp, F::Tab, 1);
        let w = w.trim_end();
        assert!(focused(&wp, w), "Tab to {w}:\n{}", screen(&wp));
    }
    // Tab into Width: typing (no numbers), the value selected
    f(&mut wp, F::Tab, 1);
    let s = screen(&wp);
    assert!(!s.contains("8. Width") && s.contains("Width: │"), "{s}");
    keys(&mut wp, "2");
    f(&mut wp, F::Enter, 1);
    // (Enter ends the typing; the focus on OK, Enter again is OK)
    assert!(focused(&wp, " OK "), "{}", screen(&wp));
    f(&mut wp, F::Enter, 1);
    assert_eq!(table(&wp).cols[0], 2400);
    // Shift-Tab from OK: Size Column To Fit, Fixed Width, into Width
    keys(&mut wp, "2");
    f(&mut wp, F::MarRel, 1);
    assert!(focused(&wp, "Size Column To Fit") || focused_at(&wp, " Size Column To Fit", 1), "{}", screen(&wp));
    f(&mut wp, F::MarRel, 1);
    assert!(focused(&wp, "[ ] Fixed Width"), "{}", screen(&wp));
    f(&mut wp, F::MarRel, 1);
    assert!(screen(&wp).contains("Width: │"), "{}", screen(&wp));
    // Esc ends the typing, Esc again Cancel
    f(&mut wp, F::Esc, 2);
    assert!(in_table_edit(&wp));
    dlg::set(false);
}

/// Table Format (6.2, measured): from Appearance Tab goes to Auto Row
/// Insert and back to Size; Distance of the position is passed over
/// while the position is not Set; Enter on a group numbers its entries.
#[test]
fn table_format_tab_order_as_6_2() {
    let mut wp = edit(3, 2);
    keys(&mut wp, "4");
    f(&mut wp, F::Tab, 2);
    assert!(focused(&wp, "Appearance"), "{}", screen(&wp));
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, "[X] Auto Row Insert"), "{}", screen(&wp));
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, "Size"), "{}", screen(&wp));
    // Enter on Justification: its entries numbered, Down to Center, Enter sets it
    f(&mut wp, F::Tab, 2);
    assert!(focused(&wp, "Justification"), "{}", screen(&wp));
    f(&mut wp, F::Enter, 1);
    assert!(screen(&wp).contains("2. ( ) Center"), "{}", screen(&wp));
    f(&mut wp, F::Down, 1);
    f(&mut wp, F::Enter, 1);
    assert!(screen(&wp).contains("(■) Center") && focused(&wp, "Justification"), "{}", screen(&wp));
    // Tab on: Decimal, Number Type, Left, Right, Width (typing), Fixed, Position, Join, Split, OK
    f(&mut wp, F::Tab, 3);
    assert!(screen(&wp).contains("Left:  │"), "{}", screen(&wp));
    f(&mut wp, F::Tab, 4);
    assert!(focused(&wp, "Position   ["), "{}", screen(&wp));
    f(&mut wp, F::Tab, 1);
    assert!(focused_at(&wp, " Join with Next Table", 1) || focused(&wp, "Join with Next Table"), "{}", screen(&wp));
    // the values in the colour of a value (0.083", the position)
    let mn = dlg::resolve(MN.fg);
    assert_eq!(dlg::resolve(fg_at(&wp, "0.083\"", 0)), mn);
    assert_eq!(dlg::resolve(fg_at(&wp, "[Left", 1)), mn);
    f(&mut wp, F::Esc, 1);
    assert!(in_table_edit(&wp));
    dlg::set(false);
}

// ------------------------------------------------ Fill Style and Color

/// The colours are dim without a fill: Tab passes over them (and over
/// Graphics Mode, which this program has not).
#[test]
fn fill_box_tab_passes_over_the_dim_colours() {
    let mut wp = edit(3, 2);
    keys(&mut wp, "6f");
    assert!(focused(&wp, " OK "), "{}", screen(&wp));
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, " Cancel "), "{}", screen(&wp));
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, "Fill Style..."), "{}", screen(&wp));
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, " OK "), "{}", screen(&wp));
    f(&mut wp, F::MarRel, 1);
    assert!(focused(&wp, "Fill Style..."), "{}", screen(&wp));
    // with a fill the colours take the focus
    f(&mut wp, F::Enter, 1);
    f(&mut wp, F::Down, 1);
    f(&mut wp, F::Enter, 1);
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, "Foreground Color..."), "{}", screen(&wp));
    // "[None]" / values in the colour of a value
    let mn = dlg::resolve(MN.fg);
    assert_eq!(dlg::resolve(fg_at(&wp, "10% Shaded Fill", 0)), mn);
    dlg::set(false);
}

/// Fill Styles as 6.2 draws it: the sources (the libraries dim), the
/// list with the library styles marked, the choices on the right (those
/// this program has not, dim), Close.  Select puts the fill into the
/// cells; Create makes a style of the document's own, which the list then
/// has, Edit and Delete work on it.
#[test]
fn fill_styles_box_as_6_2() {
    let mut wp = edit(3, 2);
    keys(&mut wp, "6f1");
    let s = screen(&wp);
    for w in ["═ Fill Styles ═", "List Styles From:  (■) Document  ( ) Personal Library  ( ) Shared Library", "│  [None]", "│ •10% Shaded Fill", "│ •80% Shaded Fill", "1.→Select", "2. Create...", "3. Edit...", "4. Delete", "5. Copy...", "6. Save...", "7. Retrieve...", "8. Options...", "N. Name Search", "• Denotes library style", " Close "] {
        assert!(s.contains(w), "no {w} in\n{s}");
    }
    assert!(focused(&wp, "  [None]"), "{s}");
    // (the libraries, Copy, Save, Retrieve, Options and, on a library style, Edit and Delete: dim)
    let dim = dlg::resolve(dlg::dim().fg);
    for w in ["( ) Personal Library", "5. Copy...", "3. Edit...", "4. Delete"] {
        assert_eq!(dlg::resolve(fg_at(&wp, w, 0)), dim, "{w}");
    }
    // Name Search: "cro" is Crosshatch; Select
    keys(&mut wp, "ncro");
    f(&mut wp, F::Enter, 1);
    assert!(focused(&wp, " •Crosshatch") || focused_at(&wp, "•Crosshatch", 0), "{}", screen(&wp));
    keys(&mut wp, "1");
    assert!(screen(&wp).contains("1. Fill Style...           Crosshatch"), "{}", screen(&wp));
    assert_eq!(cell_fill(&wp).map(|f| f.kind), Some(crate::linefill::FillKind::Pattern(4)));
    // Create: a name, the fill (2 Shading Percent 35), F7; the list has it
    keys(&mut wp, "12");
    for c in "Maria".chars() {
        wp.input(Input::Char(c));
    }
    f(&mut wp, F::Enter, 1);
    assert!(screen(&wp).contains("Create Fill Style"), "{}", screen(&wp));
    keys(&mut wp, "2");
    keys(&mut wp, "35");
    f(&mut wp, F::Enter, 1);
    f(&mut wp, F::Exit, 1);
    let s = screen(&wp);
    assert!(s.contains("═ Fill Styles ═") && focused(&wp, "  Maria"), "{s}");
    assert_eq!(wp.ed_ref().doc.fill_defs.iter().map(|x| (x.0.as_str(), x.1.pct)).collect::<Vec<_>>(), vec![("Maria", 35)]);
    // Select: the cell has it
    f(&mut wp, F::Enter, 1);
    assert_eq!(cell_fill(&wp).map(|f| f.pct), Some(35));
    // Delete
    keys(&mut wp, "1");
    assert!(focused(&wp, "  Maria"), "{}", screen(&wp));
    keys(&mut wp, "4");
    assert!(wp.ed_ref().doc.fill_defs.is_empty() && !screen(&wp).contains("  Maria"));
    // Esc leaves the box; Cancel of Fill Style and Color takes back the fill
    f(&mut wp, F::Esc, 2);
    assert_eq!(cell_fill(&wp), None);
    dlg::set(false);
}

/// Graphics, Fill Styles opens the same box.
#[test]
fn graphics_fill_styles_is_the_same_box() {
    let mut wp = wp62();
    assert!(crate::menubar::run_path(&mut wp, "Graphics > Fill Styles"));
    let s = screen(&wp);
    assert!(s.contains("═ Fill Styles ═") && s.contains("1.→Select") && s.contains("• Denotes library style"), "{s}");
    // Select there only closes
    f(&mut wp, F::Enter, 1);
    assert!(!wp.has_screens());
    dlg::set(false);
}

/// Color Selection as 6.2 draws it: the palette, Shade (% of Color),
/// Custom Color, Name Search, red, green and blue of the colour; a shade
/// is the colour mixed with white.  Cancel takes back.
#[test]
fn color_selection_as_6_2_with_shade() {
    let mut wp = edit(3, 2);
    keys(&mut wp, "6f1");
    f(&mut wp, F::Down, 2);
    f(&mut wp, F::Enter, 1);
    keys(&mut wp, "c");
    let s = screen(&wp);
    for w in ["═ Color Selection ═", "Palette Colors", "│Black", "│White", "1.→Select", "2. Shade (% of Color):  100  ▲▼", "3. Custom Color...", "N. Name Search", "Red        0", "Graphics Mode", " Close ", " Cancel "] {
        assert!(s.contains(w), "no {w} in\n{s}");
    }
    assert!(focused(&wp, "Black"), "{s}");
    // Down to Red; 2 Shade, 50, Enter: the focus back on the list (as
    // measured on 6.2), where Enter (or 1) selects
    f(&mut wp, F::Down, 1);
    assert!(screen(&wp).contains("Red        255"), "{}", screen(&wp));
    keys(&mut wp, "250");
    f(&mut wp, F::Enter, 1);
    let s = screen(&wp);
    assert!(s.contains("Shade (% of Color):  50") && s.contains("Green      128"), "{s}");
    assert!(focused(&wp, "│Red  ") || focused_at(&wp, "│Red  ", 1), "{s}");
    assert!(s.contains("1.→Select"), "{s}");
    f(&mut wp, F::Enter, 1);
    assert!(screen(&wp).contains("2. Foreground Color...     Red 50%"), "{}", screen(&wp));
    assert_eq!(cell_fill(&wp).and_then(|f| f.fg), Some((255, 128, 128)));
    // the box again starts on Red at 50
    keys(&mut wp, "c");
    assert!(screen(&wp).contains("Shade (% of Color):  50"), "{}", screen(&wp));
    assert!(focused(&wp, "│Red  ") || focused_at(&wp, "│Red  ", 1), "{:?} {}", find(&wp, "│Red  "), screen(&wp));
    // Cancel: nothing changes
    f(&mut wp, F::Down, 1);
    f(&mut wp, F::Esc, 1);
    assert_eq!(cell_fill(&wp).and_then(|f| f.fg), Some((255, 128, 128)));
    // Name Search: "bl" is Black (the shade stays: grey)
    keys(&mut wp, "c");
    keys(&mut wp, "nbl");
    f(&mut wp, F::Enter, 1);
    keys(&mut wp, "1");
    assert_eq!(cell_fill(&wp).and_then(|f| f.fg), Some((128, 128, 128)));
    assert!(screen(&wp).contains("2. Foreground Color...     Black 50%"), "{}", screen(&wp));
    // 2 Shade 100, Enter, Enter (Close): black, the standard, no colour of its own
    keys(&mut wp, "c2100");
    f(&mut wp, F::Enter, 2);
    assert_eq!(cell_fill(&wp).and_then(|f| f.fg), None);
    // Black & White: the buttons between parentheses
    wp.settings.colors = "mono".into();
    wp.apply_doc_theme();
    keys(&mut wp, "c");
    let s = screen(&wp);
    assert!(dlg::parens() && s.contains("( Close )") && s.contains("(Cancel)") && !s.contains("(Graphics Mode)"), "{s}");
    dlg::set(false);
}

/// Review 2B 9, measured on 6.2: `1` on a button of Color Selection puts
/// the focus on the list (it does not select); after Shade, Enter puts it
/// back on the list, so that the habit 2, 50, Enter, 1 selects the shade.
#[test]
fn color_selection_one_after_shade_selects() {
    let mut wp = edit(3, 2);
    keys(&mut wp, "6f1");
    f(&mut wp, F::Down, 2);
    f(&mut wp, F::Enter, 1);
    keys(&mut wp, "c");
    f(&mut wp, F::Down, 2);
    keys(&mut wp, "250");
    f(&mut wp, F::Enter, 1);
    keys(&mut wp, "1");
    assert!(!screen(&wp).contains("═ Color Selection ═"), "{}", screen(&wp));
    assert_eq!(cell_fill(&wp).and_then(|f| f.fg), Some((128, 255, 128)));
    // on a button: 1 goes to the list, the box stays
    keys(&mut wp, "c");
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, "Close     Cancel"), "{}", screen(&wp));
    keys(&mut wp, "1");
    assert!(screen(&wp).contains("═ Color Selection ═") && screen(&wp).contains("1.→Select"), "{}", screen(&wp));
    f(&mut wp, F::Esc, 1);
    dlg::set(false);
}

/// Table Lines, Choose Color opens Color Selection (as in 6.2).
#[test]
fn line_color_is_color_selection() {
    let mut wp = edit(3, 2);
    keys(&mut wp, "692");
    assert!(screen(&wp).contains("═ Color Selection ═"), "{}", screen(&wp));
    f(&mut wp, F::Down, 3);
    f(&mut wp, F::Enter, 1);
    let s = screen(&wp);
    assert!(s.contains("═ Table Lines ═") && s.contains("(■) Choose Color..."), "{s}");
    dlg::set(false);
}

// ------------------------------------------------------ Delete, Formula

/// Tab into How Many of Delete types there; the focus passes over it
/// while it is dim (Cell Contents).
#[test]
fn delete_tab_types_in_how_many() {
    let mut wp = edit(3, 4);
    keys(&mut wp, "d");
    // OK, Cancel, Columns, Rows, Cell Contents, How Many
    keys(&mut wp, "2");
    f(&mut wp, F::Tab, 5);
    assert!(!screen(&wp).contains("4. How Many"), "{}", screen(&wp));
    keys(&mut wp, "2");
    f(&mut wp, F::Enter, 2);
    assert_eq!(table(&wp).rows.len(), 2);
    keys(&mut wp, "d3");
    f(&mut wp, F::Tab, 4);
    assert!(focused(&wp, " OK "), "How Many dim, passed over:\n{}", screen(&wp));
    f(&mut wp, F::Esc, 1);
    dlg::set(false);
}

/// Tab into the formula of Table Formula types there, over what it was.
#[test]
fn formula_tab_types_in_the_formula() {
    let mut wp = edit(3, 2);
    keys(&mut wp, "5");
    keys(&mut wp, "1+1");
    f(&mut wp, F::Enter, 1);
    // OK, Cancel, into the formula: typing replaces it
    f(&mut wp, F::Tab, 2);
    keys(&mut wp, "2+2");
    assert!(screen(&wp).contains("Formula:│ 2+2 "), "{}", screen(&wp));
    f(&mut wp, F::Esc, 1);
    dlg::set(false);
}

// ------------------------------------------------------- Table Edit

/// Alt-F11 in Table Edit does nothing (6.2, measured): Table Edit stays.
#[test]
fn alt_f11_in_table_edit_stays() {
    let mut wp = edit(3, 2);
    let before = screen(&wp);
    wp.input(table_edit_key());
    assert!(in_table_edit(&wp) && screen(&wp) == before && wp.screens.len() == 1, "{}", screen(&wp));
    dlg::set(false);
}

/// Table Format, Width 3" for the four columns of a table (6.2,
/// measured: 3", 3", 0.42", 0.08"): the table stays between the margins;
/// Table Edit shows it whole, the menu bar hidden or not.
#[test]
fn table_format_width_keeps_the_table_between_the_margins() {
    let mut wp = edit(4, 2);
    keys(&mut wp, "4");
    // (OK, Cancel, Appearance, Auto Row, Size, Normal, Justification,
    // Decimal, Number Type, Left, Right: Tab 11 times is Width, typing)
    f(&mut wp, F::Tab, 11);
    keys(&mut wp, "3");
    f(&mut wp, F::Enter, 2);
    assert_eq!(table(&wp).cols, vec![3600, 3600, 504, 96]);
    let s = screen(&wp);
    assert!(in_table_edit(&wp) && s.lines().next().is_some_and(|l| l.contains('A') && l.contains('B')), "{s}");
    // the menu bar hidden: Table Edit as with it (the table at the top)
    let mut wp = edit(3, 2);
    let with = screen(&wp);
    wp.settings.pull_down62 = false;
    wp.settings.menu_bar_visible = false;
    f(&mut wp, F::Exit, 1);
    wp.input(table_edit_key());
    assert_eq!(screen(&wp), with);
    dlg::set(false);
}
