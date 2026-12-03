# Spreadsheets

Spreadsheet import and link bring figures from a spreadsheet into your document, as in WordPerfect 5.1. The program reads today's files, **Excel workbooks (.xlsx)** and **CSV** or tab-separated text files, and the files of the DOS years: **Lotus 1-2-3**, **Quattro Pro**, **old Excel (.xls)**, DIF and SYLK.

The keys on this page are those of the 5.1 interface. Where the 6.2 interface differs, its keys are given as *6.2 interface: …*; the complete list is in [The 6.2 Interface](The-6.2-Interface).

| Interface | Keys |
|---|---|
| 5.1 | **Ctrl-F5**, **5** Spreadsheet |
| 6.2 | **Alt-F7**, **5** Spreadsheet; or **Tools**, **Spreadsheet...** on the menu bar; **Ctrl-F5**, **5** works as well |

Press **Ctrl-F5**, **5**:

```
Spreadsheet: 1 Import; 2 Create Link; 3 Edit Link; 4 Link Options: 0
```

- **Import** copies the data into the document once. Later changes in the spreadsheet do not affect your document.
- **Create Link** copies the data too, but remembers where it came from, so you can update it later when the spreadsheet changes.

In the 6.2 interface the four choices stand in a Spreadsheet box with the same numbers; the Import and Link screens look as in 5.1.

## Importing data

1. Put the cursor where the data should go.
2. Press **Ctrl-F5**, **5**, **1** (Import). The *Spreadsheet: Import* screen shows:

```
1 - Filename
2 - Range
3 - Type                 Table
4 - Perform Import
```

3. The cursor is already at Filename. Type the spreadsheet's file name (with its folder if needed) and press **Enter**. The Range then shows `(All)`.
4. If you want only part of it, press **2** and type the **Range** (see below). Leave it empty for the whole first sheet.
5. Press **3** to choose the **Type**: **1 Table** (the data becomes a table, one cell per spreadsheet cell; the standard) or **2 Text** (the columns are separated by tabs, one line per row).
6. Press **4** (Perform Import).

If the file cannot be read, the Import screen stays open, nothing is brought in, and the bottom line says why: for example `ERROR: File not found -- ` and the name, `ERROR: the workbook is protected with a password`, `ERROR: no sheet Sales` or `ERROR: the range is empty`. Correct the name or the range, then press **4** again. An imported table is an ordinary table: see [Tables, Columns and Math](Tables-Columns-and-Math) for changing it.

## Creating a link

Do the same as for Import, but choose **Ctrl-F5**, **5**, **2** (Create Link), and at the end **4** (Perform Link).

The data is placed between two codes: **[Link:file;range]** at the start (the range is left out when it is the whole sheet) and **[Link End]** at the end. You can see them in Reveal Codes.

Do not edit the text between the link codes: it is replaced the next time the link is updated.

## Updating links

When the spreadsheet has changed:

1. Press **Ctrl-F5**, **5**, **4** (Link Options).
2. Press **1** (Update All Links).

Every link in the document is read again from its file.

*6.2 interface: **Alt-F7**, **5**, **4** Link Options, **1** Update All Links.*

## Editing a link

To change the file, range or type of a link:

1. Put the cursor inside the linked data.
2. Press **Ctrl-F5**, **5**, **3** (Edit Link).
3. Change the settings and press **4** (Perform Link).

If the cursor is not inside a link, the message `ERROR: Not in a spreadsheet link` appears.

## Ranges

| You type | You get |
|---|---|
| *(nothing)* | The whole first sheet (empty rows and columns at the end are left out) |
| `A1:D10` | Cells A1 to D10 of the first sheet |
| `B3` | Only cell B3 |
| `Sheet2` | The whole sheet named Sheet2 |
| `Sheet2!B2:C9` | Cells B2 to C9 of Sheet2 |
| a defined name | A named range from the workbook |

`A1..D10` (the old WordPerfect way) also works. In a Lotus 1-2-3 file with several sheets the sheets are called A, B, C and so on; `B:A1..B:D10` and `B!A1:D10` both mean cells A1 to D10 of the second sheet. A file that has only one sheet and no sheet names (Excel 2 to 4, Lotus 1-2-3 up to 2.x, DIF, SYLK, CSV) takes ranges without a sheet name.

## What is read

- **Excel (.xlsx, .xlsm):** the values of the cells as Excel last calculated them, with all sheets and defined names. Formulas themselves are not taken over, only their results.
- **CSV:** comma- or semicolon-separated text files, as written by Excel and most other programs. The first line decides: a tab there makes it tab-separated, more semicolons than commas make it semicolon-separated. If you have set **Delimited Text Options** in [Setup](Setup) (**Shift-F1**, **3**, **D**), those are used instead.
- **Tab-separated text** (.tsv, .txt).
- **Excel 2 to 2003 (.xls):** all sheets, numbers, texts, dates and times, logical values, error values, the last results of formulas, and defined names that stand for one cell or one block. Workbooks with a password are not read.
- **Lotus 1-2-3 (.wks, .wk1, .wk3, .wk4, .123):** numbers, labels and the last results of formulas. From .wks and .wk1 files also dates, times and named ranges. In .wk3 and later files, dates and times come in as their serial numbers, and named ranges are not read: type the range itself.
- **Quattro Pro (.wq1, .wq2, .wb1, .wb2):** numbers, labels and the last results of formulas; from .wq1 also dates, times and named ranges; from .wb1 and .wb2 all pages with their names. Notebooks of Quattro Pro 7 and later (.wb3, .qpw) are not read.
- **DIF** (.dif) and **SYLK** (.slk): the values. Dates come in as the file holds them: as text from DIF, as serial numbers from SYLK.

An .xlsx or .xlsm file is recognised by its extension; all the other formats are recognised from the contents of the file, so their extension does not matter, and a file that is none of them is read as CSV. Formulas themselves are never taken over, only their results. Numbers come in plainly, without the currency signs, thousands separators or fixed decimals they were displayed with. Dates that the reader recognises come in the Date Format of Setup (**Shift-F1**, **4** Initial Settings, **2** Date Format), whatever date format the spreadsheet used: `March 15, 1994` with the standard format `3 1, 4`, `15.03.1994` with `%1.%2.4`. The hours and minutes of that format are left out. Times come in as hours:minutes, for example `18:00`.

How far each reader was tested: Excel 97 (.xls) with a workbook written by LibreOffice. All other formats only with small files the authors built by hand from the published descriptions of the formats, because no program at hand could write them. In that test workbook a formula with a text result came in as 0, because LibreOffice had stored no result for it. If a file of yours does not come in right, save it as .xlsx or CSV and tell us.

**PlanPerfect** files (.pln) are not read: its file format is not published and the authors had no file to learn from. Save such a file as Lotus 1-2-3 (.wk1) in PlanPerfect.

Lotus 1-2-3, Quattro Pro, Excel `.xls`, DIF and SYLK files can also be opened like a document, with Shift-F10: every sheet becomes a table. CSV and `.xlsx` files open as text that way; bring them in with Import instead. See [Files and Formats](Files-and-Formats#spreadsheet-files).

## In other programs and files

The imported or linked data is ordinary text or an ordinary table in every file format. The link itself (where the data came from) is kept in this program's own .docx files. A WordPerfect 5.1 or WordPerfect 6 file keeps the data but not the link; the program says so when it saves.

## Other ways to use spreadsheet data

- **Merge:** an .xlsx or CSV file, or one of the other spreadsheet files above, can be the data file (secondary file) for form letters. See [Merge and Sort](Merge-and-Sort).
- **Clipboard:** you can also copy cells in Excel and paste them with **Shift-Ins**.
