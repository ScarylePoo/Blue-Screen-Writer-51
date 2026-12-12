//! Product commands of the 6.x macro language (see `mac6c.rs`): the
//! `…Dlg` commands.  Each opens the program's own screen for the function
//! (the screen the key or the menu choice pushes) and leaves the user in
//! it; the interpreter waits until the screen is closed, or goes on at
//! once under DLGINPUT(On!), where the macro answers the screen.
//!
//! Where 6.x has a box of its own for something this program asks on a
//! screen one level up, the command opens that screen (said at the
//! command).  A dialog of something the program does not have has no
//! handler.

use crate::doc::{Code, El, NoteKind};
use crate::gfx::BoxKind;
use crate::keys::Func;
use crate::mac6_vm::{H, R, Stop, err, ok};
use crate::screens::{MenuLine, Next, Prompt};
use crate::ui::{Screen, Wp};

// ----------------------------------------------------------------- helpers

fn show(wp: &mut Wp, s: Box<dyn Screen>) -> R {
    wp.push(s);
    ok()
}

/// What a menu choice gives: a screen to show, or it has acted already.
fn next(wp: &mut Wp, n: Next) -> R {
    if let Some(s) = n {
        wp.push(s);
    }
    ok()
}

/// The screen of a function key.
fn func(wp: &mut Wp, f: Func) -> R {
    wp.edit_func(f, 0);
    ok()
}

/// The same with Home before the key (the extended searches).
fn home(wp: &mut Wp, f: Func) -> R {
    wp.edit_func(f, 1);
    ok()
}

fn block_on(wp: &Wp) -> bool {
    wp.ed_ref().block_anchor.is_some()
}

fn in_table(wp: &Wp) -> bool {
    let e = wp.ed_ref();
    crate::tables::table_at(&e.doc.els, e.cursor).is_some()
}

/// A box of Table Edit: only with the cursor in a table.
fn table(wp: &mut Wp, f: impl FnOnce(&mut Wp) -> Next) -> R {
    if !in_table(wp) {
        return err("Not in a table");
    }
    let n = f(wp);
    next(wp, n)
}

/// Table Edit for the table at the cursor, else the last one before it, else the next one.
fn table_edit(wp: &mut Wp) -> R {
    if !in_table(wp) {
        let e = wp.ed();
        let cur = e.cursor.min(e.doc.els.len());
        let is_def = |el: &El| matches!(el, El::Code(Code::TblDef { .. }));
        let found = e.doc.els[..cur].iter().rposition(is_def).or_else(|| e.doc.els[cur..].iter().position(is_def).map(|p| p + cur));
        let Some(t) = found.and_then(|def| crate::tables::parse(&e.doc.els, def)) else { return Err(Stop::NotFound) };
        crate::tables::goto_cell(e, &t, 0, 0);
        wp.after_edit();
    }
    show(wp, Box::new(crate::tables::TableEdit::default()))
}

/// Columns, then rows, then the table and Table Edit (as Alt-F7, Tables, Create).
fn table_create(wp: &mut Wp) -> R {
    if in_table(wp) {
        return err("Already in a table");
    }
    show(
        wp,
        Prompt::new("Number of Columns:", "3", |_wp, s| {
            let cols: usize = s?.trim().parse().ok().filter(|c| (1..=32).contains(c))?;
            Some(Prompt::new("Number of Rows:", "1", move |wp, s| {
                let rows: usize = s?.trim().parse().ok().filter(|r| (1..=32765).contains(r))?;
                let e = wp.ed();
                let f = e.format_state_at(e.cursor);
                let els = crate::tables::new_table(cols, rows, e.doc.init.page_width - f.left - f.right);
                if e.cursor > 0 && !matches!(e.doc.els.get(e.cursor - 1), Some(El::Code(Code::HRt))) {
                    e.insert_code(Code::HRt);
                }
                let at = e.cursor;
                e.insert_els(&els);
                e.relayout();
                if let Some(t) = crate::tables::parse(&e.doc.els, at) {
                    crate::tables::goto_cell(e, &t, 0, 0);
                }
                wp.after_edit();
                Some(Box::new(crate::tables::TableEdit::default()) as Box<dyn Screen>)
            }) as Box<dyn Screen>)
        }),
    )
}

/// Mark the Block for the table of contents or a list: the question for the level or number.
fn mark_block(wp: &mut Wp, list: bool) -> R {
    if !block_on(wp) {
        return err("Block not on");
    }
    let (label, max) = if list { ("List Number:", 10) } else { ("ToC Level:", 5) };
    show(
        wp,
        Prompt::new(label, "", move |wp, s| {
            let n: u8 = s?.trim().parse().ok().filter(|n| (1..=max).contains(n))?;
            crate::marktext::mark_block(wp, list, n);
            None
        }),
    )
}

/// The kinds of graphics box, then Create, Edit, New Number, Options of the kind.
fn box_kinds() -> Box<dyn Screen> {
    MenuLine::new(&["~Figure Box", "~Table Box", "Text ~Box", "~User Box", "~Equation Box"], |_wp, k| {
        Some(crate::gfxui::box_menu([BoxKind::Figure, BoxKind::Table, BoxKind::Text, BoxKind::User, BoxKind::Equation][k]))
    })
    .title62("Graphics Boxes")
}

/// Bookmark (`bookmark`) or Hypertext of the Mark box of 6.x; the 5.1 menus have both on one line.
fn link(wp: &mut Wp, bookmark: bool) -> R {
    if !crate::dlg::on() {
        return show(wp, crate::docinfo::link_menu());
    }
    if bookmark {
        return show(wp, MenuLine::new(&["~Create...", "~Find..."], |wp, k| crate::docinfo::link_pick(wp, 1 + k)).title62("Bookmark"));
    }
    show(wp, MenuLine::new(&["~Create Link...", "~Jump to the Link at the Cursor"], |wp, k| crate::docinfo::link_pick(wp, k * 3)).title62("Hypertext"))
}

fn note_options(wp: &mut Wp, kind: NoteKind) -> R {
    let s = crate::notes::options(wp, kind);
    show(wp, s)
}

/// Choice `k` of the Mark Text menu (0 Cross-Ref, 1 Subdoc, 2 Index, 3 ToA Short Form, 4 Define, 5 Generate).
fn mark(wp: &mut Wp, k: usize) -> R {
    let n = crate::marktext::mark_pick(wp, k);
    next(wp, n)
}

/// Choice `k` of Mark Text, Generate (0 Remove Redline, 1 Compare, 3 Condense, 4 Generate).
fn generate(wp: &mut Wp, k: usize) -> R {
    let n = crate::marktext::generate_pick(wp, k);
    next(wp, n)
}

// ---------------------------------------------------------------- commands

pub const CMDS: &[(&str, H)] = &[
    // ---- the function keys
    ("FormatDlg", |wp, _| func(wp, Func::Format)),
    ("FontDlg", |wp, _| func(wp, Func::Font)),
    ("SetupDlg", |wp, _| func(wp, Func::Setup)),
    ("DateDlg", |wp, _| func(wp, Func::DateOutline)),
    ("PrintDlg", |wp, _| func(wp, Func::Print)),
    ("ScreenDlg", |wp, _| func(wp, Func::Screen)),
    ("MarkTextDlg", |wp, _| func(wp, Func::MarkText)),
    ("ColumnsTablesDlg", |wp, _| func(wp, Func::ColumnsTable)),
    ("GraphicsDlg", |wp, _| func(wp, Func::Graphics)),
    ("NotesDlg", |wp, _| func(wp, Func::Footnote)),
    ("MergeSortDlg", |wp, _| func(wp, Func::MergeSort)),
    ("MergeCodesDlg", |wp, _| func(wp, Func::MergeCodes)),
    ("StyleDlg", |wp, _| func(wp, Func::Style)),
    ("MoveDlg", |wp, _| func(wp, Func::Move)),
    ("GoToDlg", |wp, _| func(wp, Func::GoTo)),
    ("ShellDlg", |wp, _| func(wp, Func::Shell)),
    ("SpellerDlg", |wp, _| func(wp, Func::Spell)),
    ("ComposeDlg", |wp, _| func(wp, Func::Compose)),
    // (the characters of the character sets are typed through Compose here)
    ("WPCharDlg", |wp, _| func(wp, Func::Compose)),
    ("PullDownDlg", |wp, _| func(wp, Func::MenuBar)),
    ("KeyboardLayoutDlg", |wp, _| func(wp, Func::Keyboard)),
    ("DeleteToEndOfPageDlg", |wp, _| func(wp, Func::DelEop)),
    // ---- files
    ("FileOpenDlg", |wp, _| func(wp, Func::Retrieve)),
    ("FileRetrieveDlg", |wp, _| func(wp, Func::Retrieve)),
    ("FileOpenAsCopyDlg", |wp, _| {
        crate::menubar::open_as_copy(wp);
        ok()
    }),
    ("FileManagerDlg", |wp, _| func(wp, Func::List)),
    // (the list itself, of the directory File Manager suggests)
    ("FileListDlg", |wp, _| {
        let dir = wp.home_dir().unwrap_or_else(|| wp.cwd.clone());
        show(wp, Box::new(crate::filelist::FileList::open(dir, "*.*".into())))
    }),
    ("QuickFinderDlg", |wp, _| {
        let ctx = wp.cwd.clone();
        show(wp, crate::quickfinder::finder(None, ctx))
    }),
    ("CloseDlg", |wp, _| func(wp, Func::Exit)),
    // (asks for the first document with unsaved changes; with none the program ends)
    ("ExitWordPerfectDlg", |wp, _| {
        crate::menubar::exit_all(wp);
        ok()
    }),
    // (the Block, or without one the whole document)
    ("AppendFilenameDlg", |wp, _| {
        let els = wp.ed_ref().block_els().unwrap_or_else(|| wp.ed_ref().doc.els.clone());
        wp.ed().block_anchor = None;
        show(wp, crate::colmove::append_prompt(els))
    }),
    ("DocSummaryDlg", |wp, _| show(wp, crate::menus::summary_form())),
    ("DocSummarySetupDlg", |wp, _| show(wp, crate::summary62::setup_form())),
    // (Append To, then the Block, or without one the whole document, is deleted)
    ("DeleteAppendFilenameDlg", |wp, _| {
        show(
            wp,
            Prompt::new("Append to:", "", |wp, s| {
                let s = s?;
                if s.trim().is_empty() {
                    return None;
                }
                let els = wp.ed_ref().block_els().unwrap_or_else(|| wp.ed_ref().doc.els.clone());
                let p = match crate::mac6c::file_path(wp, &s) {
                    Ok(p) => crate::fileio::with_default_ext(&p),
                    Err(Stop::Error(m)) => {
                        wp.flash(&format!("ERROR: {m}"));
                        return None;
                    }
                    Err(_) => return None,
                };
                if let Err(e) = crate::fileio::append(&p, &els, &wp.ed_ref().doc) {
                    wp.flash(&format!("ERROR: {e}"));
                    return None;
                }
                let e = wp.ed();
                if e.block_anchor.is_some() {
                    e.delete_block();
                } else {
                    e.snapshot();
                    let n = e.doc.els.len();
                    e.delete_range(0, n, true);
                }
                wp.after_edit();
                None
            }),
        )
    }),
    // (the Sort/Setup box of the list of the directory File Manager suggests; it returns to the list)
    ("FileManagerSetupDlg", |wp, _| {
        let dir = wp.home_dir().unwrap_or_else(|| wp.cwd.clone());
        match crate::filelist::FileList::open(dir, "*.*".into()).sort_setup() {
            crate::ui::Outcome::Replace(s) | crate::ui::Outcome::Push(s) => show(wp, s),
            _ => ok(),
        }
    }),
    ("PersonalInfoDlg", |wp, _| {
        let s = crate::persinfo::Info::new(wp, None);
        show(wp, Box::new(s))
    }),
    ("PrinterControlDlg", |wp, _| {
        let s = crate::printx::ControlPrinter::new(wp);
        show(wp, Box::new(s))
    }),
    ("WPHelpDlg", |wp, _| func(wp, Func::Help)),
    // ---- edit and search
    ("SearchBackwardDlg", |wp, _| func(wp, Func::SearchBack)),
    ("ReplaceDlg", |wp, _| func(wp, Func::Replace)),
    ("ExtendedSearchDlg", |wp, _| home(wp, Func::SearchFwd)),
    ("ExtendedBackwardSearchDlg", |wp, _| home(wp, Func::SearchBack)),
    ("ExtendedReplaceDlg", |wp, _| home(wp, Func::Replace)),
    // (the key turns a Block off instead: nothing to show then)
    ("UndeleteDlg", |wp, _| if block_on(wp) { ok() } else { func(wp, Func::Cancel) }),
    // (only with a Block on)
    ("ConvertCaseDlg", |wp, _| if block_on(wp) { func(wp, Func::Switch) } else { ok() }),
    ("SwitchDlg", |wp, _| {
        crate::doclist::open(wp);
        ok()
    }),
    ("WindowDlg", |wp, _| {
        let cur = wp.doc_rows().to_string();
        show(
            wp,
            Prompt::new("Number of lines in this window:", &cur, |wp, s| {
                if let Some(n) = s.and_then(|s| s.trim().parse::<usize>().ok()) {
                    wp.set_window(n);
                }
                None
            }),
        )
    }),
    ("LineDrawDlg", |wp, _| show(wp, Box::new(crate::linedraw::LineDraw::new()))),
    ("BookmarkDlg", |wp, _| link(wp, true)),
    ("HypertextDlg", |wp, _| link(wp, false)),
    // ---- format
    ("FormatLineDlg", |wp, _| show(wp, crate::fmtmenu::format_line())),
    ("FormatMarginsDlg", |wp, _| show(wp, crate::fmtmenu::format_margins())),
    ("FormatPageDlg", |wp, _| show(wp, crate::fmtmenu::format_page())),
    ("FormatDocDlg", |wp, _| show(wp, crate::fmtmenu::format_document())),
    ("FormatOtherDlg", |wp, _| show(wp, crate::fmtmenu::format_other())),
    ("FormatCharacterDlg", |wp, _| show(wp, crate::fmtmenu::format_character())),
    ("HeaderFooterWatermarkDlg", |wp, _| show(wp, crate::fmtmenu::format_header_footer())),
    ("TabDlg", |wp, _| {
        let s = crate::tabset::TabRuler::new(wp);
        show(wp, Box::new(s))
    }),
    ("LineNumberingDlg", |wp, _| {
        let s = crate::fmtmenu::line_numbering(wp);
        show(wp, s)
    }),
    ("PageNumberingDlg", |wp, _| show(wp, crate::fmtmenu::page_numbering())),
    ("PageSuppressDlg", |wp, _| show(wp, crate::fmtmenu::suppress_form())),
    ("PaperSizeTypeDlg", |wp, _| {
        let s = crate::fmtmenu::PaperList::new(wp);
        show(wp, Box::new(s))
    }),
    ("LabelsDlg", |wp, _| {
        let s = crate::fmtmenu::PaperList::labels(wp);
        show(wp, Box::new(s))
    }),
    // (Subdivide Page is a line of the Page screen)
    ("SubdividePageDlg", |wp, _| show(wp, crate::fmtmenu::format_page())),
    // (the box of Character Format, Special Codes; the 5.1 menus have none: the same box)
    ("SpecialCodesDlg", |wp, _| {
        let s = crate::spcodes62::open(wp);
        show(wp, s)
    }),
    ("DelayCodesDlg", |wp, _| {
        crate::pagex::delay_menu(wp);
        ok()
    }),
    ("EnvelopeDlg", |wp, _| {
        crate::envelope::menu(wp);
        ok()
    }),
    ("AdvanceDlg", |wp, _| show(wp, crate::fmtmenu::advance_menu())),
    // (Language is a line of the Other screen)
    ("LanguageSelectDlg", |wp, _| show(wp, crate::fmtmenu::format_other())),
    ("PrinterFunctionsDlg", |wp, _| show(wp, crate::fmtmenu::printer_functions())),
    ("OverstrikeCreateDlg", |wp, _| {
        let n = crate::fmtmenu::overstrike_do(wp, 0);
        next(wp, n)
    }),
    ("OverstrikeEditDlg", |wp, _| {
        let n = crate::fmtmenu::overstrike_do(wp, 1);
        next(wp, n)
    }),
    // (the document's codes are edited as a text of their own: no wait)
    ("InitialCodesDocDlg", |wp, _| {
        crate::subedit::edit_initial_codes(wp);
        ok()
    }),
    ("InitialCodesSetupDlg", |wp, _| {
        crate::setup::edit_initial_codes(wp);
        ok()
    }),
    ("MakeItFitDlg", |wp, _| {
        let s = crate::extras::fit_screen(wp);
        show(wp, s)
    }),
    ("QuickFormatDlg", |wp, _| {
        crate::extras::quickformat(wp);
        ok()
    }),
    ("ColumnsDefinitionDlg", |wp, _| show(wp, crate::columns::columns_menu_line())),
    // (Define is a choice of the Math menu)
    ("MathDefinitionDlg", |wp, _| show(wp, crate::math::math_columns_menu())),
    // ---- font
    ("ColorDlg", |wp, _| {
        crate::pcolor::open(wp);
        ok()
    }),
    ("HiddenTextDlg", |wp, _| {
        crate::extras::hidden_text(wp);
        ok()
    }),
    ("DropCapDlg", |wp, _| {
        crate::extras::drop_cap(wp);
        ok()
    }),
    // (one screen holds the drop cap and its definition; 6.2: the box
    // Edit Drop Cap Definition)
    ("DropCapCustomDlg", |wp, _| {
        if crate::dlg::on() {
            return show(wp, crate::dropcap62::edit_box(wp));
        }
        crate::extras::drop_cap(wp);
        ok()
    }),
    // ---- date, outline, styles
    ("DateFormatDlg", |wp, _| {
        let cur = wp.date_format();
        show(
            wp,
            Prompt::new("Date Format:", &cur, |wp, s| {
                if let Some(s) = s {
                    wp.set_date_format(&s);
                }
                None
            })
            .keep_text(),
        )
    }),
    ("OutlineDlg", |wp, _| show(wp, crate::styles_ui::outline_menu())),
    // (the numbering styles of an outline are in Paragraph Number Definition)
    ("OutlineStyleDlg", |wp, _| {
        let s = crate::styles_ui::define_screen(wp);
        show(wp, s)
    }),
    // ---- notes
    ("FootnoteEditDlg", |wp, _| show(wp, crate::subedit::note_menu(NoteKind::Foot))),
    ("EndnoteEditDlg", |wp, _| show(wp, crate::subedit::note_menu(NoteKind::End))),
    ("FootnoteSetNumberDlg", |wp, _| show(wp, crate::notes::new_number(NoteKind::Foot))),
    ("EndnoteSetNumberDlg", |wp, _| show(wp, crate::notes::new_number(NoteKind::End))),
    ("FootnoteOptionsDlg", |wp, _| note_options(wp, NoteKind::Foot)),
    ("EndnoteOptionsDlg", |wp, _| note_options(wp, NoteKind::End)),
    ("EndnotePlacementDlg", |wp, _| show(wp, crate::notes::placement())),
    // (the styles of the number in the text and in the note are lines of Options)
    ("FootnoteStyleDlg", |wp, _| note_options(wp, NoteKind::Foot)),
    ("FootnoteStyleInDocDlg", |wp, _| note_options(wp, NoteKind::Foot)),
    ("EndnoteStyleDlg", |wp, _| note_options(wp, NoteKind::End)),
    ("EndnoteStyleInDocDlg", |wp, _| note_options(wp, NoteKind::End)),
    // ---- mark text
    ("IndexMarkDlg", |wp, _| mark(wp, 2)),
    ("ToAMarkShortFormDlg", |wp, _| mark(wp, 3)),
    // (with the Block on: the Mark menu of the Block, where ToA asks for section and full form)
    ("ToAMarkFullFormDlg", |wp, _| if block_on(wp) { func(wp, Func::MarkText) } else { err("Block not on") }),
    ("ToAEditFullFormDlg", |wp, _| {
        crate::marktext::edit_full_form(wp);
        ok()
    }),
    ("ToCMarkDlg", |wp, _| mark_block(wp, false)),
    ("ListMarkDlg", |wp, _| mark_block(wp, true)),
    // (Reference, Target, Both: the three choices of one screen)
    ("CrossRefMarkReferenceDlg", |wp, _| mark(wp, 0)),
    ("CrossRefMarkTargetDlg", |wp, _| mark(wp, 0)),
    ("CrossRefMarkBothDlg", |wp, _| mark(wp, 0)),
    // (the definitions are the choices of Mark Text, Define)
    ("ToCDefinitionDlg", |wp, _| mark(wp, 4)),
    ("ListDefinitionDlg", |wp, _| mark(wp, 4)),
    ("IndexDefinitionDlg", |wp, _| mark(wp, 4)),
    ("ToADefinitionDlg", |wp, _| mark(wp, 4)),
    ("SubdocDlg", |wp, _| mark(wp, 1)),
    ("GenerateDlg", |wp, _| if crate::dlg::on() { generate(wp, 4) } else { mark(wp, 5) }),
    ("DocCompareDlg", |wp, _| generate(wp, 1)),
    ("DocCompareRemoveRedlineDlg", |wp, _| generate(wp, 0)),
    ("MasterDocCondenseDlg", |wp, _| generate(wp, 3)),
    // (the program expands every subdocument without asking which: nothing to wait for)
    ("MasterDocExpandDlg", |wp, _| generate(wp, 2)),
    // ---- graphics
    // (6.2: the box of Graphics Boxes, Create and Edit, as the menus open them)
    ("BoxCreateDlg", |wp, _| {
        let b = crate::gfxui::new_box(wp, BoxKind::Figure);
        if crate::dlg::on() {
            return show(wp, crate::gboxdlg::editor(b, None));
        }
        show(wp, Box::new(crate::gfxui::DefScreen::new(b, None)))
    }),
    // (the kind first, then Edit asks for the number)
    ("BoxEditDlg", |wp, _| {
        if crate::dlg::on() {
            let s = crate::gboxdlg::select_box(wp);
            return show(wp, s);
        }
        show(wp, box_kinds())
    }),
    // (the styles of the boxes are the Options of each kind here)
    ("BoxStyleDlg", |wp, _| show(wp, box_kinds())),
    ("LineStyleDlg", |wp, _| {
        crate::linefill::open_line_styles(wp);
        ok()
    }),
    // (Horizontal or Vertical, to create or to edit; 6.2: as Graphics Lines,
    // Create and Edit open them, Edit the line nearest the cursor)
    ("LineCreateDlg", |wp, _| show(wp, if crate::dlg::on() { crate::gfxui::create_line62() } else { crate::gfxui::line_menu() })),
    ("LineEditDlg", |wp, _| {
        if !crate::dlg::on() {
            return show(wp, crate::gfxui::line_menu());
        }
        // (none: the message of the menu, an error that ends the macro)
        match crate::gfxui::edit_nearest_line(wp) {
            Some(s) => show(wp, s),
            None => ok(),
        }
    }),
    // (Paragraph or Page, then the border)
    ("TextBorderDlg", |wp, _| show(wp, crate::borders::menu())),
    // ---- tables
    ("TableDlg", |wp, _| table_edit(wp)),
    ("TableEditDlg", |wp, _| table_edit(wp)),
    ("TableCreateDlg", |wp, _| table_create(wp)),
    ("TableCellFormatDlg", |wp, _| table(wp, |_| Some(crate::tables::table62::cell_format(None)))),
    ("TableColumnFormatDlg", |wp, _| table(wp, |_| Some(crate::tables::table62::column_format(None)))),
    ("TableFormatRowDlg", |wp, _| table(wp, |_| Some(crate::tables::table62::row_format()))),
    ("TableFormatDlg", |wp, _| table(wp, |_| Some(crate::tables::table62::table_format()))),
    ("TableFormulaDlg", |wp, _| table(wp, |_| Some(if crate::dlg::on() { crate::tables::table62::formula_box() } else { crate::math::table_math_menu(None) }))),
    // (the 5.1 menus ask for rows or columns in Table Edit)
    ("TableInsertDlg", |wp, _| if crate::dlg::on() { table(wp, |_| Some(crate::tables::table62::insert_box())) } else { table_edit(wp) }),
    // (Del, Move/Copy, Lines and Split are asked for in Table Edit)
    ("TableDeleteDlg", |wp, _| table_edit(wp)),
    ("TableMoveCopyDlg", |wp, _| table_edit(wp)),
    ("TableCellCopyDlg", |wp, _| table_edit(wp)),
    ("TableLinesDlg", |wp, _| table_edit(wp)),
    ("TableCellSplitDlg", |wp, _| table_edit(wp)),
    // (Cell, Column, Row, Table, Block and List are the choices of Names)
    ("TableNameDlg", |wp, _| table(wp, |wp| crate::math::table_math_pick(wp, 7, None))),
    ("TableNameCellsDlg", |wp, _| table(wp, |wp| crate::math::table_math_pick(wp, 7, None))),
    ("TableNameCellDlg", |wp, _| table(wp, |wp| crate::math::table_math_pick(wp, 7, None))),
    ("TableNameColumnDlg", |wp, _| table(wp, |wp| crate::math::table_math_pick(wp, 7, None))),
    ("TableNameRowDlg", |wp, _| table(wp, |wp| crate::math::table_math_pick(wp, 7, None))),
    ("TableNameTableDlg", |wp, _| table(wp, |wp| crate::math::table_math_pick(wp, 7, None))),
    ("TableNameBlockDlg", |wp, _| table(wp, |wp| crate::math::table_math_pick(wp, 7, None))),
    ("TableNameListDlg", |wp, _| {
        let n = crate::math::name_list(wp);
        next(wp, n)
    }),
    ("FloatingCellDlg", |wp, _| {
        let s = crate::math::floating_cell(wp);
        show(wp, s)
    }),
    ("FloatingCellCreateDlg", |wp, _| {
        let s = crate::math::floating_cell(wp);
        show(wp, s)
    }),
    ("FloatingCellEditDlg", |wp, _| {
        let s = crate::math::floating_cell(wp);
        show(wp, s)
    }),
    // (Import, Create Link, Edit Link, Link Options: the choices of one menu)
    ("SpreadsheetImportDlg", |wp, _| show(wp, crate::sheet::spreadsheet_menu())),
    ("SpreadsheetCreateLinkDlg", |wp, _| show(wp, crate::sheet::spreadsheet_menu())),
    ("SpreadsheetEditLinkDlg", |wp, _| show(wp, crate::sheet::spreadsheet_menu())),
    ("SpreadsheetLinkOptionsDlg", |wp, _| show(wp, crate::sheet::spreadsheet_menu())),
    // ---- merge and sort
    ("MergeRunDlg", |wp, _| {
        let s = crate::merge::merge62::run_box(wp);
        show(wp, s)
    }),
    ("MergeCodesListDlg", |wp, _| show(wp, crate::merge::CommandList::new())),
    ("SortDlg", |wp, _| {
        if block_on(wp) {
            crate::sort::open_block(wp);
            return ok();
        }
        let n = crate::sort::open_prompts(wp);
        next(wp, n)
    }),
    // ---- macros
    ("MacroPlayDlg", |wp, _| func(wp, Func::Macro)),
    ("MacroRecordDlg", |wp, _| func(wp, Func::MacroDefine)),
    ("MacroControlDlg", |wp, _| func(wp, Func::MacroCommands)),
    ("MacroCommandsDlg", |wp, _| show(wp, crate::wpm::macro_commands_menu())),
    ("MacroAssignVariableDlg", |wp, _| show(wp, crate::wpm::assign_var_screen())),
    // ---- setup
    ("DisplaySetupDlg", |wp, _| show(wp, crate::setup::display())),
    ("MouseSetupDlg", |wp, _| show(wp, crate::envx::mouse())),
    ("EnvironmentSetupDlg", |wp, _| show(wp, crate::setup::environment())),
    ("BeepOptionsDlg", |wp, _| show(wp, crate::setup::beep_options())),
    ("BackupDlg", |wp, _| show(wp, crate::setup::backup())),
    ("LocationOfFilesDlg", |wp, _| show(wp, crate::setup::locations())),
    // (the 5.1 menus have both in Setup, Display)
    ("ScreenSetupDlg", |wp, _| show(wp, if crate::dlg::on() { crate::setup::screen_setup62() } else { crate::setup::display() })),
    ("TextScreenOptionsDlg", |wp, _| show(wp, if crate::dlg::on() { crate::setup::text_mode62() } else { crate::setup::display() })),
    ("QuickCorrectDlg", |wp, _| show(wp, crate::aids::setup_screen())),
];

#[cfg(test)]
mod tests {
    use crate::keys::{Func, Input};
    use crate::mac6_tests::{keys, press, run, start, text, wp};
    use crate::mac6_vm::{is_running, last_error};
    use crate::ui::Wp;

    /// The screen is up and the macro waits; Cancel closes it and the macro goes on.
    fn waits(w: &mut Wp, cmd: &str, ui: &str) {
        let before = text(w);
        start(w, &format!("{cmd} Type(\"z\")"));
        assert!(last_error(w).is_none(), "{cmd} ({ui}): {:?}", last_error(w));
        assert!(w.has_screens(), "{cmd} ({ui}): no screen");
        assert!(is_running(w), "{cmd} ({ui}): the macro does not wait");
        assert_eq!(text(w), before, "{cmd} ({ui}): the macro went on");
        press(w, Input::Func(Func::Cancel));
        assert!(!w.has_screens(), "{cmd} ({ui}): Cancel does not close it");
        assert!(!is_running(w), "{cmd} ({ui}): the macro still runs");
        assert!(text(w).contains('z'), "{cmd} ({ui}): the macro did not go on: {:?}", text(w));
    }

    fn both(f: impl Fn(&str)) {
        for on in [false, true] {
            crate::dlg::set(on);
            f(if on { "6.2" } else { "5.1" });
        }
        crate::dlg::set(false);
    }

    #[test]
    fn names_are_commands_of_the_language() {
        let mut seen = std::collections::HashSet::new();
        for (n, _) in super::CMDS {
            assert!(n.ends_with("Dlg"), "{n}");
            assert!(crate::mac6_table::CMDS.iter().any(|c| c.name.eq_ignore_ascii_case(n)), "{n} is not a command");
            assert!(seen.insert(n.to_lowercase()), "{n} twice");
        }
    }

    #[test]
    fn key_dialogs() {
        both(|ui| {
            for cmd in [
                "FormatDlg", "FontDlg", "SetupDlg", "DateDlg", "PrintDlg", "ScreenDlg", "MarkTextDlg", "ColumnsTablesDlg", "GraphicsDlg", "NotesDlg", "MergeSortDlg",
                "MergeCodesDlg", "StyleDlg", "MoveDlg", "GoToDlg", "ShellDlg", "ComposeDlg", "WPCharDlg", "PullDownDlg", "DeleteToEndOfPageDlg", "FileOpenDlg",
                "FileRetrieveDlg", "FileOpenAsCopyDlg", "FileManagerDlg", "CloseDlg", "SearchBackwardDlg", "ReplaceDlg", "ExtendedSearchDlg",
                "ExtendedBackwardSearchDlg", "ExtendedReplaceDlg", "SwitchDlg", "WindowDlg", "MacroPlayDlg", "MacroRecordDlg", "MacroControlDlg",
                "MacroCommandsDlg", "MacroAssignVariableDlg",
            ] {
                waits(&mut wp(), cmd, ui);
            }
        });
    }

    #[test]
    fn format_dialogs() {
        both(|ui| {
            for cmd in [
                "FormatLineDlg", "FormatMarginsDlg", "FormatPageDlg", "FormatDocDlg", "FormatOtherDlg", "FormatCharacterDlg", "HeaderFooterWatermarkDlg",
                "LineNumberingDlg", "PageNumberingDlg", "PageSuppressDlg", "SubdividePageDlg", "DelayCodesDlg", "AdvanceDlg", "LanguageSelectDlg",
                "PrinterFunctionsDlg", "OverstrikeCreateDlg", "MakeItFitDlg", "QuickFormatDlg", "ColumnsDefinitionDlg", "MathDefinitionDlg", "ColorDlg",
                "HiddenTextDlg", "DropCapDlg", "DropCapCustomDlg", "DateFormatDlg", "OutlineDlg", "OutlineStyleDlg", "DocSummaryDlg", "BookmarkDlg", "HypertextDlg",
                "DocSummarySetupDlg", "DeleteAppendFilenameDlg", "BoxStyleDlg", "LineStyleDlg",
                "SpecialCodesDlg",
            ] {
                waits(&mut wp(), cmd, ui);
            }
        });
    }

    #[test]
    fn note_mark_graphics_dialogs() {
        both(|ui| {
            for cmd in [
                "FootnoteEditDlg", "EndnoteEditDlg", "FootnoteSetNumberDlg", "EndnoteSetNumberDlg", "FootnoteOptionsDlg", "EndnoteOptionsDlg", "EndnotePlacementDlg",
                "FootnoteStyleDlg", "EndnoteStyleInDocDlg", "IndexMarkDlg", "ToAMarkShortFormDlg", "CrossRefMarkReferenceDlg", "CrossRefMarkTargetDlg",
                "CrossRefMarkBothDlg", "ToCDefinitionDlg", "ListDefinitionDlg", "IndexDefinitionDlg", "ToADefinitionDlg", "SubdocDlg", "GenerateDlg", "DocCompareDlg",
                "DocCompareRemoveRedlineDlg", "MasterDocCondenseDlg", "BoxCreateDlg", "BoxEditDlg", "LineCreateDlg", "TextBorderDlg",
                "FloatingCellDlg", "FloatingCellCreateDlg", "SpreadsheetImportDlg", "SpreadsheetCreateLinkDlg", "MergeRunDlg", "MergeCodesListDlg", "SortDlg",
            ] {
                waits(&mut wp(), cmd, ui);
            }
        });
    }

    /// The boxes rebuilt in 2.0.10 open from their commands as from the
    /// menus: in 6.2 Special Codes, the Envelope box, the box editor of
    /// Graphics Boxes, Create Graphics Line and the line nearest the cursor;
    /// Edit Line with no line is an error of the macro.
    #[test]
    fn dialogs_of_the_boxes_rebuilt_in_2_0_10() {
        let title = |w: &Wp| {
            let mut g = crate::grid::Grid::new(80, 25, w.theme.normal);
            w.draw(&mut g);
            (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>()).collect::<Vec<_>>().join("\n")
        };
        crate::dlg::set(true);
        for (cmd, shows) in [("SpecialCodesDlg", "Special Codes"), ("EnvelopeDlg", "Envelope"), ("BoxCreateDlg", "Figure"), ("LineCreateDlg", "Create Graphics Line"), ("FontDlg", "Font"), ("DropCapCustomDlg", "Edit Drop Cap Definition"), ("DropCapFontDlg", "Drop Cap Font")] {
            let mut w = wp();
            start(&mut w, &format!("{cmd} Type(\"z\")"));
            assert!(w.has_screens() && is_running(&w), "{cmd}: {:?}", last_error(&w));
            assert!(title(&w).contains(shows), "{cmd}:\n{}", title(&w));
            press(&mut w, Input::Func(Func::Cancel));
            assert!(!w.has_screens() && !is_running(&w) && text(&w) == "z", "{cmd}: {:?}", text(&w));
        }
        // Special Codes: a code picked and inserted is put at the cursor
        let mut w = wp();
        start(&mut w, "SpecialCodesDlg Type(\"z\")");
        keys(&mut w, "h");
        press(&mut w, Input::Func(Func::Exit));
        assert!(!w.has_screens() && !is_running(&w), "{:?}", text(&w));
        assert!(matches!(w.ed_ref().doc.els.first(), Some(crate::doc::El::Code(crate::doc::Code::HardSpace))), "{:?}", w.ed_ref().doc.els);
        // Drop Cap Font by itself: OK gives the paragraph its drop cap
        let mut w = wp();
        start(&mut w, "Type(\"Hello\") DropCapFontDlg Type(\"z\")");
        press(&mut w, Input::Func(Func::Exit));
        assert!(!w.has_screens() && !is_running(&w), "{:?}", last_error(&w));
        assert!(w.ed_ref().doc.els.iter().any(|e| matches!(e, crate::doc::El::Code(crate::doc::Code::Fmt(crate::fmt::Fmt::DropCap { .. })))), "{:?}", w.ed_ref().doc.els);
        // Edit Line: the line before the cursor; none: the error of the menu ends the macro
        let mut w = wp();
        start(&mut w, "LineEditDlg Type(\"z\")");
        assert!(!w.has_screens() && !is_running(&w) && text(&w).is_empty(), "{:?}", w.message);
        assert!(last_error(&w).is_some_and(|m| m.contains("Graphics line not found")), "{:?}", last_error(&w));
        let mut w = wp();
        start(&mut w, "GraphicsLineCreate GraphicsLineEnd(Save!) LineEditDlg Type(\"z\")");
        assert!(w.has_screens() && is_running(&w), "{:?}", last_error(&w));
        press(&mut w, Input::Func(Func::Cancel));
        assert!(!w.has_screens() && !is_running(&w), "{:?}", w.message);
        // 5.1: the line menu, as before
        crate::dlg::set(false);
        waits(&mut wp(), "LineEditDlg", "5.1");
        waits(&mut wp(), "SpecialCodesDlg", "5.1");
    }

    #[test]
    fn setup_dialogs() {
        both(|ui| {
            for cmd in ["DisplaySetupDlg", "EnvironmentSetupDlg", "BackupDlg", "LocationOfFilesDlg", "ScreenSetupDlg", "TextScreenOptionsDlg", "QuickCorrectDlg", "KeyboardLayoutDlg", "MouseSetupDlg", "PersonalInfoDlg", "PrinterControlDlg"] {
                waits(&mut wp(), cmd, ui);
            }
            // Help: Cancel there is a key to explain; Exit leaves it
            let mut w = wp();
            start(&mut w, "WPHelpDlg Type(\"z\")");
            assert!(w.has_screens() && is_running(&w), "{ui}");
            press(&mut w, Input::Func(Func::Exit));
            assert!(!w.has_screens() && !is_running(&w) && text(&w) == "z", "{ui}");
            // File Manager's Sort/Setup goes back to the list: a second Cancel ends the wait
            let mut w = wp();
            start(&mut w, "FileManagerSetupDlg Type(\"z\")");
            assert!(w.has_screens() && is_running(&w), "{ui}");
            press(&mut w, Input::Func(Func::Cancel));
            press(&mut w, Input::Func(Func::Cancel));
            assert!(!w.has_screens() && !is_running(&w), "{ui}");
            assert_eq!(text(&w), "z", "{ui}");
            // the subdocuments are expanded at once (none here): no wait
            assert_eq!(run("MasterDocExpandDlg Type(\"z\")"), "z", "{ui}");
        });
    }

    /// A document with a table of two columns and two rows, the cursor in it (or behind it).
    fn with_table(inside: bool) -> Wp {
        let mut w = wp();
        let e = w.ed();
        let els = crate::tables::new_table(2, 2, 7800);
        e.insert_els(&els);
        e.relayout();
        if inside {
            let t = crate::tables::parse(&e.doc.els, 0).unwrap();
            crate::tables::goto_cell(e, &t, 0, 0);
        } else {
            e.doc_end();
        }
        w.after_edit();
        w
    }

    #[test]
    fn table_dialogs() {
        both(|ui| {
            for cmd in [
                "TableCellFormatDlg", "TableColumnFormatDlg", "TableFormatRowDlg", "TableFormatDlg", "TableFormulaDlg", "TableInsertDlg", "TableNameDlg",
                "TableNameCellDlg", "TableNameBlockDlg", "TableDlg", "TableEditDlg", "TableDeleteDlg", "TableLinesDlg", "ColumnsTablesDlg",
            ] {
                waits(&mut with_table(true), cmd, ui);
            }
            // Table Edit finds the table before the cursor
            waits(&mut with_table(false), "TableEditDlg", ui);
            // no table: not found, an error for the boxes of a table
            let mut w = wp();
            start(&mut w, "ONNOTFOUND(nf) TableEditDlg Type(\"no\") QUIT LABEL(nf) Type(\"nf\")");
            assert_eq!(text(&w), "nf", "{ui}");
            let mut w = wp();
            start(&mut w, "ONERROR(e) TableFormatDlg Type(\"no\") QUIT LABEL(e) Type(\"err\")");
            assert_eq!(text(&w), "err", "{ui}");
            // Create asks for columns and rows, makes the table and ends in Table Edit
            let mut w = wp();
            start(&mut w, "TableCreateDlg");
            keys(&mut w, "2\n3\n");
            assert!(w.has_screens() && is_running(&w), "{ui}");
            let e = w.ed_ref();
            let t = crate::tables::table_at(&e.doc.els, e.cursor).expect("a table");
            assert_eq!((t.cols.len(), t.rows.len()), (2, 3), "{ui}");
            press(&mut w, Input::Func(Func::Exit));
            assert!(!w.has_screens() && !is_running(&w), "{ui}");
        });
    }

    #[test]
    fn block_dialogs() {
        both(|ui| {
            // with a Block on: the case menu, the Mark menu of the Block, Sort of the Block
            for cmd in ["ConvertCaseDlg", "ToAMarkFullFormDlg", "ToCMarkDlg", "ListMarkDlg", "AppendFilenameDlg", "DeleteAppendFilenameDlg", "SortDlg", "MoveDlg"] {
                let mut w = wp();
                start(&mut w, &format!("Type(\"one two\") BlockOn PosLineBeg {cmd} Type(\"z\")"));
                assert!(w.has_screens() && is_running(&w), "{cmd} ({ui})");
                press(&mut w, Input::Func(Func::Cancel));
                assert!(!w.has_screens() && !is_running(&w), "{cmd} ({ui})");
            }
            // without one: nothing to convert, nothing to undelete; marking needs the Block
            assert_eq!(run("ConvertCaseDlg UndeleteDlg Type(\"z\")"), "z", "{ui}");
            assert_eq!(run("ONERROR(e) ToCMarkDlg Type(\"no\") QUIT LABEL(e) Type(\"err\")"), "err", "{ui}");
            assert_eq!(run("ONERROR(e) ToAMarkFullFormDlg Type(\"no\") QUIT LABEL(e) Type(\"err\")"), "err", "{ui}");
            // something deleted: Undelete shows it and waits
            let mut w = wp();
            start(&mut w, "Type(\"one two\") DeleteWord UndeleteDlg Type(\"z\")");
            assert!(w.has_screens() && is_running(&w), "{ui}");
            press(&mut w, Input::Func(Func::Cancel));
            assert!(!is_running(&w), "{ui}");
        });
    }

    #[test]
    fn the_macro_answers_under_dlginput() {
        both(|ui| {
            // a new footnote number, typed by the macro into the question
            let t = run("Type(\"a\") DLGINPUT(On!) FootnoteSetNumberDlg Type(\"7\") HardReturn DLGINPUT(Off!) Type(\"b\")");
            assert!(t.starts_with('a') && t.ends_with('b') && t.contains('7') && t.contains('['), "{ui}: {t}");
            // the Block marked for the table of contents, level 2
            let t = run("Type(\"Head\") BlockOn PosLineBeg DLGINPUT(On!) ToCMarkDlg Type(\"2\") HardReturn DLGINPUT(Off!)");
            assert!(t.contains("Head") && t.matches('[').count() == 2 && t.contains('2'), "{ui}: {t}");
            // a screen opened and left again with ExitDlg; the macro goes on without a key
            assert_eq!(run("DLGINPUT(On!) FormatLineDlg ExitDlg DLGINPUT(Off!) Type(\"z\")"), "z", "{ui}");
            // ExitDlg leaves the whole Format menu at once (measured in the real 6.2; the F7 key comes back to Format); Cancel closes one box
            assert_eq!(run("DLGINPUT(On!) FormatDlg FormatOtherDlg ExitDlg DLGINPUT(Off!) Type(\"z\")"), "z", "{ui}");
            assert_eq!(run("DLGINPUT(On!) FormatDlg FormatOtherDlg CancelKey CancelKey DLGINPUT(Off!) Type(\"z\")"), "z", "{ui}");
            // a second Exit is the key in the document: it asks to save, and the macro's text goes there
            let mut w = wp();
            start(&mut w, "DLGINPUT(On!) FormatDlg FormatOtherDlg ExitDlg ExitDlg DLGINPUT(Off!)");
            assert!(w.has_screens() && !is_running(&w), "{ui}");
        });
    }

    /// The documents' own codes are edited as a text: the macro goes on in it.
    #[test]
    fn initial_codes_are_a_substructure() {
        let mut w = wp();
        start(&mut w, "InitialCodesDocDlg SubstructureExit Type(\"z\")");
        assert!(!is_running(&w));
        assert_eq!(text(&w), "z");
    }
}
