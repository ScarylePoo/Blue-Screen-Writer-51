# Open items

State of version 2.0.0, unreleased (2026-12-02).  Everything in the original feature backlog
is done, and so is nearly everything WordPerfect 6.2 for DOS had.  This file is the one current
list of what is open: known limits, what was never tried on the real thing, and the faults the
documentation pass for 2.0 found and left.  What 6.2 has and this program does not is listed for
users in the manual page *For WordPerfect 6 Users* ("Not here"); the limits of each feature are in
the **Limits** line of its section in the manual.

## Known limits (stated in the manual)

Layout and editing
- Tables: nested tables (a table in a cell) from Word are flattened to text; text of a cell joined downwards does not flow into the rows below (the first row grows); header rows are not repeated inside text columns; nothing stops a table from growing past the paper edge when its last column is widened
- Formulas follow their cells when rows and columns are inserted, deleted or moved, but not: `[C4]` absolute forms, references from other tables and floating cells, references into rows that left with Split Table, and after a sort
- Footnotes are not split inside text columns (the line with the note moves on instead); elsewhere they are split as in 5.1
- Comment boxes are not shown on the edit screen inside newspaper columns
- Columns: no Line Spacing Between Rows for parallel columns; a column border has one line style for all its lines
- Outline: a document with Delay Codes or a binding width cannot be shown collapsed; Pg and Ln count what is shown
- Page Mode and Graphics Mode: no comments or spelling underline; Table Edit and Line Draw show only the text cursor; split screen, framed and tiled windows show text; a header, footer or note being edited is shown alone
- Graphics boxes: a box attached to columns stands between the margins; boxes cannot avoid or overlap each other; a page box cannot be dragged to another page; EMF, PICT, Lotus PIC and Micrografx pictures are not read; of EPS the preview is used
- Counters: no cross-references to counters; raising a level does not reset the lower levels
- Button Bar: text only, no pictures; .WPB files are not read
- Help: the function-key pages are written around the 5.1 menus (the Index and How Do I give the keys of the interface in use)
- Macros: keystroke macros recorded with menu numbers play correctly only in the interface they were recorded in; of the 6.x language 1180 of 1392 product commands and 199 of 368 system variables are carried out, STEP is missing, only the text of a macro is used (never the compiled form)
- Merge: one Display of Merge Codes setting; no F5 field list at the Field prompt; 16 commands of 6.x are accepted but do nothing
- QuickFinder: own index format; a search without an index skips binary files without a known header (for example WordStar)

Files
- [Color], [Ftn Opt]/[End Opt], [New Ftn/End Num] and [Endnote Placement]: HTML does not carry them (.wp5 does; ODT and RTF carry the colour, the numbering method, the first number and "again on each page")
- .wp5 files, still written as something else although 5.1 has codes for them: styles (prefix packets 0x100+ and the DB codes), paragraph numbers and their definition (D8/1, D2/2), math definitions (D2/0), border options (D2/17), table formulas, locked cells and vertical alignment in cells (DC/0), spreadsheet links, the redline method
- .wpd files: written without a password; what is kept, changed and not kept is `fmt_wp6w::report` and is listed in the manual (Files and Formats)
- 6.x files, not read: the list in the manual (Files and Formats); 6.x keyboards, button bars, printer files, label files and QuickFinder indexes cannot be used
- ODT/RTF: watermarks and graphics boxes of 6.x kinds are not written or read; a page border is one for the whole ODT document; RTF has no page fill
- Spreadsheets: PlanPerfect, Quattro Pro 7 and later and password-protected .xls are not read; dates always come in as day.month.year
- PDF writer (`pdfw.rs`): no real subsetting of OpenType/CFF fonts (unused outlines are only emptied in place; subroutines and the other tables stay), JPEG pictures are not kept as JPEG (all pictures are stored losslessly), no creation date

Platforms
- macOS: opening a file dropped on the app icon / "Open with" (needs the Apple open-file event; dropping on the window works); printing takes neither the copies nor a print quality from the Print screen; the app is not notarised (first start needs Privacy & Security → Open Anyway, or `xattr -rc`)
- Linux and macOS: no registration as the default program

Scripts (from docs/HANDOFF-RTL-CJK.md)
- Vertical text, Ruby, East Asian spell checking, Hebrew dictionary (not shipped)

## Never tested on the real thing
- A physical printer (only Microsoft Print to PDF); trays, bins, duplex units, label sheets
- Linux printing (`print::cups`, `lp`/`lpstat`): compiled and unit-tested on every system, never run against a real CUPS queue
- The macOS app on a real Mac; the macOS code for the print features added in 2.0 was not compiled or run by the authors of that version (only by the CI workflow)
- Microsoft Word round trips (only LibreOffice and generated files)
- Grammar checking against a real LanguageTool server
- WordPerfect 5.1 itself and WordPerfect for Windows: .wp5 and .wpd files, merge files and macros were checked in WordPerfect 6.2 for DOS and LibreOffice only; whether 6.2 compiles macros saved here was not tried
- .wp5 files, not settled with a real WordPerfect (see docs/formats/wp5_document.md §11): the paper size code (the 6.2 used for the checks has no printer and ignores it), baseline placement, the concordance name and the options of a table-of-authorities definition
- Password-protected WordPerfect 6 files on opening
- Style libraries (.STY) made by WordPerfect; the real 6.2 Equation Editor (its screen here follows the 6.2 Help)
- Old formats with made-up test files only: Ami Pro, XyWrite, WordStar, Lotus 1-2-3, Quattro Pro, DIF, SYLK, CGM, HPGL, DXF (the manual's format tables say how each was tested)
- Whatever leaves the program in a headless run: real printing, the print queue, the Printer Properties dialog, the system clipboard, the shell, opening a web address

## Performance and display
- Typing in a 100-page document: ~17 ms per keystroke (full relayout).  Next step
  if needed: incremental layout.
- PRINTER.TST in View Document: line numbers overlap text; the "Print Attributes"
  table imports as plain text; "Extra Large" wraps oddly.
