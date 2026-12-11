//! Round 2.0.8, tables in the 6.2 interface: Alt-F7 in a table opens the
//! box Columns/Tables as in 6.2, the screen of Table Edit (the table at
//! the top, the row numbers before it), the Column and Table Format boxes
//! and the box Fill Style and Color.

use crate::dlg::{self, SEL};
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

fn line(wp: &Wp, r: usize) -> String {
    screen(wp).lines().nth(r).unwrap_or("").to_string()
}

/// Where `w` begins on the screen (column, row); a `w` that ends in a
/// blank (a button) in the lowest line that has it.
fn find(wp: &Wp, w: &str) -> (usize, usize) {
    let s = screen(wp);
    let mut lines = s.lines().enumerate().filter(|(_, l)| l.contains(w));
    let found = if w.ends_with(' ') { lines.last() } else { lines.next() };
    let (r, l) = found.unwrap_or_else(|| panic!("no {w} in\n{s}"));
    (l[..l.find(w).unwrap()].chars().count(), r)
}

fn focused(wp: &Wp, w: &str) -> bool {
    let g = grid(wp);
    let (c, r) = find(wp, w);
    g.cells[r * g.cols + c].bg == SEL.bg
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

/// `before` lines of text, a table of `cols` x `rows`, `after` lines of
/// text; the cursor in cell (r, c); no box open.
fn doc(before: usize, cols: usize, rows: usize, after: usize, r: usize, c: usize) -> Wp {
    let mut wp = wp62();
    for k in 0..before {
        keys(&mut wp, &format!("L{}", k + 1));
        f(&mut wp, F::Enter, 1);
    }
    crate::tables::create_table(&mut wp, cols, rows);
    let e = wp.ed();
    let t = parse(&e.doc.els, e.doc.els.iter().position(|el| matches!(el, crate::doc::El::Code(crate::doc::Code::TblDef { .. }))).unwrap()).unwrap();
    e.cursor = t.off + 1;
    e.cursor = e.cursor.min(e.doc.els.len());
    for k in 0..after {
        keys(&mut wp, &format!("After{}", k + 1));
        f(&mut wp, F::Enter, 1);
    }
    let e = wp.ed();
    let def = e.doc.els.iter().position(|el| matches!(el, crate::doc::El::Code(crate::doc::Code::TblDef { .. }))).unwrap();
    let t = parse(&e.doc.els, def).unwrap();
    goto_cell(e, &t, r, c);
    wp.after_edit();
    wp
}

/// `doc`, then Table Edit (Alt-F11).
fn edit(before: usize, cols: usize, rows: usize, after: usize, r: usize, c: usize) -> Wp {
    let mut wp = doc(before, cols, rows, after, r, c);
    wp.input(table_edit_key());
    assert!(in_table_edit(&wp), "{}", screen(&wp));
    wp
}

// ------------------------------------------------------------- Alt-F7

#[test]
fn alt_f7_in_a_table_opens_columns_tables_as_6_2() {
    let mut wp = doc(1, 3, 2, 1, 0, 0);
    f(&mut wp, F::ColumnsTable, 1);
    let s = screen(&wp);
    assert!(!in_table_edit(&wp) && s.contains("═ Columns/Tables ═") && s.contains("1. Columns...") && s.contains("2. Tables"), "{s}");
    // the focus on OK, as in 6.2: Enter closes the box and nothing else
    assert!(focused(&wp, " OK "), "{s}");
    let before = wp.ed_ref().doc.els.clone();
    f(&mut wp, F::Enter, 1);
    assert!(!wp.has_screens() && wp.ed_ref().doc.els == before);
    // 2 opens Tables in place with the focus on Edit: Enter is Table Edit
    f(&mut wp, F::ColumnsTable, 1);
    keys(&mut wp, "2");
    let s = screen(&wp);
    assert!(s.contains("1. Create...") && s.contains("2. Edit...") && s.contains("6. Reformat All Numbers"), "{s}");
    assert!(focused(&wp, "Edit...") && !focused(&wp, "Create..."), "{s}");
    f(&mut wp, F::Enter, 1);
    assert!(in_table_edit(&wp), "{}", screen(&wp));
    f(&mut wp, F::Exit, 1);
    assert!(!wp.has_screens());
    // Alt-F7, 2, 2 and Alt-F7, T, E: Table Edit as well
    for k in ["22", "te"] {
        f(&mut wp, F::ColumnsTable, 1);
        keys(&mut wp, k);
        assert!(in_table_edit(&wp), "{k}\n{}", screen(&wp));
        f(&mut wp, F::Exit, 1);
    }
    // Esc closes the box
    f(&mut wp, F::ColumnsTable, 1);
    f(&mut wp, F::Esc, 1);
    assert!(!wp.has_screens());
    // Alt-F11 goes into Table Edit at once
    wp.input(table_edit_key());
    assert!(in_table_edit(&wp));
    f(&mut wp, F::Exit, 1);
    // outside a table the group opens on Create, as before
    wp.ed().cursor = 0;
    wp.after_edit();
    f(&mut wp, F::ColumnsTable, 1);
    assert!(focused(&wp, " OK "));
    keys(&mut wp, "2");
    assert!(focused(&wp, "Create...") && !focused(&wp, "Edit..."), "{}", screen(&wp));
    f(&mut wp, F::Esc, 2);
    // the Table menu of the menu bar still reaches Table Edit's boxes
    let t = parse(&wp.ed_ref().doc.els, def_of(&wp.ed_ref().doc.els)).unwrap();
    goto_cell(wp.ed(), &t, 0, 0);
    wp.after_edit();
    wp.input(Input::Func(F::Other(crate::keys::K62_TABLE_EDIT)));
    keys(&mut wp, "2");
    assert!(screen(&wp).contains("═ Column Format ═"));
    f(&mut wp, F::Esc, 1);
    f(&mut wp, F::Exit, 1);
    // the 5.1 interface: Alt-F7 in a table is Table Edit, as it was
    dlg::set(false);
    wp.settings.interface = "51".into();
    f(&mut wp, F::ColumnsTable, 1);
    assert!(screen(&wp).contains("1 Size; 2 Format; 3 Lines"), "{}", screen(&wp));
    f(&mut wp, F::Exit, 1);
}

// --------------------------------------------------- the screen of Table Edit

#[test]
fn table_edit_shows_the_table_alone_at_the_top() {
    let mut wp = doc(8, 3, 3, 2, 0, 0);
    let s = screen(&wp);
    assert!(s.contains("L1") && s.contains("After1"), "{s}");
    let left = s.lines().find(|l| l.contains('╔')).unwrap().find('╔').unwrap();
    wp.input(table_edit_key());
    let s = screen(&wp);
    let lines: Vec<&str> = s.lines().collect();
    // the letters in the line of the menu bar, the table from the line
    // below it, its left line in column 4 after the row numbers
    assert_eq!(lines[0].split_whitespace().collect::<Vec<_>>(), ["A", "B", "C"], "{s}");
    assert!(lines[1].starts_with("    ╔═") && lines[2].starts_with("   1║") && lines[4].starts_with("   2║") && lines[6].starts_with("   3║") && lines[7].starts_with("    ╚"), "{s}");
    // (the letters over the middle of their columns, as in 6.2)
    let a = lines[0].find('A').unwrap();
    let b = lines[1].find('╤').unwrap();
    assert!(a > 4 && a < b, "{s}");
    // the text before and after the table is not shown
    assert!(!s.contains("L1") && !s.contains("L8") && !s.contains("After"), "{s}");
    // the cursor in cell A1
    assert_eq!(grid(&wp).cursor, Some((5, 2)));
    // the view is held also after what is not a key (a macro step, a
    // resize, a run with --keys: `after_edit`)
    wp.after_edit();
    wp.resize(80, 25);
    let s = screen(&wp);
    assert!(line(&wp, 1).starts_with("    ╔═") && line(&wp, 2).starts_with("   1║"), "{s}");
    assert_eq!(grid(&wp).cursor, Some((5, 2)));
    // a box opened from Table Edit and closed: the view stays
    keys(&mut wp, "2");
    f(&mut wp, F::Esc, 1);
    assert!(line(&wp, 1).starts_with("    ╔═"), "{}", screen(&wp));
    // out of Table Edit the document is shown as it was
    f(&mut wp, F::Exit, 1);
    let s = screen(&wp);
    assert!(s.contains("L1") && s.contains("After1"), "{s}");
    assert_eq!(s.lines().find(|l| l.contains('╔')).unwrap().find('╔').unwrap(), left, "{s}");
    dlg::set(false);
}

#[test]
fn table_edit_scrolls_a_long_table_as_little_as_it_must() {
    let mut wp = edit(8, 3, 20, 0, 0, 0);
    assert!(line(&wp, 1).starts_with("    ╔═"));
    // down to row 19: the cursor's row at the foot of the screen, above the status line
    f(&mut wp, F::Down, 18);
    let s = screen(&wp);
    let (_, r) = grid(&wp).cursor.unwrap();
    assert!(s.lines().nth(r).unwrap().starts_with("  19║") && r == 19, "row {r}\n{s}");
    assert!(s.lines().nth(20).unwrap().contains("Table_A.A19"), "{s}");
    // the letters stay in the first line
    assert_eq!(line(&wp, 0).split_whitespace().collect::<Vec<_>>(), ["A", "B", "C"], "{s}");
    // up to row 2: row 2 in the first line under the letters
    f(&mut wp, F::Up, 17);
    let s = screen(&wp);
    assert!(line(&wp, 1).starts_with("   2║") && grid(&wp).cursor.map(|c| c.1) == Some(1), "{s}");
    f(&mut wp, F::Exit, 1);
    dlg::set(false);
}

// ------------------------------------------------- Column and Table Format

fn opt(wp: &Wp) -> crate::doc::TblOpt {
    let e = wp.ed_ref();
    let def = e.doc.els.iter().position(|el| matches!(el, crate::doc::El::Code(crate::doc::Code::TblDef { .. }))).unwrap();
    crate::tables::opt_at(&e.doc.els, def)
}

#[test]
fn column_margins_are_the_table_s_and_come_back_from_a_5_1_file() {
    let mut wp = edit(0, 3, 2, 0, 0, 0);
    // Column Format: the margins of one column are dim (neither this
    // program's tables nor 5.1 files have them); 7 does nothing
    keys(&mut wp, "2");
    let s = screen(&wp);
    assert!(s.contains("═ Column Format ═") && !s.contains("7. Column Margins") && s.contains("   Column Margins"), "{s}");
    let g = grid(&wp);
    let (c, r) = find(&wp, "Column Margins");
    assert_eq!(g.cells[r * g.cols + c].fg, dlg::dim().fg, "{s}");
    keys(&mut wp, "7");
    f(&mut wp, F::Tab, 1);
    keys(&mut wp, "1");
    f(&mut wp, F::Exit, 1);
    assert_eq!(opt(&wp).pad[..2], [100, 100]);
    // (the box covers the whole screen, as in 6.2: no line above it)
    keys(&mut wp, "2");
    assert!(line(&wp, 0).contains("═ Column Format ═"), "{}", screen(&wp));
    f(&mut wp, F::Esc, 1);
    // Table Format: 7 sets the margins of every column (of the table)
    keys(&mut wp, "4");
    assert!(screen(&wp).contains("7. Column Margins"), "{}", screen(&wp));
    // (6.2: Tab from Left goes into Right to type there)
    keys(&mut wp, "7.2");
    f(&mut wp, F::Tab, 1);
    keys(&mut wp, ".3");
    f(&mut wp, F::Enter, 1);
    f(&mut wp, F::Exit, 1);
    assert_eq!(opt(&wp).pad[..2], [240, 360]);
    // saved as a 5.1 file and read again: the same margins
    let bytes = crate::wp5w::write(&wp.ed_ref().doc);
    let d = crate::wp5::read(&bytes).unwrap();
    let def = d.els.iter().position(|el| matches!(el, crate::doc::El::Code(crate::doc::Code::TblDef { .. }))).unwrap();
    assert_eq!(crate::tables::opt_at(&d.els, def).pad, [240, 360, 120, 0]);
    // spacing typed here as 5.1's own values (0.083", 0.083", 0.1", 0")
    // comes back as it was
    let mut doc = wp.ed_ref().doc.clone();
    for el in doc.els.iter_mut() {
        if let crate::doc::El::Code(crate::doc::Code::TblOpt(o)) = el {
            o.pad = [100, 100, 120, 0];
        }
    }
    let d = crate::wp5::read(&crate::wp5w::write(&doc)).unwrap();
    assert_eq!(crate::tables::opt_at(&d.els, def_of(&d.els)).pad, [100, 100, 120, 0]);
    // Auto Row Insert off cannot go into a 5.1 file: saying so
    keys(&mut wp, "4r");
    f(&mut wp, F::Exit, 1);
    assert!(opt(&wp).no_auto_row);
    let (_, lost) = crate::wp5w::report(&wp.ed_ref().doc);
    assert!(lost.iter().any(|l| l.contains("Auto Row Insert")), "{lost:?}");
    dlg::set(false);
}

fn def_of(els: &[crate::doc::El]) -> usize {
    els.iter().position(|el| matches!(el, crate::doc::El::Code(crate::doc::Code::TblDef { .. }))).unwrap()
}

// ------------------------------------------- cell spacing in 5.1 files

/// A 5.1 file with a table of 3 x 40 and a line of text after it, as
/// this program writes it; and where in it the spacing words begin.
fn file_51() -> (Vec<u8>, usize) {
    let wp = doc(0, 3, 40, 1, 0, 0);
    let b = crate::wp5w::write(&wp.ed_ref().doc);
    let at = b.windows(2).position(|w| w == [0xD2, 0x0B]).unwrap();
    // (TK offsets from the code byte: the old 3 columns, then the spacing)
    (b, at + 4 + 24 + 15 + 8)
}

fn with_pads(pads: [u16; 4]) -> crate::doc::Document {
    let (mut b, at) = file_51();
    for (k, p) in pads.iter().enumerate() {
        b[at + 2 * k..at + 2 * k + 2].copy_from_slice(&p.to_le_bytes());
    }
    crate::wp5::read(&b).unwrap()
}

fn pads_of(d: &crate::doc::Document) -> [i32; 4] {
    crate::tables::opt_at(&d.els, def_of(&d.els)).pad
}

/// Page and position from the top of the page of the text after the table.
fn after_table(d: crate::doc::Document) -> (u32, i32) {
    let mut wp = wp62();
    wp.ed().doc = d;
    wp.ed().relayout();
    let e = wp.ed_ref();
    let off = e.doc.els.iter().position(|el| matches!(el, crate::doc::El::Code(crate::doc::Code::TblOff))).unwrap();
    let l = &e.layout.lines[e.layout.line_of(off + 1)];
    dlg::set(false);
    (l.page, l.y)
}

#[test]
fn cell_spacing_of_5_1_files() {
    let def = crate::doc::TblOpt::default().pad;
    // what this program writes for its default is 5.1's own default
    let (b, at) = file_51();
    assert_eq!(b[at..at + 8], [100, 0, 100, 0, 120, 0, 0, 0]);
    // (a) a real 5.1 table with the default spacing: this program's default
    let plain = with_pads([100, 100, 120, 0]);
    assert_eq!(pads_of(&plain), def);
    let where_ = after_table(plain);
    // (b) since 2.0.9 the layout is 5.1's: the values are taken as they
    // are; a changed left margin leaves the rows as high as they were
    assert_eq!(pads_of(&with_pads([120, 100, 120, 0])), [120, 100, 120, 0]);
    assert_eq!(after_table(with_pads([120, 100, 120, 0])), where_);
    assert_eq!(pads_of(&with_pads([100, 60, 120, 0])), [100, 60, 120, 0]);
    assert_eq!(pads_of(&with_pads([100, 100, 180, 0])), [100, 100, 180, 0]);
    // (a top changed in 5.1 does make the rows higher)
    assert_ne!(after_table(with_pads([100, 100, 180, 0])), where_);
    assert_eq!(pads_of(&with_pads([100, 100, 120, 30])), [100, 100, 120, 30]);
    assert_eq!(pads_of(&with_pads([100, 100, 0, 0])), [100, 100, 0, 0]);
    // (c) versions before 2.0.8 wrote their default as it was
    assert_eq!(pads_of(&with_pads([120, 120, 0, 0])), def);
    assert_eq!(after_table(with_pads([120, 120, 0, 0])), where_);
    // nonsense: the default
    assert_eq!(pads_of(&with_pads([9000, 100, 120, 0])), def);
    // (d) what this version writes comes back exactly (0.1", 0.1", 0",
    // 0" goes in with a top of 1/1200" and comes back as itself, not as
    // the default table, nor with that hair of a top)
    for p in [[120, 120, 0, 0], [100, 100, 120, 0], [20, 1200, 1200, 1200], [240, 360, 60, 120], [0, 0, 0, 0], [10, 0, 0, 0]] {
        let mut d = with_pads([100, 100, 120, 0]);
        let k = def_of(&d.els);
        d.els.insert(k + 1, crate::doc::El::Code(crate::doc::Code::TblOpt(crate::doc::TblOpt { pad: p, ..Default::default() })));
        let (bytes, lost) = crate::wp5w::report(&d);
        let back = pads_of(&crate::wp5::read(&bytes).unwrap());
        let said = lost.iter().any(|l| l.contains("spacing of table cells"));
        assert!(!said && back == p, "{p:?}: {back:?} {lost:?}");
    }
    // more than 2" cannot go into the file: said so
    let mut d = with_pads([100, 100, 120, 0]);
    let k = def_of(&d.els);
    d.els.insert(k + 1, crate::doc::El::Code(crate::doc::Code::TblOpt(crate::doc::TblOpt { pad: [3000, 100, 120, 0], ..Default::default() })));
    let (_, lost) = crate::wp5w::report(&d);
    assert!(lost.iter().any(|l| l.contains("spacing of table cells")), "{lost:?}");
    // a definition cut short before the spacing: the default, not nothing
    let (b, at) = file_51();
    let start = b.windows(2).position(|w| w == [0xD2, 0x0B]).unwrap();
    let ln = u16::from_le_bytes([b[start + 2], b[start + 3]]) as usize;
    let keep = at + 4 - (start + 4); // payload bytes up to the middle of the spacing
    let mut cut = b[..start].to_vec();
    let nl = (keep + 4) as u16;
    cut.extend_from_slice(&[0xD2, 0x0B]);
    cut.extend_from_slice(&nl.to_le_bytes());
    cut.extend_from_slice(&b[start + 4..start + 4 + keep]);
    cut.extend_from_slice(&nl.to_le_bytes());
    cut.extend_from_slice(&[0x0B, 0xD2]);
    cut.extend_from_slice(&b[start + 4 + ln..]);
    let d = crate::wp5::read(&cut).unwrap();
    assert_eq!(pads_of(&d), def);
}

// ------------------------------------------------- Fill Style and Color

fn cell_fill(wp: &Wp) -> Option<crate::linefill::Fill> {
    let e = wp.ed_ref();
    let t = table_at(&e.doc.els, e.cursor).unwrap();
    let (r, c) = t.locate(e.cursor).unwrap();
    crate::tables::tblx::Info::of(&e.doc.els, &t).look(r, c).fill
}

#[test]
fn fill_style_and_color_as_6_2() {
    let mut wp = edit(0, 3, 3, 0, 0, 0);
    keys(&mut wp, "6f");
    let s = screen(&wp);
    assert!(s.contains("═ Fill Style and Color ═") && s.contains("1. Fill Style...           [None]") && s.contains("2. Foreground Color...") && s.contains("3. Background Color..."), "{s}");
    // placed over Table Lines as 6.2 places it, the focus on OK
    let (c, r) = find(&wp, "╔═════════════════ Fill Style and Color");
    assert_eq!((c, r), (13, 6), "{s}");
    assert!(focused(&wp, " OK "), "{s}");
    // without a fill there are no colours to choose: dim, 2 does nothing
    keys(&mut wp, "2");
    assert!(!screen(&wp).contains("═ Foreground Color ═"));
    // 1: the list of fills; 20% chosen is in the cell at once
    keys(&mut wp, "1");
    assert!(screen(&wp).contains("Fill Styles"), "{}", screen(&wp));
    f(&mut wp, F::Down, 2);
    f(&mut wp, F::Enter, 1);
    let s = screen(&wp);
    assert!(s.contains("1. Fill Style...           20% Shaded Fill") && s.contains("2. Foreground Color...     Black") && s.contains("3. Background Color...     White"), "{s}");
    assert_eq!(cell_fill(&wp).map(|f| f.pct), Some(20));
    // C (Foreground Color): a colour of the box Color Selection
    keys(&mut wp, "c");
    assert!(screen(&wp).contains("═ Color Selection ═"), "{}", screen(&wp));
    f(&mut wp, F::Down, 2);
    f(&mut wp, F::Enter, 1);
    assert!(cell_fill(&wp).is_some_and(|f| f.fg.is_some()), "{}", screen(&wp));
    assert!(!screen(&wp).contains("Foreground Color...     Black"), "{}", screen(&wp));
    // Esc takes it all back
    f(&mut wp, F::Esc, 1);
    assert!(screen(&wp).contains("═ Table Lines ═") && !screen(&wp).contains("Fill Style and Color"));
    assert_eq!(cell_fill(&wp), None);
    assert!(screen(&wp).contains("F. Fill...    [None]"), "{}", screen(&wp));
    // OK keeps it, as one step for Undo
    keys(&mut wp, "fy");
    f(&mut wp, F::Down, 3);
    f(&mut wp, F::Enter, 1);
    f(&mut wp, F::Enter, 1);
    assert!(screen(&wp).contains("F. Fill...    30% Shaded Fill"), "{}", screen(&wp));
    f(&mut wp, F::Exit, 1);
    f(&mut wp, F::Exit, 1);
    assert_eq!(cell_fill(&wp).map(|f| f.pct), Some(30));
    assert!(wp.ed().undo());
    assert_eq!(cell_fill(&wp), None);
    // Black & White: the buttons between parentheses, Graphics Mode
    // (not in this program) without them
    let mut wp = edit(0, 3, 3, 0, 0, 0);
    wp.settings.colors = "mono".into();
    wp.apply_doc_theme();
    keys(&mut wp, "6f");
    let s = screen(&wp);
    assert!(dlg::parens() && (s.contains("( OK )") || s.contains("(   OK   )")) && s.contains("(Cancel)") && s.contains("  Graphics Mode  ") && !s.contains("(Graphics Mode)"), "{s}");
    dlg::set(false);
}

#[test]
fn quickmenu_table_edit_opens_table_edit() {
    let mut wp = doc(1, 3, 2, 1, 0, 0);
    crate::compat::set(&mut wp.settings, "rightclick", true);
    crate::compat::load(&wp.settings);
    screen(&wp);
    // a right click into the first cell, T: Table Edit, not Columns/Tables
    let (c, r) = (0..wp.rows).find_map(|r| (0..wp.cols).find(|&c| wp.doc_index_at(c, r) == Some(wp.ed_ref().cursor)).map(|c| (c, r))).unwrap();
    assert!(crate::quickmenu::right_click(&mut wp, c, r));
    assert!(screen(&wp).contains("Table Edit"), "{}", screen(&wp));
    keys(&mut wp, "t");
    crate::compat::load(&crate::settings::Settings::default());
    let s = screen(&wp);
    assert!(in_table_edit(&wp) && !s.contains("═ Columns/Tables ═"), "{s}");
    dlg::set(false);
}
