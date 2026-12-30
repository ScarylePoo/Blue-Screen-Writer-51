# Tables, Columns and Math

**Alt-F7** (Columns/Table) offers:

```
1 Columns; 2 Tables; 3 Math: 0
```

When the cursor is already inside a table, Alt-F7 goes straight to **Table Edit**. *6.2 interface: Alt-F7 opens the Columns/Tables box in a table too, as WordPerfect 6.2 does, with the focus on OK (Enter closes it). **2** opens Tables with the focus on Edit, so **Alt-F7**, **2**, **Enter** (or **Alt-F7**, **2**, **2**) is Table Edit; **Alt-F11** goes straight to Table Edit.*

The keys on this page are those of the 5.1 interface. Where the 6.2 interface differs, its keys are given as *6.2 interface: …*; the complete list is in [The 6.2 Interface](The-6.2-Interface).

*6.2 interface: **Alt-F7** opens the Columns/Tables box: **1** Columns, **2** Tables, **3** Math, **4** Floating Cell, **5** Spreadsheet. The **Table** menu of the menu bar has the table commands as well.*

This page has three parts:

- **[Tables](#tables)**: rows and columns of cells with lines around them, with formulas if you want them.
- **[Text columns](#text-columns)**: text set in two or more columns side by side, like a newspaper.
- **[Math columns](#math-columns)**: sums in columns of figures lined up with tabs, the older way of calculating.

Tables do much more here than in WordPerfect 5.1. The features that came from WordPerfect 6 are marked *From WordPerfect 6.* under their headings, and each has its keys for both interfaces. They are sorted by what they do:

| You want to | Read |
|---|---|
| Make a table, type in it, open Table Edit | [Creating a table](#creating-a-table), [Typing in a table](#typing-in-a-table), [Table Edit](#table-edit) |
| Change rows, columns and cells | [Column widths](#column-widths), [Fixed column width](#fixed-column-width), [Joining and splitting cells](#joining-and-splitting-cells), [Joining and splitting tables](#joining-and-splitting-tables), [A table from text](#a-table-from-text), [Move/Copy](#movecopy) |
| Change how the cells look | [Justification and the Format menu](#justification-and-the-format-menu), [Text attributes of cells and columns](#text-attributes-of-cells-and-columns), [Decimal alignment](#decimal-alignment), [Vertical alignment](#vertical-alignment), [Row height and row margins](#row-height-and-row-margins), [Header rows](#header-rows), [Lines and shading](#lines-and-shading), [Line colours and fill styles](#line-colours-and-fill-styles), [Default line, border and fill of the whole table](#default-line-border-and-fill-of-the-whole-table), [Table Options](#table-options) |
| Show and protect numbers | [Number types](#number-types), [Cell lock](#cell-lock), [Ignore When Calculating](#ignore-when-calculating) |
| Calculate | [Table math](#table-math), [Formula order](#formula-order), [Point Mode](#point-mode), [Formula recognition while typing](#formula-recognition-while-typing), [Formulas follow their cells](#formulas-follow-their-cells), [Functions](#functions), [Names](#names), [Cells of other tables](#cells-of-other-tables), [Data Fill](#data-fill), [Floating cells](#floating-cells) |
| Send the table to another program | [In files and other programs](#in-files-and-other-programs) |

## Tables

A table is made of **cells**. Each cell has an address: the letter of its column and the number of its row, so `B3` is the second column in the third row.

### Creating a table

1. Put the cursor where the table should go (it always starts on its own line).
2. Press **Alt-F7**, **2** (Tables), **1** (Create).
3. Type the `Number of Columns:` (1 to 32; 3 is offered) and press **Enter**. A table has at most 32 columns and 32765 rows, as in 5.1: more is refused with `ERROR: Too many columns` or `ERROR: Too many rows` here, in Table Edit (Size, Ins) and when a block is made a table; Size then leaves the table as it was.
4. Type the `Number of Rows:` (1 is offered) and press **Enter**.

The table is created across the full width between the margins, with equal columns, and **Table Edit** opens (see below). Press **F7** to leave Table Edit and type into the cells.

With **Block** on, Create makes the table from the blocked text instead: see [A table from text](#a-table-from-text).

*6.2 interface: the same keys, or **Table**, **Create Table** on the menu bar, open the box **Create Table**: `1. Columns ▲▼`, `2. Rows ▲▼` and `3. [X] Edit Table`. It opens typing the number of columns (3 is marked; what you type takes its place); **Enter** goes on to the rows, **Enter** once more to OK, and **Enter** on OK (or **F7**) creates the table. ▲ and ▼ (or a click on them) count up and down; without Edit Table the table is made and you stay in the document instead of Table Edit.*

### Typing in a table

- Type into a cell as usual. Text wraps inside the cell; Enter starts a new line inside the cell; the row grows at once.
- **↑** and **↓** go through the lines of the cell and then to the cell above or below in the same column, as in 5.1.
- **Tab** moves to the next cell; in the last cell of a row it goes to the first cell of the next row, and in the very last cell it leaves the table. *6.2 interface:* in the very last cell **Tab** adds a new row at the end of the table, with the lines, fill, attributes, justification and number types of the row above, and puts the cursor into its first cell (as in WordPerfect 6.2; **Ctrl-Z** takes the row back). Table Format (**Alt-F7**, **4**), **R** Auto Row Insert = No makes Tab leave the table instead; Reveal Codes then shows `No Auto Row` in the `[Tbl Opt]` code. **Shift-Tab** moves to the previous cell.
- **Alt + arrow keys** move to the neighbouring cell in that direction.
- While the cursor is in a table, the status line names the cell in front of the document number, for example *Cell B3*, in the text and in Table Edit, as in 5.1.

Codes: **[Tbl Def:…]** starts the table, **[Row]** and **[Cell]** start rows and cells, **[Tbl Off]** ends it. Rows and cells cannot be deleted with Del in the text; use Table Edit. Nothing can be typed or inserted between the codes that start a table: with the cursor among them in Reveal Codes, the text goes in front of the table (among the codes of a later row: into its first cell); a document where an older version let text in there gets it moved in front of the table when it is opened or saved, in every format. PgUp, Go To a page, Ctrl-Home ↑ and Home Home ↑ onto a page that begins with a table put the cursor in front of the table, as in 5.1. Deleting the [Tbl Def] code asks `Delete table structure (text remains)?` Answer **Y** to turn the table back into plain text: the cells of a row are then separated by tabs.

In a cell, Home and then Tab puts in a **[TAB]**. Tab stops relative to the margin count from the left edge of the cell's text, absolute ones from the edge of the paper, as in 5.1. Hard returns at the end of a cell are lines of the cell, and stay when the document is saved in the 5.1 or 6.x format.

### Table Edit

Table Edit is where you change the table itself: its size, its lines, the width of its columns, its formulas. You cannot type text there.

Put the cursor in the table and press **Alt-F7** (*6.2 interface: **Alt-F11**, or **Alt-F7**, **2**, **2***). With the cursor outside a table, **Alt-F7**, **2** Tables, **2** Edit goes into the last table before the cursor (or, before the first table, into the first one after it), in its cell A1, as 5.1 and 6.2 do; only a document without a table answers `ERROR: Not in a table`. The bottom lines show:

```
Table Edit:  Press Exit when done        Cell A1 Doc 1 Pg 1 Ln 1.14" Pos 1.12"
══════════════════════════════════════════════════════════════════════════════
Ctrl-Arrows Column Widths; Ins Insert; Del Delete; Move Move/Copy;
1 Size; 2 Format; 3 Lines; 4 Header; 5 Math; 6 Options; 7 Join; 8 Split: 0
```

The cell the cursor is in is filled with the colour of a block. With Block on, all the cells of the block are filled: the rectangle between the cell where the block starts and the cell of the cursor, both included. (In the document itself a block in a table still takes the text from one place to the other, so whole rows with the up and down arrows.)

| Key | Action |
|---|---|
| **Arrow keys**, **Tab**, **Shift-Tab** | Move from cell to cell. |
| **Home** and an arrow, **End** | **Home**, **↑** or **↓**: the first or last cell of the column; **Home**, **←** or **→** (or **End**): the first or last cell of the row. **Home**, **Home**, **↑** or **↓**: the first or last cell of the table. |
| **PgDn**, **PgUp** (numeric keypad **+**, **-**) | The last or first cell of the column on the screen, then one screen further. |
| **Ctrl-Home** | `Go to`: the name of a cell, such as `b3`, and **Enter**. A cell the table does not have: the last cell. |
| **Mouse** | A click goes to the cell, dragging blocks the cells from there on, a click on a choice of the menu takes it (both interfaces). |
| **Ctrl-Right** / **Ctrl-Left** | Make the current column wider / narrower by 0.1" (see [Column widths](#column-widths)). |
| **Ins** | Insert rows or columns: `Insert: 1 Rows; 2 Columns`, then type how many. They are inserted at the cursor: rows above its row, columns to the left of its column. New rows take the settings of the cells of the cursor's row (lines, shading, attributes, justification, number type, lock), new columns those of the cursor's column and its cells; the text is not copied. New columns take their width from the cursor's column, as WordPerfect 5.1 does: each new column halves the one beside it, so one new column and the cursor's column get half each; two new ones a quarter each and the cursor's column half. (In the 6.2 interface a new column is as wide as the cursor's column while the table still fits between the margins; otherwise they share its width.) The cursor stays in its column, in the first new row (as in WordPerfect 5.1 and 6.2). |
| **Del** | Delete rows or columns: `Delete: 1 Rows; 2 Columns`, then type how many, starting at the cursor. |
| **1 Size** | `1 Rows; 2 Columns`: set the total number of rows or columns. Rows and columns are added or removed at the end of the table; new ones take the settings of the last row or the last column (as in 5.1). The cursor goes into the last new row (column A) or the last new column (first row), as in 5.1; new columns take their width from the last column, each halving the one before it. Behind them: **3 Join with Next Table** and **4 Split Table Here** (see [Joining and splitting tables](#joining-and-splitting-tables)). |
| **2 Format** | **1 Cell**, **2 Column** or **3 Row Height** (see [Justification and the Format menu](#justification-and-the-format-menu)). |
| **3 Lines** | The lines and shading of the cell or the block (see [Lines and shading](#lines-and-shading)). |
| **4 Header** | `Number of header rows:` (see [Header rows](#header-rows)). |
| **5 Math** | Table formulas (see [Table math](#table-math)). |
| **6 Options** | The Table Options screen (see [Table Options](#table-options)). |
| **Ctrl-F4** (Move) | Move, copy or delete a block of cells, rows or columns, and retrieve them (see [Move/Copy](#movecopy)). |
| **Alt-F4** (Block) | Start marking cells: move to the last cell with the arrow keys, then 2 Format (1 Cell: justification, attributes, number type, lock, ignore, vertical alignment for all of them; 2 Column: for all their columns), 3 Lines, 5 Math (8 Names, 9 Fill), 7 Join or Ctrl-F4 Move. A menu left without a choice leaves the block on. Esc switches Block off. |
| **7 Join**, **8 Split** | Join the blocked cells into one; split the cell of the cursor into rows or columns (see [Joining and splitting cells](#joining-and-splitting-cells)). |
| **F7**, **Esc**, **Alt-F7** | Leave Table Edit. |

**In the 6.2 interface** (**Alt-F11**, **Alt-F7**, **2**, **2**, or **Table**, **Edit** on the menu bar) Table Edit shows the table alone, as 6.2 does: the column letters in the top line (where the menu bar was), the table from the line below, its left line four columns from the left edge with the row numbers before it. The text above and below the table is not shown. In a long table the view moves no more than it must to keep the cursor's cell on the screen; when Table Edit closes, the document is shown as it was before. The commands stand in a frame at the bottom:

```
                                       Table_A.A1 Doc 1 Pg 1 Ln 1.08" Pos 1.08"
╔═══ Table_A ═════════════════════ Table Edit ═════════════════════════════════╗
║ Col Width Ctrl ->   Ins   Del   Move/Copy   AutoFill   Calc   Names   Close  ║
║  1 Cell  2 Column  3 Row  4 Table  5 Formula  6 Lines/Fill  7 Join  8 Split  ║
╚══════════════════════════════════════════════════════════════════════════════╝
```

The status line stands above the frame and begins with the table and the cell, `Table_A.A1` (also outside Table Edit while the cursor is in a table); the name of the table stands in the frame. A table that has a name of its own (Names, 4 Table) shows that name. A number, the highlighted letter or a mouse click chooses a command:

| 6.2 key | Command | Opens |
|---|---|---|
| **1** or **C** | Cell | The Cell Format box: Appearance, Size, Normal, Justification, Vertical Alignment, Number Type, Use Column, Lock, Ignore When Calculating |
| **2** or **O** | Column | The Column Format box: Appearance, Size, Normal, Justification, Decimal Align Position, Number Type, Width, Fixed Width, Size Column to Fit. Column Margins shows the margins of the table, dim: a column of its own margins is neither in this program's tables nor in a WordPerfect 5.1 file; Table Format (**4**, **7**) sets them for the whole table |
| **3** or **R** | Row | The Row Format box: row margins, row height, lines of text, Header Row |
| **4** or **T** | Table | The Table Format box: Appearance, Size, Normal, Justification, Decimal Align Position, Number Type, Column Margins, Width, Fixed Width (for every column), Position, Auto Row Insert; the buttons Join with Next Table and Split Table Here |
| **5** or **F** | Formula | The Table Formula box: Formula, Formula Recognition at Document Level, the buttons Functions (F5), Point Mode (F4) and Names (F6) |
| **6** or **L** | Lines/Fill | The Table Lines box: Entire Table (Default Line, Border/Fill), Current Cell or Block (Left, Right, Top, Bottom with what they are, Inside, Outside, Line Color, Fill). **F** Fill opens the box Fill Style and Color: **1** Fill Style opens the Fill Styles box, **2** Foreground Color and **3** Background Color open the Color Selection box (both dim while the cell has no fill; Tab passes over them then). The focus starts on OK; what you choose shows at once, **OK** keeps it as one undo step, **Cancel** or **Esc** takes it back. Graphics Mode (a picture of the fill) is dim. See *Fill Styles and Color Selection* below |
| **7** or **J**, **8** or **S** | Join, Split | Join the blocked cells; the Split Cell box: Columns or Rows, How Many |
| **Ins** or **I**, **Del** or **D** | Ins, Del | The Insert box (Columns or Rows, How Many, Before or After the cursor) and the Delete box (Columns, Rows or Cell Contents, How Many; with Block on Block instead of Cell Contents) |
| **Ctrl-F4** or **M** | Move/Copy | The Move box: Block, Row, Column or Cell, and the buttons Move, Copy, Retrieve, Cancel; Copy of a Cell opens Copy Cell (To Cell, or Down or Right How Many times, which also copies the formula) |
| **U** | AutoFill | Fills a block (see [Data Fill](#data-fill)) |
| **A** | Calc | Calculates all formulas |
| **N** | Names | Cell, Column, Row, Table, Block, List |
| **F7**, **Esc**, **Alt-F7** | Close | Leaves Table Edit; in a box, F7 returns to Table Edit |
| **Ctrl-Del**, **Ctrl-Ins** | | Without a block: Ctrl-Del asks `Delete Row?` (Enter is No; **Y** deletes the row of the cursor), Ctrl-Ins inserts a row before the cursor's row at once. They do the same in a table outside Table Edit. |

The boxes are laid out as in 6.2. Cell Format, Column Format and Table Format have the frames *Attributes* (Appearance and Size as check boxes, Normal), *Alignment* (Justification, and Vertical Alignment or Decimal Align Position), Number Type, and *Use Column* (Cell Format) or *Columns* and *Table Position* (Column and Table Format). A number opens its group: its entries get the numbers 1, 2, 3…, and the number of one sets it at once (**1**, **1** is Bold); a value such as Width or Digits is typed in its place and **Enter** sets it. What a box changes shows in the table at once; **OK** (or **F7**) keeps it as one undo step, **Cancel** (or **Esc**) takes it all back (the document is then not marked as changed). A box opened with Block on and cancelled leaves the block on; Move or Copy in the Move box ends the block (the cells wait for Enter where they go). While a box is open the frame of Table Edit is drawn single-lined and without its titles, as 6.2 draws it.

The Table Formula box opens typing the formula (the cell's formula is marked, the cursor before it: typing takes its place); **Enter** or **F7** ends the typing, **Enter** or **F7** once more (OK) puts the formula into the cell. **F5** lists the functions, **F6** the names of the document, and the one chosen goes into the formula; **F4** Point Mode moves the box out of the way and the frame says `Use arrow keys to define block.` / `Press Enter to exit.` with the buttons Start Block F4, OK and Cancel: move to a cell (**F4** or Block for several) and **Enter** puts it into the formula where the cursor stood. `+`, `=` and `*` typed as the formula are Subtotal, Total and Grand Total. The Table Lines box shows the line of each side of the cell; a side opens the list of line styles ([None], [Default] — the table's own line — and the line styles), Fill the list of fills (shadings of 10 to 100% and the patterns), Line Color gives the lines around the cell or block the current colour or one chosen, each keeping its style.

**Tab, fields and values.** As in 6.2, **Tab** and **Shift-Tab** go from one group of a box to the next (Appearance, Size, Normal, Justification, … OK, Cancel); **Enter** on a group puts the focus into it, where the arrows go among its entries and **Space** ticks one. Tab onto a number or measure (Columns and Rows of Create Table, Width, Column Margins, Digits, How Many, the formula) starts typing in it: the field is drawn between bars, and **Enter** ends the typing with the focus on OK. The arrows only move the focus; they never start typing. Dim entries are passed over. Values (0.083", General, Black, the ticks of check boxes) are shown in the value colour of the scheme, as 6.2 shows them.

**Fill Styles and Color Selection.** The Fill Styles box (the same box as Graphics, Fill Styles, Alt-F9 **4**) lists [None], 10% to 100% Shaded Fill and the six patterns, marked • as library styles, then the fill styles of the document. **1** Select (or **Enter** on the list) takes the style; **2** Create and **3** Edit ask a name and open the fill screen, and keep the style in the document; **4** Delete removes a style of the document; **N** Name Search jumps to the first style whose name begins with what you type. Personal Library, Shared Library, Copy, Save, Retrieve and Options are dim. Tab goes between the list and Close. The Color Selection box lists the palette colours (Black, Red, Green, Blue, Cyan, Magenta, Yellow, White) and has **2** Shade % of Color (typed, or the arrows), **3** Custom Color (the colour mixture screen) and **N** Name Search; Red, Green and Blue show the colour that results. Close takes the colour, Cancel or **Esc** leaves it as it was. Line Color, Choose Color in Table Lines opens the same box. A shade is kept as the colour it makes (Red at 50% is red 255, green and blue 128). In this program's own files the fill and colours of a cell are kept with the cell; a WordPerfect 5.1 file keeps only whether a cell is shaded and the table's shading percent, not the colours.

**Size of the table.** A width given to every column in Table Format keeps the table between the margins, as 6.2 does: the columns get the width one after the other while there is room, and those after take what is left (0.08" at least).

The line above the frame shows the cell address, `Block on` and messages. The complete table of 5.1 keys beside 6.2 keys is in [The 6.2 Interface](The-6.2-Interface#table-edit-alt-f11-or-alt-f7-2-2); each feature below also gives both.

**The extras.** Some choices inside these menus came from WordPerfect 6 and were not in the 5.1 menus. They disappear when **Shift-F1**, **2**, **X** (WordPerfect 6 Extras) is set to Hidden; Table Edit then looks as it did in 5.1.

| Menu | Always there (as in 5.1) | Extras, hidden with the setting |
|---|---|---|
| **1 Size** | 1 Rows, 2 Columns | 3 Join with Next Table, 4 Split Table Here |
| **2 Format**, **1 Cell** | 1 Left, 2 Center, 3 Right, 4 Full, 5 Attributes (1 Size, 2 Appearance, 3 Normal, 4 Reset) | 5 Number Type, 6 Lock, 7 Ignore When Calculating, 8 Vertical Alignment (Attributes is then 9); in Attributes: 5 Decimal Align |
| **2 Format**, **2 Column** | 1 Left, 2 Center, 3 Right, 4 Full, 5 Attributes | 5 Number Type, 7 Decimal Align, 8 Decimal Position, 9 Fixed Width (Attributes is then 6) |
| **2 Format**, **3 Row Height** | all four choices | |
| **3 Lines** | the seven kinds of line; Shade 1 On, 2 Off | 8 More...; Shade 3 Fill Style... |
| **5 Math** | 1 Calculate, 2 Formula, 3 Copy Formula, 4 +, 5 =, 6 * | 7 Functions, 8 Names, 9 Fill |
| **6 Options** | 1 Spacing Between Text and Lines, 2 Display Negative Results, 3 Position of Table, 4 Gray Shading | 5 Number Type of the Table, 6 Formula Recognition while Typing, L Default Line of the Table, B Border/Fill of the Table |

The Floating Cell choice (**Alt-F7**, **3**, **5**) is hidden as well. Hiding the choices does not change a document: number types, names, formulas and floating cells that are already there go on working, and a function can still be typed into a formula. More about the extras: [Two Interfaces, One Program](Two-Interfaces-One-Program).

**Undo and Block.** All editing in a table can be undone with **Ctrl-Z**, one cell or one Table Edit step at a time. In the document (outside Table Edit), a Block that covers only part of a table deletes or copies the text of the cells, not the table's structure; block the whole table (from before it to after it) to delete or move the table itself.

### Column widths

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | **Ctrl-Right** wider, **Ctrl-Left** narrower |
| 6.2 | the same, or **2** Column, **8** Width and the width |

Each press of **Ctrl-Right** makes the column of the cursor 0.1" wider; **Ctrl-Left** makes it 0.1" narrower.

- **Wider:** the room is taken from the columns to the right of the cursor, the last column first. Each of them gives up room until it is 0.2" wide; then the next one to its left gives. The table keeps its width as long as there is room to take. When all the columns to the right are 0.2" wide, or when you widen the last column, the table itself gets wider, also past the right margin.
- **Narrower:** only this column changes; the table gets narrower by the same amount. No column becomes narrower than 0.2".
- A column with **Fixed Width** never gives up room (see [Fixed column width](#fixed-column-width)).

A larger width typed in the 6.2 Column Format box (**2**, **8**) takes its room in the same way; a smaller one makes the table narrower. The widths show in the `[Tbl Def:…]` code.

**Limits:** nothing stops a table from growing past the right edge of the paper; widen the last column only as far as you need.

### Fixed column width

*From WordPerfect 6.*

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | **2** Format, **2** Column, **6** Fixed Width, **1** On or **2** Off |
| 6.2 | **2** Column, **9** Fixed Width, then **Y** Yes or **N** No |

A column of fixed width keeps its width when another column is made wider: the columns to the right give up their room (see [Column widths](#column-widths)), and a fixed one is passed over. When columns are deleted, the room goes to the last column that is not fixed. Use it for a narrow column of numbers or check marks that should not shrink.

1. In Table Edit, put the cursor in the column.
2. Press **2**, **2**, **9**, **1** (6.2: **2**, **9**, **Y**).

The column shows `[Col Fmt:Fixed Width]`.

In the 6.2 interface, **2** Column, **Z** Size Column to Fit, **Y** makes the column as wide as its longest line of text (with the spacing and the line at the left of its cells, so that the line still fits after it).

**In other programs and files:** kept in this program's own .docx files and in WordPerfect 6 files. WordPerfect 5.1 files do not keep the mark (reported); other programs have no such setting.

**Limits:** Ctrl-Arrows and Width still change the fixed column itself. A table set to Full position (6 Options, 3) stretches all its columns.

### Joining and splitting cells

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | **Alt-F4**, block the cells, **7** Join; **8** Split, **1** Rows or **2** Columns, then how many |
| 6.2 | **Alt-F4**, block the cells, **7** or **J** Join; **8** or **S** Split, **1** Columns or **2** Rows, **3** How Many, Enter; or **Table**, **Join Cells** / **Split Cell(s)** |

**Join** makes the blocked cells into one cell, across, down, or both. Answer **Y** to `Join cells? No (Yes)`. The text of all the cells is collected in the first one, as in 5.1 and 6.2: a tab between the texts of two columns, a new line for each row; empty cells leave nothing. The joined cell has the format of its first cell. A row or column that has no cell of its own left (all its cells were joined) goes. Without a block, 7 shows `Block the cells first: Alt-F4, move to the last cell, then 7 Join`.

**Split** divides the one cell the cursor is in; the other cells of its row and column stay as they are. In 5.1: `Split: 1 Rows; 2 Columns`, then the number, which starts as the number of rows or columns the cell has now. The new cells keep the format of the cell. A cell that was joined before is divided where the rows and columns of the table are, and its text at the new lines (rows) or tabs (columns), so Split takes a Join apart again: first into rows, then each row into columns. In other cells text is divided at the new lines when you split into rows, and stays in the first cell when you split into columns. When you ask for fewer cells than it has, the 5.1 interface asks `Cells will be deleted.  Continue? No (Yes)`, as WordPerfect 5.1 does; no text is lost.

A joined cell shows `[Join:2x1]` (columns x rows) in Reveal Codes. The cursor, Tab and the arrow keys skip the cells that are hidden under it.

**In other programs and files:** joined cells are kept in .docx files in both directions, so tables with merged cells from Word look the same here, and tables joined here look the same in LibreOffice.

A cell joined downwards shows its text line by line beside the rows it covers, also beside the lines between them, as in 5.1. In print the rows it covers share its height evenly.

When a row or column under a joined cell is deleted, the cell gets smaller by it and keeps its text; the text goes only with the first row or column, where it stands. A row or column inserted inside a joined cell makes the cell larger, as in 5.1.

**Limits:** a joined cell nearly as high as a page is not divided between pages by its rows: its first row grows instead, so that no text is lost.

### Joining and splitting tables

*From WordPerfect 6.*

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | **1** Size, **3** Join with Next Table or **4** Split Table Here |
| 6.2 | **4** Table, the buttons **O** Join with Next Table or **H** Split Table Here |

**Split** cuts the table in front of the row of the cursor. The rows from there on become a table of their own, with the same columns, options, number types and column formats, one empty line below the first table. The cursor is in the new table. A table cannot be split in its first row.

**Join** adds the table that follows directly to the table of the cursor. Only empty lines may stand between the two, and both must have the same number of columns. The second table takes the column widths, options and column formats of the first; its cells keep their text, lines and settings.

Formulas keep counting their own cells: the rows of the second table are numbered on from the first when the tables are joined, and from 1 again after a split.

You stay in Table Edit afterwards (in the 6.2 interface the Table Format box closes).

**In other programs and files:** the result is an ordinary table, or two.

**Limits:** in the 6.2 interface Join and Split are under **Alt-F7**, **2** Tables, **3** and **4**, as in WordPerfect 6.2, and also buttons of the Table Format box (which 6.2 does not have there). A formula of the first table that points into the rows that left keeps its address.

### A table from text

*In 5.1 and in WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | block the text, **Alt-F7**, **2** Tables, **1** Create, then **1** Tabular Text or **2** Parallel Columns |
| 6.2 | the same keys (the box is called Create Table from Block), or **Table**, **Create Table** with the block on |

- **Tabular Text:** every line that ends with a hard return becomes a row, every tab starts the next cell. A tab at the very start of a line is taken as its indent.
- **Parallel Columns:** every group of columns becomes a row, every column a cell. The table gets the widths of the columns when their `[Col Def]` is in the block.

1. Block the lines (Alt-F4 at the start, cursor to the end).
2. Press **Alt-F7**, **2**, **1**, then **1** or **2**.

The table takes the place of the text and Table Edit opens. It has as many columns as the line with the most tabs has cells; shorter lines get empty cells. Ctrl-Z brings the text back.

**Limits:** the block must be text outside a table. Tab settings are dropped; the columns start with equal widths.

### Move/Copy

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | **Ctrl-F4**, then **1** Block, **2** Row, **3** Column or **4** Retrieve |
| 6.2 | **Ctrl-F4** or **M**, then **1** Block, **2** Row, **3** Column, **4** Cell (the single cell of the cursor) or **R** Retrieve; **Table**, **Copy Cell...** opens Copy Cell |

Moves, copies or deletes cells, rows or columns inside Table Edit, and brings them back in another place or another table. In Table Edit, press **Ctrl-F4**:

```
Move: 1 Block; 2 Row; 3 Column; 4 Retrieve: 0
```

Choose what to take, then `1 Move; 2 Copy; 3 Delete: 0`.

| Choice | What is taken |
|---|---|
| **1 Block** | The cell of the cursor; with Block on (Alt-F4) the cells from where the block started to the cursor. A joined cell that reaches into the block belongs to it as a whole. |
| **2 Row** | The row of the cursor; with Block on every row the block reaches. |
| **3 Column** | The column of the cursor; with Block on every column the block reaches. |

- **Move** takes a row or column out of the table, and empties the cells of a block. **Copy** leaves the table as it is. After both, the line above the menu says `Move cursor; press Enter to retrieve.`: go to the place with the arrow keys and press **Enter**. Esc ends the waiting; what was taken can still be retrieved.
- **Delete** removes rows and columns (the last column takes their room; a table keeps one row and one column), and the text of the cells of a block. Lines, joins and settings of those cells stay.
- **4 Retrieve**, then 1 Block, 2 Row or 3 Column, brings back what was moved or copied last of that kind, as often as wanted, also in another table.

Where it arrives: rows are inserted above the row of the cursor, columns to the left of its column, a block over the cells from the cursor to the right and down, as far as the table goes. A column keeps its width; if the table would get wider than the text, all columns are made narrower in proportion. Rows from a table with more or fewer columns are cut or filled with empty cells.

What stands in a cell travels with it: text, formula, justification, the `[Join]` of a joined cell, its lines and shading, number type, lock and the other cell settings. A whole row that is moved or copied takes its row format (`[Row Fmt]`) along, a whole column its column format (`[Col Fmt]`); the rows and columns that stay keep theirs. The number type of a column or of the table and names (5 Math, 8 Names) belong to the place and stay, and so do the row and column formats when a block of cells is moved. A joined cell that reaches over a row or column that is taken out gets smaller, and larger when one is put in inside it. A block cannot be retrieved half over a joined cell: `ERROR: Joined cells in the way`; split it first or retrieve elsewhere. The formulas of the table follow their cells when rows or columns leave or arrive (see [Formulas follow their cells](#formulas-follow-their-cells)); a formula that travels in a moved row, column or block is not rewritten for its new place.

Each step is one step for Ctrl-Z.

### Justification and the Format menu

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | **2** Format, **1** Cell or **2** Column, **3** Justify, then **1** Left, **2** Center, **3** Right, **4** Full or **5** Decimal Align; for a cell **6** Reset: as its column again |
| 6.2 | **1** Cell or **2** Column, **4** Justification, then **1** Left, **2** Center, **3** Right, **4** Full, **5** Full, All Lines or **6** Decimal Align; the whole table: **4** Table, **4** Justification |

**2 Format** in Table Edit holds the justification of cells and columns and all the other settings of how cells look. A justification for the column changes the cells of the column that have the column's justification; a cell given a justification of its own keeps it (as in 5.1). Until a column has a justification of its own, its justification is the one in force where the table starts. In the 6.2 interface the same settings are in the Cell Format and Column Format boxes.

```
Format: 1 Cell; 2 Column; 3 Row Height: 0
Cell: 1 Type; 2 Attributes; 3 Justify; 4 Vertical Alignment; 5 Lock; 6 Number Type: 0
Column: 1 Width; 2 Attributes; 3 Justify; 4 # Digits; 5 Number Type; 6 Fixed Width; 7 Decimal Distance: 0
```

| Choice | What it does |
|---|---|
| **1 Type** (Cell) | **1** Numeric or **2** Text. Formulas pass over a Text cell: see [Ignore When Calculating](#ignore-when-calculating). |
| **1 Width** (Column) | The width of the column, typed. |
| **3 Justify** | Justification of the cell, or of every cell of the column. |
| **4 Vertical Alignment** (Cell) | Top, Bottom or Center: see [Vertical alignment](#vertical-alignment). |
| **5 Lock** (Cell) | Protects the text of the cell: see [Cell lock](#cell-lock). |
| **Number Type** (Cell 6, Column 5) | How numbers are shown: see [Number types](#number-types). |
| **2 Attributes** | Bold, italics, large and the other text attributes for the whole cell or column: see [Text attributes of cells and columns](#text-attributes-of-cells-and-columns). |
| **4 # Digits**, **7 Decimal Distance** (Column) | Numbers stand with their decimal points below each other: see [Decimal alignment](#decimal-alignment). |
| **6 Fixed Width** (Column) | The column keeps its width: see [Fixed column width](#fixed-column-width). |
| **3 Row Height** | One line or several, as high as the text or a fixed height: see [Row height and row margins](#row-height-and-row-margins). |

The order is that of the real WordPerfect 5.1; what came with WordPerfect 6 stands behind its choices. While Format is open, the line above the menu shows how the cell and its column are set, for example `Cell: Top;Left;Normal` and `Col: 2.17";Left;Normal`. In the status line of Table Edit a locked cell has brackets (`Cell [B3]`), a cell of a header row an asterisk (`Cell B1*`).

With Block on (Alt-F4), **1 Cell** applies to all the blocked cells, **2 Column** to the columns of the block and **3 Row Height** to its rows.

Centred and right-aligned text is placed in a cell as WordPerfect 5.1 prints it: centred between the spacing on the left and on the right by its printed width, spaces at the end of a line counted, and in the last column the table's right line taken off the room.

A column's justification goes to the cells of the column that follow the column; a cell given a justification of its own (**1 Cell**) keeps it, as in 5.1, until it is set like the column again. The column remembers its justification (Reveal Codes shows it in `[Col Fmt]`), and it is read from and written to WordPerfect 5.1 files with the column.

### Text attributes of cells and columns

*In 5.1 and in WordPerfect 6.*

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | a cell: **2** Format, **1** Cell, **2** Attributes, then **1** Size, **2** Appearance, **3** Normal or **4** Reset; a column: **2**, **2** Column, **2** Attributes, then **1** Size, **2** Appearance or **3** Normal |
| 6.2 | **1** Cell or **2** Column, then **1** Appearance, **2** Size or **3** Normal; back to the column's: **1** Cell, **7** Use Column, **1** Attributes |

A cell or a whole column can be bold, underlined, double underlined, italic, outline, shadow, small caps, redline or strikeout, and superscript, subscript, fine, small, large, very large or extra large. The text of the cell needs no codes for it: whatever is typed there, now or later, has the attributes.

1. In Table Edit, put the cursor on the cell (or block several cells with Alt-F4).
2. Press **2**, **1**, **2**, then **2** Appearance and the attribute, or **1** Size and the size.

Each choice adds one attribute. One size and one of superscript and subscript count at a time. **3 Normal** takes all of them away. In the 6.2 boxes the attributes are check boxes: a number or the first letter marks and unmarks one, Enter closes the list.

A column's attributes are those of every cell of the column that has none of its own. A cell that has its own (also **3 Normal**: none at all) keeps them when the column's change, until **4 Reset** (6.2: **7** Use Column, **1** Attributes) makes it follow its column again — as WordPerfect 5.1 and 6.2 do. The two differ in where a cell's choice starts: in the 5.1 interface from the cell's own attributes (none while it follows its column: Bold for a cell of an italic column makes it bold only), in the 6.2 interface from what the cell shows (the same Bold makes it bold and italic).

The cell shows `[Cell Attr:Bold, Large]` in Reveal Codes, the column `[Col Fmt:Italic]` in its first cell. The attributes show on the text screen in the attribute colours, and in Page Mode, View Document, print and PDF as real bold, italics and sizes.

**In other programs and files:** kept exactly in this program's own .docx files and in WordPerfect 6 files (read and written as attributes of the cell or the column), and in WordPerfect 5.1 files. Word, LibreOffice, RTF, ODT and HTML get the text of the cells with the attributes as ordinary text attributes.

Attributes typed into the text of a cell (F6, F8, Ctrl-F8) work beside those of the cell.

### Decimal alignment

*From WordPerfect 6 (5.1 has it with digits only).*

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | a column: **2** Format, **2** Column, **3** Justify, **5** Decimal Align; its position: **4** # Digits or **7** Decimal Distance. One cell: **2**, **1** Cell, **3** Justify, **5** Decimal Align |
| 6.2 | **2** Column (or **1** Cell), **4** Justification, **6** Decimal Align; **2** Column, **5** Decimal Align Position |

The numbers of a decimal aligned column stand with their decimal points below each other. A number without a point ends where the points stand.

1. In Table Edit, put the cursor in the column.
2. Press **2**, **2**, **3**, **5**.
3. To move the points: **2**, **2**, **4** and the number of digits that fit behind the point (standard 2), or **2**, **2**, **7** and how far the point stands from the right edge of the cell.

A single cell can be decimal aligned in a column that is not, and the other way round. Choosing Left, Center, Right or Full for the cell or the column ends its decimal alignment. The column shows `[Col Fmt:Dec Align;Digits 3]`, a cell of its own `[Cell Attr:Dec Align]` or `[Cell Attr:No Dec Align]`.

**In other programs and files:** kept in this program's own .docx files and in WordPerfect 6 files (digits and distance). WordPerfect 5.1 files keep the alignment and the digits; a distance is written as 2 digits and reported. Other programs see the text of the cells left aligned.

**Limits:** the decimal point is the character set with Shift-F8, 4, 3 (Decimal/Align Character). On the text screen the position is counted in whole characters.

### Vertical alignment

*From WordPerfect 6.*

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | **2** Format, **1** Cell, **4** Vertical Alignment, then **1** Top, **2** Bottom or **3** Center |
| 6.2 | **1** Cell, **5** Vertical Alignment, then **1** Top, **2** Bottom or **3** Center |

Decides where the text stands in a row that is higher than the cell needs, because another cell of the row has more lines.

1. In Table Edit, put the cursor on the cell, or block several cells with Alt-F4.
2. Press **2**, **1**, **4** and choose **1** Top, **2** Bottom or **3** Center (6.2: **1**, **5**).

A cell that is not aligned at the top shows `[Cell Opt:Center]` or `[Cell Opt:Bottom]` in Reveal Codes. One cell can have several settings in the code: `[Cell Opt:Lock;Ignore;Bottom]`.

**In other programs and files:** written for Word, LibreOffice and browsers (.docx and HTML), and kept in WordPerfect 6 files.

**Limits:** in the 5.1 interface the text screen shows the text at the top of the cell, as the real 5.1 does (the 6.2 interface shows it where it is aligned, by whole lines); Page Mode, View Document and print show where it stands.

### Row height and row margins

*In 5.1 (height) and in WordPerfect 6 (margins of one row).*

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | **2** Format, **3** Row Height, then, for a single line, **1** Fixed or **2** Auto, for several lines **3** Fixed or **4** Auto |
| 6.2 | **3** Row: **1** Top and **2** Bottom margin, **3** Fixed height or **4** Auto, **5** Single or **6** Multiple lines of text, **7** Header Row; Enter or OK |

A row is normally as high as the cell with the most lines (Multi-line Auto). The other three:

- **Single Auto:** every cell of the row shows one line of text. What does not fit is not shown and not printed.
- **Multi-line Fixed:** the row has the height you type, whatever its text. Text that does not fit is not shown and not printed. As in 5.1 the height is the whole row's: the line above it and the spacing above and below its text are part of it, and in the last row the bottom line of the table too (measured on the real 5.1: a row of 0.5" puts the next row's line 0.5" below its own line).
- **Single Fixed:** one line of text in a row of the height you type.

1. In Table Edit, put the cursor in the row (or block several rows with Alt-F4).
2. Press **2**, **3** and the choice. For a fixed height, `Enter fixed height for row:` offers the height the row has now, as 5.1 does (0.307" for the first row of a new table, 0.28" for the rows in between, 0.32" for the last); type the height and press **Enter**. A height of 0 changes nothing. A height lower than the row's line, spacing and one line of text is taken; 5.1 then starts the next row that far below this one's top, over its text, while here the next row's text starts no higher than where this row's text ends.

In the 6.2 box the margins above and below the text can be set for this row alone; the other rows keep the margins of the table (6 Options, 1). The row shows `[Row Fmt:Hgt 0.5";Single Line;Margins 0.2",0.1"]` in its first cell.

**In other programs and files:** kept in this program's own .docx files and in WordPerfect 6 files. For Word and LibreOffice a fixed height is written as an exact row height, a single-line row as cells that do not wrap, and the margins of a row as cell margins. WordPerfect 5.1 files keep height and single line; the margins of one row are reported. RTF keeps the fixed height.

**Limits:** on the text screen a row of fixed height takes as many screen lines as lines of the base font fit into it. The text that is cut off stays in the document; make the row higher or automatic to see it again. The cursor still moves through the hidden text.

### Header rows

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | **4** Header |
| 6.2 | **3** Row, **7** Header Row |

Type the `Number of header rows:` (5.1). In the 6.2 box **7** marks the row of the cursor as a header row; as the header rows are the first rows of the table, the rows above it become header rows too, and unmarking a row ends the header rows above it. These first rows of the table are repeated at the top of every following page when the table runs over a page break, in print, View Document and PDF; the edit screen does not show the repeated rows. 0 switches it off.

**Limits:** header rows are not repeated for a table inside text columns.

### Lines and shading

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | **3** Lines, the side, the kind of line; **3**, **8** Shade, **1** On or **2** Off |
| 6.2 | **6** Lines/Fill, the side (**3** Left to **8** Outside, **A** All), the kind of line; **6**, **F** Fill, **1** On or **2** Off |

A new table has double lines around it and single lines inside. Here you change the lines of the current cell, or of the blocked cells.

1. Put the cursor on the cell, or block several cells with Alt-F4.
2. Press **3**. Choose the side: **1 Left; 2 Right; 3 Top; 4 Bottom; 5 Inside; 6 Outside; 7 All**.
3. Choose the kind of line: **1 None; 2 Single; 3 Double; 4 Dashed; 5 Dotted; 6 Thick; 7 Extra Thick**.

With a block, Left, Right, Top, Bottom and Outside mean the edges of the block as a whole, and Inside the lines between its cells. **8 Shade** switches gray shading of the cells on or off; how dark it is, is set under [Table Options](#table-options) (6.2: **6**, **F**, **3** Gray Shading). Cells with their own lines show `[Cell Lines:…]` in Reveal Codes; where two cells share a line, the setting made last wins.

More line styles, colours and fill patterns: [Line colours and fill styles](#line-colours-and-fill-styles).

### Line colours and fill styles

*From WordPerfect 6.*

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | **3** Lines, the side, **8** More; a fill: **3** Lines, **8** Shade, **3** Fill Style |
| 6.2 | **6** Lines/Fill, the side (**3** to **8**, **A**), **8** More; a fill: **F** Fill, then **1** Fill Style, **2** Foreground Color, **3** Background Color |

Use them to give a table coloured or patterned lines and cells, for a heading row in colour or a total row with a pattern.

1. In Table Edit, put the cursor on the cell, or block several cells with Alt-F4.
2. For a line: press **3**, the side, **8** More.... The Line screen has **1** Line Style (the seven of 5.1, Thin Thick, Thick Thin and the line styles of the document's own) and **2** Color (a list of colours, or a mixture of red, green and blue in per cent).
3. For a fill: press **3**, **8** Shade, **3** Fill Style.... The Fill Style screen has **1** Fill Style (None, Shading, six patterns or three gradients), **2** Shading Percent, **3** Foreground Color (Start), **4** Background Color (End), **5** Gradient Angle and **N** Fill Styles of the Document.
4. Press **F7** or **Enter**: the choice applies to the cell or the block.

A line or fill set this way shows `[Cell Look:Left Dashed FF0000;Fill Crosshatch 0000FF on FFFF00]` in Reveal Codes, beside the `[Cell Lines]` code, which holds the nearest of the seven kinds of line and the shading. Choosing one of the seven kinds, or Shade On or Off, takes the colour or style away again.

Colours, patterns and gradients show in Page Mode, View Document, print and PDF.

**In other programs and files:** kept in this program's own .docx files; Word and LibreOffice get the colour and style of the lines and the colours and pattern of the fill (of a gradient the colour halfway). WordPerfect 5.1 and 6 files, RTF, ODT and HTML get the nearest of the seven kinds of line and a gray shading; saving as WordPerfect lists the loss.

**Limits:** the text screen shows the nearest of the seven kinds of line, without colours, and no shading (as the real 5.1). A .docx that was changed in Word comes back with the kinds of line and gray shading only.

### Default line, border and fill of the whole table

*From WordPerfect 6.*

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | **6** Options, then **L** Default Line of the Table or **B** Border/Fill of the Table (hidden when the extras are hidden, Shift-F1, 2, X) |
| 6.2 | **6** Lines/Fill, then **1** Default Line... or **2** Border/Fill... |

A table has single lines inside and a double line around it. Here you change that for the whole table at once, instead of cell by cell.

**Default Line** is the line between the cells. The screen shows **1** Line Style and **2** Color. Every line inside the table that you did not set yourself takes this line.

**Border/Fill** is the line around the table and the fill behind it:

| Option | What it does |
|---|---|
| **1 Border Style** | The list of border styles, with the border styles of the document's own at the end. None takes the outer lines away. |
| **2 Fill Style** | A fill behind every cell that has no fill or shading of its own: a shading, a pattern or a gradient. |
| **3 Customize** | Each side of the table its own line and colour. |

Press **Enter** or **F7** on each screen to accept.

1. Put the cursor in the table and press **Alt-F7** for Table Edit.
2. Press **6**, then **L** (*6.2 interface: **6**, **1***).
3. Press **1**, choose Dashed, press **2**, **1** and choose Red. Press **Enter** twice.

All inner lines are now red and dashed. A line you set for a cell or a block with Lines stays as you set it. To go back, choose Single and the colour Black.

Reveal Codes shows `[Tbl Look:Line Dashed FF0000;Border Thick;Fill 10%]` in the first cell of the table. Delete the code to get the usual lines back.

**In other programs and files:** kept in this program's own .docx files. Word and LibreOffice get the lines as lines of the cells, with their colours, and the fill as the shading of the cells. In a WordPerfect 6 file (.wpd) the default line and the border are saved as the table's own default line and border style and read back with their colours; a grey fill is saved and comes back as the shading of the cells; a fill in colour, a pattern or a gradient is not saved there, and the program tells you so. WordPerfect 5.1 files, RTF, ODT and HTML get the usual lines; saving as WordPerfect 5.1 lists the loss.

**Limits:** a border style brings its four lines and its fill to a table. Round corners, a shadow and spacing do nothing there. Each cell is filled by itself, so a gradient starts again in every cell. Without a border style the outer lines stay double: the default line is for the lines inside. The text screen shows the nearest of the seven kinds of line.

### Table Options

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | **6** Options |
| 6.2 | **4** Table (Table Format box), and some settings in other boxes (see the last column below) |

A full screen with the settings of the whole table:

| Choice | What it does | 6.2 interface |
|---|---|---|
| **1 Spacing Between Text and Lines** | The space left, right, above and below the text in every cell. | **4**, **7** Column Margins (left, right); top and bottom only per row: **3**, **1** and **2** |
| **2 Display Negative Results** | 1 with minus signs (-3.00) or 2 with parentheses ((3.00)) in table math. | **4**, **D** |
| **3 Position of Table** | 1 Left, 2 Right, 3 Center, 4 Full (the columns are stretched to fill the margins), or 5 Set Position (a distance from the left edge of the paper). | **4**, **P** |
| **4 Gray Shading (% of black)** | How dark shaded cells are (standard 10%). | **6**, **F**, **3** |
| **5 Number Type of the Table** | *From WordPerfect 6.* See [Number types](#number-types). | **4**, **6** |
| **6 Formula Recognition while Typing** | *From WordPerfect 6.* Yes or No (standard No), for every document. See [Formula recognition while typing](#formula-recognition-while-typing). | **5**, **2** |
| **L Default Line of the Table**, **B Border/Fill of the Table** | *From WordPerfect 6.* See [Default line, border and fill of the whole table](#default-line-border-and-fill-of-the-whole-table). | **6**, **1** / **2** |

With the extras hidden (**Shift-F1**, **2**, **X**) the screen has only 1 to 4. The table's settings show as `[Tbl Opt:…]` after `[Tbl Def]` in Reveal Codes. F7 returns to Table Edit.

**Rows, lines and spacing as in 5.1.** A new table has 5.1's spacing: 0.083" left and right, 0.1" above the text, 0" below. The lines take room of their own, as in 5.1 (measured on the real program): a single, dashed or dotted line 0.013", a double line 0.04", a thick line 0.063", an extra thick line 0.125". The text of a cell starts behind the line on its left and the spacing, and a row is as high as its text, its spacing and the line above it. So a row of one line of 10-pitch Courier is 0.28" high, the first cell of a new table shows *Ln 1.14" Pos 1.12"* at the top of a page, 32 rows fill a page with 1" margins, and pages break in a table where 5.1 breaks them. The first row of a table is not divided between two pages: when not all of its lines have room at the foot of the page, the table starts on the next one, also when only codes stand in front of it. Where a table goes on at the top of a new page (a row that starts there, or a row of several lines cut by the page), the line and the top spacing come again above its text, as in 5.1; the bottom spacing of the row before stays on the page before (measured on the real 5.1 with 0.1" below the text). A table in a footnote, endnote or header takes its room there with its lines and spacing, so the text below it does not run into it. The 5.1 Options screen shows the spacing to the thousandth of an inch (0.083"), as 5.1 does.

The spacing between text and lines goes into a WordPerfect 5.1 file and comes back from it exactly as it was set: the values in a 5.1 file are this program's values. A file saved by a version of this program before 2.0.8 holds 0.1", 0.1", 0", 0" for a table with the standard spacing; it opens as a table with the standard spacing (a table really set to 0.1", 0.1", 0", 0" is written with a top of 1/1200" and comes back as 0.1", 0.1", 0", 0"). Spacing of more than 2" cannot be written into a 5.1 file. A fixed row height in a 5.1 file saved by a version of this program before 2.0.9 was the height of the row's text; such a file (it can be told from a real 5.1 file by a part of its prefix) opens with the line and spacing added, so that the text keeps its room. From 2.0.9 on the 5.1 files of this program carry its version number there, which 5.1 itself ignores. Auto Row Insert switched off is not kept in a 5.1 file; saving says so (also spacing that cannot be kept).

**Documents of earlier versions.** Versions before 2.0.9 counted every line between rows as 0.05" high, put no spacing above the text and 0.1" left and right; their tables were about 0.22" a row, so tables of old documents now take more room, as in 5.1, and may break onto a page more. This program's own format (.docx, .bsw, the crash-recovery copies and revisions, style libraries and Setup's Initial Codes) keeps the spacing of table cells, the margins of single rows and fixed row heights in the scale of those versions, in every version: so a document can go back and forth between 2.0.8 and this version any number of times and its tables stay exactly as they were in each, and 2.0.8 shows it as it always did. Read here, the values are 5.1's: left and right 0.017" less (the width of the line, which those versions counted in the spacing), top 0.1" more (the 0.1" those versions counted in the line between rows), bottom as it was. So the old standard 0.1", 0.1", 0", 0" is today's 0.083", 0.083", 0.1", 0", and 0.2", 0.15", 0.05", 0.03" set in 2.0.8 is 0.183", 0.133", 0.15", 0.03" here, just as when that table went through a 5.1 file. The margins of single rows (6.2 Row Format) get the same 0.1" on top, and a fixed row height (there the height of the text) the line above the row (counted as the double line of a new table above the first row and a single line above the others), the row's spacing (its own margins or the table's) and, in the last row, the double bottom line, so that the text keeps its room. One thing 2.0.8 cannot hold: a top spacing of a table below 0.1"; opened and saved there, it comes back as 0.1" (and a row of fixed height that has the table's spacing keeps the room for its text, so it grows by as much). RTF, ODT and HTML files of earlier versions are read as those formats say (their cell margins as written), not converted.

### Number types

*From WordPerfect 6.*

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | Cell: **2** Format, **1** Cell, **6** Number Type. Column: **2**, **2** Column, **5**. Table: **6** Options, **5** |
| 6.2 | Cell: **1** Cell, **6** Number Type. Column: **2** Column, **6**. Table: **4** Table, **6** |

A number type decides how the numbers of a cell are written: how many decimals, thousands separators, a currency symbol, how negative numbers look. Use it so that a column of amounts looks the same in every row without your typing the `$` and the commas.

1. In Table Edit, put the cursor on the cell (or block several cells with Alt-F4).
2. Press the keys above for the cell, its column or the whole table. The Number Type screen appears.
3. Press **1** Type, move to a type and press **Enter**.
4. Change the options 2 to 8 if you want, then press **F7**.

A cell's own type goes before its column's, and the column's before the table's. The screen:

```
Number Type: Cell

     1 - Type                               Currency
             Example                        $1,234.57   ($1,234.57)

     2 - Digits After Decimal               2
     3 - Use Commas                         Yes
     4 - Negative Numbers                   Parentheses
     5 - Currency Symbol                    Yes
     6 - Which Symbol                       $  Dollar
     7 - Date Format                        March 5, 1994
     8 - Round for Calculation              No
```

**1 Type** opens the list of types; the arrow keys or the first letter move, Enter chooses. Each type starts with its usual options, which 2 to 8 then change. The last entry of the list (**Use Column**, **Use Table**, or **None** for the table) takes the type away again. F7 returns to Table Edit.

| Type | 1234.567 | -1234.567 | What it is for |
|---|---|---|---|
| **General** | 1234.567 | -1234.567 | The number as it is: no separators, no zeros at the end. |
| **Integer** | 1235 | -1235 | Rounded to a whole number. |
| **Fixed** | 1234.57 | -1234.57 | A fixed number of decimals (2 at first), filled up with zeros. |
| **Percent** | 123456.70% | -123456.70% | A hundred times the number, with a percent sign: 0.45 is shown as 45.00%. |
| **Currency** | $1,234.57 | ($1,234.57) | The currency symbol, thousands separators, two decimals; negative numbers in parentheses. |
| **Accounting** | $1,234.57 | $(1,234.57) | Like Currency, with the symbol in front of the sign. |
| **Commas** | 1,234.57 | (1,234.57) | Like Fixed, with thousands separators; negative numbers in parentheses. |
| **Scientific** | 1.23e+03 | -1.23e+03 | A number between 1 and 10, and the power of ten. |
| **Date** | May 19, 1903 | January 1, 1900 | The number as a date: day 1 is January 1, 1900 (the numbers that `DATE()` and `TODAY()` give). Nine formats under 7 Date Format. |
| **Text** | 1234.567 | -1234.567 | What is typed stays exactly as it is typed (`007` keeps its zeros), and no formula is recognized while typing. |

The options:

| Option | What it does |
|---|---|
| **2 Digits After Decimal** | 0 to 15. (General and Integer do not use it.) |
| **3 Use Commas** | Thousands separators: 1,234,567.89. |
| **4 Negative Numbers** | **1 Minus Sign** (-1234.57), **2 Parentheses** ((1,234.57)) or **3 CR/DR**: `1234.57 DR` for a negative number, `1234.57 CR` for all others. |
| **5 Currency Symbol** | **1 No**, **2 Yes**, or **3 Before the Sign** (`$(1,234.57)` instead of `($1,234.57)`). Any type except Date and Text can have a symbol. With a minus sign the symbol always comes first: `$-1,234.50`. |
| **6 Which Symbol** | A list: $ £ ¥ € and others; some stand behind the number (`1,234.57 DM`). Choosing one switches the symbol on. |
| **7 Date Format** | A list of date formats; choosing one makes the type Date. |
| **8 Round for Calculation** | **Yes**: formulas that use this cell get the number as it is shown (2.6 shown as the Integer 3 counts as 3). **No** (standard): they get the exact number. |

How number types work in the cells:

- **Results of formulas** are written in the number type of their cell whenever the table is calculated.
- **Numbers you type** are rewritten in the number type when the cursor leaves the cell (Tab, arrow keys) and at every Calculate: type `1234.567` into a Currency cell and it becomes `$1,234.57`. You may type the symbol and separators or leave them out. Text that is not a number is left alone.
- **The number itself is not changed** by the type: a cell showing `$1,234.57` still holds 1234.567, formulas calculate with 1234.567, and choosing General shows all its digits again. The exact number is kept in a `[Value:1234.567]` code in the cell. Typing another number over the shown one replaces it.
- In a **Percent** cell a typed number is a percentage: `45` means 45 % (the number 0.45). Applying Percent to numbers that are already in the table shows them times a hundred, as in a spreadsheet.
- In a **Date** cell you can type a date (`3/5/94`, `March 5, 1994`) or its day number.
- Without any number type a table behaves as in 5.1: typed text is left alone, plain formulas show two decimals, and **6 Options, 2 Display Negative Results** applies. The 6.2 interface has no Display Negative Results of its own: **4** Table, **6** Number Type, **4** Negative Numbers sets it too (Parentheses on, Minus Sign off), so every setting is reachable from either interface.

Reveal Codes shows `[Num Type:Currency]` in the cell, `[Col Num Type:…]` in the first cell of the column, `[Tbl Num Type:…]` in the first cell of the table; options that differ from the type's usual ones are listed (`[Num Type:Fixed 3;Neg CR/DR]`). Deleting the code removes the number type.

**In other programs and files:** kept in this program's own .docx files and in WordPerfect 6 files. Other programs get the numbers as they are shown. See [In files and other programs](#in-files-and-other-programs).

### Cell lock

*From WordPerfect 6.*

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | **2** Format, **1** Cell, **5** Lock, then **1** On or **2** Off |
| 6.2 | **1** Cell, **8** Lock, then **Y** Yes or **N** No |

A locked cell cannot be changed by typing. Use it for formulas and headings in a form that someone else fills in.

1. In Table Edit, put the cursor on the cell, or block several cells with Alt-F4.
2. Press **2**, **1**, **6**, **1**.

Typing or deleting in the cell is then refused with the message `This cell is locked`. The cursor still moves through the cell, and a formula in it is still calculated. The cell shows `[Cell Opt:Lock]` in Reveal Codes.

**In other programs and files:** kept in this program's own .docx files and in WordPerfect 6 files. In Word and LibreOffice the cell can be edited.

**Limits:** the lock guards against typing only. Table Edit is not locked out: the formula or number type of a locked cell can be changed there, and anyone can switch the lock off.

### Ignore When Calculating

*From WordPerfect 6.*

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | **2** Format, **1** Cell, **1** Type, then **2** Text (**1** Numeric: calculated again) |
| 6.2 | **1** Cell, **9** Ignore When Calculating, then **Y** Yes or **N** No |

Formulas pass over an ignored cell. Use it for a year, a part number or a note that happens to be a number and stands in a column you add up.

1. In Table Edit, put the cursor on the cell, or block several cells with Alt-F4.
2. Press **2**, **1**, **7**, **1**.

The cell adds nothing to subtotals, totals and functions like `SUM(B1:B9)`, and a formula that names it directly (`B1+B2`) gets nothing from it. The cell itself still shows its number or its own result. It shows `[Cell Opt:Ignore]` in Reveal Codes.

**In other programs and files:** kept in this program's own .docx files and in WordPerfect 6 files; other programs do not get the mark.

### Table math

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | **5** Math, then **1** Calculate, **2** Formula, **3** Copy Formula, **4** +, **5** =, **6** \* |
| 6.2 | **5** Formula opens the box Table Formula: type the formula (or **+** Subtotal, **=** Total, **\*** Grand Total), **Enter**, **Enter** on OK; Copy Formula is **Ctrl-F4** (Move), **4** Cell, Copy: the box Copy Cell (Down or Right, How Many); **A** Calc; or **Table**, **Formula** / **Calculate** |

A cell can hold a **formula**: a calculation whose result the program writes into the cell, for example the sum of the cells above it. In Table Edit, put the cursor on the cell and press **5** (Math):

```
Math: 1 Calculate; 2 Formula; 3 Copy Formula; 4 +; 5 =; 6 *; 7 Functions;
8 Names; 9 Fill: 0
```

| Choice | What it does |
|---|---|
| **1 Calculate** | Calculates all formulas of the document: every table and every floating cell. |
| **2 Formula** | Type a formula for the current cell at `Formula:` and press Enter, for example `B2*C2`, `A1+A2+A3`, `B4*1.19` or `SUM(B2:B9)`. The result appears at once. If the cell has a formula already, it is shown for you to change. |
| **3 Copy Formula** | Copies the current cell's formula: `Copy Formula To: 1 Cell; 2 Down; 3 Right`. For 1 type the destination (for example `D5`), for 2 and 3 how many times. Cell addresses in the formula are adjusted, as in a spreadsheet; a cell written in square brackets, `[C4]`, is not. |
| **4 +** | A **subtotal**: adds the numbers above it in the column (up to the previous subtotal). |
| **5 =** | A **total**: adds the subtotals above it. |
| **6 \*** | A **grand total**: adds the totals above it. |
| **7 Functions** | *From WordPerfect 6.* The list of all functions: see [Functions](#functions). |
| **8 Names** | *From WordPerfect 6.* Names for cells, columns, rows, blocks and tables: see [Names](#names). |
| **9 Fill** | *From WordPerfect 6.* Continues a series over a block: see [Data Fill](#data-fill). |

In the 6.2 interface **5** Formula opens the Table Formula box (**1** Formula, **2** Formula Recognition at Document Level, the buttons Functions **F5**, Point Mode **F4** and Names **F6**); Copy Formula is the box Copy Cell (Move, 4 Cell, Copy); Calc, Names and AutoFill are **A**, **N** and **U** in the Table Edit frame.

After you change numbers in the cells, calculate again: the results do not follow by themselves. Outside Table Edit, **Alt-F7**, **3**, **4** calculates too (with the cursor outside a table).

The formula of a cell shows as `[Formula:…]` in Reveal Codes, in front of its result. A formula that cannot be calculated shows **??**: a division by zero, a name that does not exist, a function given something it cannot work with, or cells that need each other in a circle.

#### What a formula can contain

WordPerfect 5.1 formulas had numbers, cells and `+ - * /`. Everything else in this table came from WordPerfect 6 or is an addition; it works whether the extras are shown or hidden.

| Part | How it is written |
|---|---|
| Numbers | `12`, `4.5`. Outside of functions a comma is a decimal comma too (`4,5`); inside a function the comma separates the arguments, so write a point there (a semicolon separates arguments as well: `ROUND(A1;2)`). |
| Cells | `B2`; a block of cells `A1:C3`; `[C4]` for a cell that Copy Formula must not adjust. |
| Names | A name given with **8 Names**: `Wage*Hours`. See [Names](#names). |
| Other tables | `Table_A.B2`: see [Cells of other tables](#cells-of-other-tables). |
| Text | In quotation marks: `"New York"`. |
| Arithmetic | `+` `-` `*` `/`, `^` (to the power of), `%` between two values (the remainder of a division); `10%` means 0.1. |
| Comparisons | `=` `<>` `<` `>` `<=` `>=`: 1 when true, 0 when not. Text is compared without regard to capitals. |
| Logic | `&` (and), `|` (or), `!` (not). |
| Functions | `NAME(argument, argument, …)`, also one inside the other: `IF(SUM(B2:B9)>1000, "over", "ok")`. |

**Order of calculation.** As in WordPerfect 5.1, the arithmetic of a formula is calculated strictly **from left to right** unless you choose otherwise: `A1+B1*2` means (A1+B1)×2. Comparisons are made after the arithmetic on both sides, `&` and `|` last. To multiply before adding, as WordPerfect 6 does, see [Formula order](#formula-order).

Cells are calculated in the order in which they need each other, wherever they stand, also across tables. An empty cell, and a cell with text that is not a number, counts as 0 in arithmetic; in lists (`SUM`, `AVE`, `COUNT` …) such cells are left out.

**How results are shown.** Results of what 5.1 can calculate too (numbers, cells, names and `+ - * /`, and the subtotal, total and grand total) are shown with two decimals, as in 5.1: 2+3 gives 5.00. Results of all other formulas are shown as they are, with up to 12 significant digits; use `ROUND(…, 2)` to round them or `TEXT(…, 2)` to always show two decimals. A formula can also give text. Negative results follow *Display Negative Results* in the table options, and a cell with a [number type](#number-types) shows its result in that type. To show the plain results as they are (5), as WordPerfect 6.2 does, see [Formula order](#formula-order).

### Formula order

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F1**, **O** Work Like, **F** Formula Order; or **Shift-F1**, **3** Environment, **O** Formula Order in Tables |
| 6.2 | the same keys |

Decides how a formula with several operators is calculated. WordPerfect 5.1 worked strictly from left to right; WordPerfect 6 and spreadsheets do powers first, then multiplication and division, then addition and subtraction.

| Setting | `1+2*2` gives | `A1+B1*2` means |
|---|---|---|
| **5.1 left to right**, the standard | 6 | (A1+B1)×2 |
| **6.2 \* / before + -** | 5 | A1+(B1×2) |

A second Work Like row, **D** Formula Results Displayed as, decides how the plain results look: **5.1 two decimals (5.00)**, the standard, or **6.2 as they are (5)**. For example, with both rows set the 6.2 way, `A1+A2*2` with 5 in A1 and 7 in A2 shows `19`; with both set the 5.1 way it shows `24.00`.

Both settings belong to the program and hold for every document; they count the next time a table is calculated. Parentheses work the same with both orders, so `A1+(B1*2)` is safe whatever the setting. Both rows are described in full under [Setup](Setup#o-work-like).

**In other programs and files:** a formula read from a WordPerfect 6 file, or saved to one, gets parentheses wherever the two orders differ, so it gives the same result here and there.

**Limits:** the settings are not stored in the document. The same document calculated on a computer with the other setting can give other results, unless the formulas have parentheses.

### Point Mode

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | Table Edit, **5** Math, **2** Formula, then **F4** |
| 6.2 | Table Edit, **5** Formula, **1** Formula, then **F4** |

While you type a formula, **F4** lets the cursor walk through the table to show a cell instead of typing its address.

1. Type the formula up to the place of the cell: `SUM(`
2. Press **F4**. The bottom line says `Point Mode: move to a cell; Alt-F4 starts a block; Enter takes the cell`.
3. Move to the cell with the arrow keys. For a block of cells press **Alt-F4** there and move to the last cell.
4. Press **Enter**: the address (`B2`, or `A1:B2`) stands in the formula, and the cursor is back in the cell of the formula. Go on typing: `)`.

**Esc** in Point Mode returns to the formula without an address.

### Formula recognition while typing

*From WordPerfect 6.*

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | **6** Options, **6** Formula Recognition while Typing, **Y** |
| 6.2 | **5** Formula, **2** Formula Recognition at Document Level, **Y** Yes |

Normally a formula is given to a cell in Table Edit (5 Math, 2 Formula), and what you type into a cell in the document is text, as in 5.1. With this setting on, you type the formula straight into the cell, as in a spreadsheet.

1. In Table Edit, press **6**, **6**, **Y** at `Formula Recognition while Typing No (Yes)`, then **F7** twice.
2. Type a formula into a cell and leave the cell with Tab or an arrow key. The formula becomes the cell's formula and its result appears.

The setting belongs to the program, not to the document: it holds for every document until you switch it off. What is recognized:

| Typed | Becomes |
|---|---|
| `a1+b1`, `b2*1.19`, `sum(a1:a9)`, `a1` | a formula: anything that can be calculated and has a cell, a name, a function or an operator in it |
| `2+3`, `3*4` | a formula (5, 12) |
| `+a1+1`, `=a1+1` | a formula; a `+` or `=` in front says so plainly |
| `12`, `-5`, `50%`, `1,234.50` | a number, no formula |
| `222-5000`, `84057-2399`, `123-45-6789` | text: digits with hyphens are telephone and postal numbers, not subtractions |
| `7/9/94` | text: a date, not a division |
| `(222-5000)`, `(7/9/94)` | a formula: in parentheses these are calculated |
| `hello`, `Q9+1` | text: no such name, no such cell in this table |

Nothing is recognized in a cell whose number type is Text, and a cell that already has a formula keeps it. To see or change a recognized formula use Table Edit, 5 Math, 2 Formula, or Reveal Codes.

**Limits:** only what you type from then on is looked at; text that is already in cells stays text.

### Formulas follow their cells

*From WordPerfect 6.* There are no keys: it happens by itself.

When rows or columns are inserted or deleted in Table Edit (Ins, Del, 1 Size, Ctrl-F4 Move), the formulas of the table are rewritten so that they still mean the same cells: after a new row in front of row 2, `A1+B2` reads `A1+B3`, and `SUM(A2:C4)` reads `SUM(A3:C5)`.

**Limits:** an address in brackets (`[C4]`) is absolute and is never rewritten. Formulas in other tables and floating cells that point into this table (`TABLE_A.B2`) are not rewritten. A reference to a cell that was deleted keeps its address. Sorting the rows does not rewrite formulas.

### Functions

*From WordPerfect 6.*

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | **5** Math, **7** Functions |
| 6.2 | **5** Formula, **F5** Functions, or **Table**, **Formula...**, **F5** |

A function is a ready-made calculation with a name: `SUM(B2:B9)` adds the cells B2 to B9. There are 109 functions, for sums and statistics, mathematics, logic, money, dates, text and look-ups.

1. In Table Edit, put the cursor on the cell and press **5**, **7**. The list shows every function with its arguments and what it gives.
2. Move with the arrow keys, or type a letter to go to the functions that start with it.
3. Press **Enter**. The function stands at `Formula:` with its opening parenthesis: type the arguments and the closing parenthesis, then **Enter**.

You do not need the list: a function can also be typed into any formula (5 Math, 2 Formula), in capitals or small letters.

A *list* is any number of arguments: numbers, cells and blocks, in any mix — `SUM(A1:A9, C3, 100)`. Arguments in square brackets can be left out.

**Adding up and statistics**

| Function | Gives |
|---|---|
| `SUM(list)` | All numbers added |
| `AVE(list)` | Mean of the numbers in the list |
| `AVERAGE(list)` | The same as AVE |
| `COUNT(list)` | How many numbers the list has |
| `MAX(list)` | Largest number |
| `MIN(list)` | Smallest number |
| `MEDIAN(list)` | The number in the middle of the sorted list |
| `PRODUCT(list)` | All numbers multiplied |
| `QUOTIENT(list)` | The first number divided by all the others |
| `SUBTRACT(list)` | The first number less all the others |
| `STDEV(list)` | Standard deviation of a sample |
| `STDEVP(list)` | Standard deviation of a whole population |
| `VAR(list)` | Variance of a sample |
| `VARP(list)` | Variance of a whole population |

**Mathematics**

| Function | Gives |
|---|---|
| `ABS(number)` | The number without its sign |
| `INT(number)` | The number without its decimals |
| `TRUNC(number [,precision])` | The number cut off after so many decimals |
| `ROUND(number, precision)` | The number rounded to so many decimals |
| `MOD(value1, value2)` | What is left when value1 is divided by value2 |
| `POWER(number1, number2)` | number1 raised to number2 |
| `SQRT(number)` | Square root |
| `EXP(number)` | e raised to the number |
| `LN(number)` | Natural logarithm |
| `LOG(number [,base])` | Logarithm to base 10, or to the base given |
| `FACT(number)` | Factorial |
| `SIGN(number)` | 1, 0 or -1 for positive, zero, negative |
| `MINUS(number)` | The number with its sign changed |
| `PI()` | 3.14159... |
| `RANDOM([number])` | A random number from 0 up to 1 |
| `SIN(number)` | Sine of an angle in radians |
| `COS(number)` | Cosine of an angle in radians |
| `TAN(number)` | Tangent of an angle in radians |
| `ASIN(number)` | Angle (radians) whose sine is the number |
| `ACOS(number)` | Angle (radians) whose cosine is the number |
| `ATAN(number)` | Angle (radians) whose tangent is the number |
| `ATAN2(x, y)` | Angle (radians) of the point x, y |
| `DEGREES(number)` | Radians turned into degrees |
| `RADIANS(number)` | Degrees turned into radians |

**Logic**

| Function | Gives |
|---|---|
| `IF(condition, value1, value2)` | value1 when the condition is not zero, otherwise value2 |
| `AND(list)` | 1 when every value in the list is not zero |
| `OR(list)` | 1 when any value in the list is not zero |
| `NOT(number)` | 1 for zero, otherwise 0 |
| `TRUE()` | 1 |
| `FALSE()` | 0 |
| `NA()` | An empty value |
| `ISBLANK(list)` | 1 when every cell in the list is empty |
| `ISNA(list)` | 1 when the list has no value at all |
| `ISTEXT(list)` | 1 when the list contains text |
| `ISVALUE(list)` | 1 when the list contains a number |
| `ISERR(cell)` | 1 when the cell cannot be calculated |
| `ISERR2(cell)` | The same as ISERR |

**Money**

| Function | Gives |
|---|---|
| `PMT(rate, PV, periods, FV [,type])` | Regular payment that pays off a loan |
| `PV(rate, payment, periods, FV [,type])` | Today's worth of regular payments |
| `FV(rate, PV, payment, periods [,type])` | Future value of an amount and regular payments |
| `RATE(PV, payment, periods, FV [,type])` | Interest rate per period of a loan |
| `TERM(rate, PV, payment, FV [,type])` | Number of periods until a loan is paid or a sum is saved |
| `NPER(rate, PV, payment, FV [,type])` | The same as TERM |
| `NPV(list, rate)` | Today's worth of future cash flows |
| `IRR(list of cash flows [,rate])` | Rate at which the cash flows are worth nothing today |
| `SLN(cost, salvage, life)` | Depreciation of one period, straight line |
| `SYD(cost, salvage, life, period)` | Depreciation of one period, sum of the years' digits |
| `DDB(cost, salvage, life, period)` | Depreciation of one period, double-declining balance |

**Dates and times**

| Function | Gives |
|---|---|
| `MDY([month, day] [,year])` | Date value of a month, day and year |
| `DATEVALUE(text)` | The date value of a date given as text |
| `DATETEXT(date value)` | A date value written out as a date |
| `DATE()` | Today's date as text |
| `TODAY()` | Date value of today |
| `NOW()` | Date value of this moment (date and time) |
| `DAY([date value])` | Day of the month (1-31) |
| `MONTH([date value])` | Month (1-12) |
| `YEAR([date value])` | Year |
| `WEEKDAY([date value])` | Day of the week, 1 Sunday to 7 Saturday |
| `HMS([hour] [,minute] [,second])` | Time value of a time of day |
| `TIMEVALUE(text)` | The time value of a time given as text |
| `TIMETEXT(time value)` | A time value written out as a time |
| `TIME()` | The time now as text |
| `HOUR([time value])` | Hour (0-23) |
| `MINUTE([time value])` | Minute (0-59) |
| `SECOND([time value])` | Second (0-59) |

**Text**

| Function | Gives |
|---|---|
| `LEFT(text, count)` | The first characters of a text |
| `RIGHT(text, count)` | The last characters of a text |
| `MID(text, position, count)` | Characters from the middle of a text |
| `LENGTH(text)` | Number of characters |
| `LEN(text)` | The same as LENGTH |
| `FIND(text1, text2)` | Where text1 starts in text2 (0: not there) |
| `REPLACE(text1, position, count, text2)` | text1 with some characters exchanged for text2 |
| `REPEAT(text, count)` | The text several times in a row |
| `CONCAT(list)` | All texts of the list joined into one |
| `UPPER(text)` | The text in capital letters |
| `LOWER(text)` | The text in small letters |
| `PROPER(text)` | Every word with a capital first letter |
| `TRIM(text)` | The text without spaces at either end |
| `TEXT(number [,precision])` | The number as text, with so many decimals |
| `VALUE(text)` | The number a text stands for |
| `CURRENCY(number)` | The number written as an amount of money |
| `CHAR(number)` | The character with this code |
| `CODE(text)` | Code of the first character |

**Cells and look-ups**

| Function | Gives |
|---|---|
| `CHOOSE(number, list)` | The item of the list at this position |
| `INDEX(block, column, row)` | The cell at a column and row counted inside the block |
| `LOOKUP(block, value [,offset])` | Find a value in the first column of a block, give the last cell of that row (or the one offset columns on) |
| `LOOKUP2(block, x value, y value)` | The cell where the column found in the top row meets the row found in the first column |
| `MATCH(block, value [,offset])` | Like LOOKUP, but only an exact match counts (otherwise empty) |
| `MATCH2(block, x value, y value)` | Like LOOKUP2, but only exact matches count (otherwise empty) |
| `VLOOKUP(value, block, column [,exact])` | Find a value in the first column of a block, give the cell in that row |
| `HLOOKUP(value, block, row [,exact])` | Find a value in the top row of a block, give the cell in that column |
| `CELL(column, row  or  text)` | The cell at a column and row number, or with an address given as text |
| `BLOCK(column1, row1, column2, row2)` | The cells between two corners given as numbers |
| `COL()` | Number of the column the formula is in |
| `ROW()` | Number of the row the formula is in |

Notes:

- **Money.** A rate is per period and a plain number: 10 % is `10%` or `0.1`. `PMT`, `PV`, `FV` and `TERM` take the amount owed, the payment and the amount to be saved all as positive numbers: `PMT(1%, 10000, 36, 0)` is the positive monthly payment for a loan of 10000. If the *type* is given (0: payments at the end of each period, 1: at the start), `PMT`, `PV` and `FV` show the result as money paid out, with a minus sign. `RATE` wants the payment with the opposite sign of the present value: `RATE(1000, -200, 6, 0)`. `NPV` and `IRR` take the first amount of the list as paid at the end of the first period. These rules are the ones of WordPerfect 6.2, so the functions give the same figures as there; they differ from Excel and LibreOffice in sign and in the order of the arguments.
- **Dates** are counted in days: day 1 is January 1, 1900. Subtracting two date values gives the days between them. The time of day is the fraction of the day (0.5 is noon). `DATEVALUE` reads `12/25/1994`, `25.12.1994`, `1994-12-25`, `December 25, 1994` and `25. Dezember 1994`; a year of two digits is in the 1900s. Without an argument `DAY`, `MONTH`, `YEAR`, `HOUR` … mean now. Cells with `DATE()`, `TODAY()`, `NOW()` or `RANDOM()` change every time the document is calculated.
- **Look-ups.** `LOOKUP` searches the first column of a block from the top (or, when the block is a single row, that row) and takes the exact match, otherwise the largest number that is not larger; `MATCH` takes exact matches only. `VLOOKUP` and `HLOOKUP` work as in spreadsheet programs (they are not in 6.2).
- `AVERAGE`, `MEDIAN`, `TRUNC`, `LEN`, `NPER`, `TODAY`, `NOW`, `WEEKDAY`, `ISBLANK`, `VLOOKUP` and `HLOOKUP` are additions; all other functions have the names and arguments of WordPerfect 6.2.

**In other programs and files:** a WordPerfect 6 file keeps the formulas whose functions WordPerfect 6 has under the same name. A formula with one of the additions, with the remainder operator `%`, or the 5.1 subtotal, total and grand total (`+ = *`) is saved there as its result only. See [In files and other programs](#in-files-and-other-programs).

**Limits:** on a screen 80 columns wide the list cuts the longer descriptions short; the tables above have them in full.

### Names

*From WordPerfect 6.*

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | **5** Math, **8** Names, then **1** Cell, **2** Column, **3** Row, **4** Table, **5** Block or **6** List |
| 6.2 | **N** Names, then **1** Cell, **2** Column, **3** Row, **4** Table, **B** Block or **L** List; or **Table**, **Names** |

A name stands for a cell or a group of cells, so that a formula can say `Wage*Hours` instead of `B2*C2`, which is easier to read and to check.

```
Names: 1 Cell; 2 Column; 3 Row; 4 Table; 5 Block; 6 List: 0
```

1. In Table Edit, put the cursor on the cell. For a block, press **Alt-F4** and move to the opposite corner.
2. Press **5**, **8** and choose what the name stands for: the current **1** Cell, its whole **2** Column, its whole **3** Row, the **4** Table, or the **5** Block.
3. Type the name at `Name:` and press **Enter**.

A name starts with a letter and has letters, digits and `_` only; it cannot look like a cell (`B2`). Capitals do not matter: formulas are stored in capitals, so `Wage*2` shows as `[Formula:WAGE*2]` in Reveal Codes.

Use a name wherever a cell or block can stand: `Wage*Hours`, `SUM(Sales)`. Two names with a full stop between them mean the cell where they cross — `Sales.March` for the row *Sales* and the column *March*. A name is found from every table of the document; with the same name in two tables, the own table comes first, or write `Table_B.Sales`. A table that has a name can be called by it instead of `Table_A`: `Budget.B2`.

**6 List** shows all names of the document and what they stand for. **Enter** puts the highlighted name into the formula of the current cell; **Del** removes the name.

A name is a `[Name:…]` code in its cell (for a column in the top cell, for a row in the first cell, for a block in its top left cell), so it moves with that cell when rows or columns are inserted or deleted, and it is saved with the document. Formulas of the table that use plain addresses are rewritten when rows or columns are inserted or deleted (see [Formulas follow their cells](#formulas-follow-their-cells)); formulas in other tables and floating cells are not, so there a name is the safe way to point into this table.

**In other programs and files:** kept in this program's own .docx files. A WordPerfect 6 file keeps the name of a table; names of cells, columns, rows and blocks are not kept there.

### Cells of other tables

*From WordPerfect 6.*

A formula can use the cells of another table of the same document. There are no keys for it: you write the table in front of the cell, with a full stop between them.

The tables of a document are called `Table_A`, `Table_B`, … in their order from the top.

| Written | Means |
|---|---|
| `Table_A.B2` | Cell B2 of the first table |
| `SUM(Table_B.A1:A9)` | The sum of A1 to A9 of the second table |
| `SUM(Table_A)` | The sum of the whole first table |
| `Budget.B2` | Cell B2 of the table that was named *Budget* (5 Math, 8 Names, 4 Table) |

**Limits:** `Table_A`, `Table_B` … are counted afresh whenever the document is calculated. If you insert a table above another one, the letters of the tables below it change, and formulas that use them then mean another table. A table with a name of its own does not have this problem.

### Data Fill

*From WordPerfect 6.*

| Interface | Keys in Table Edit |
|---|---|
| 5.1 | **Alt-F4**, block the cells, **5** Math, **9** Fill |
| 6.2 | **Alt-F4**, block the cells, **U** AutoFill |

Fill continues what the first cells of a block start: numbers, weekdays, months, or a formula. Use it to number rows or to put the months across the top of a table.

1. Type the start into the first cell (or the first two cells, to set the step).
2. In Table Edit, put the cursor on the first cell, press **Alt-F4** and move to the last cell to be filled.
3. Press **5** (Math), **9** (Fill). (6.2: **U** AutoFill.)

Every column of the block is filled downwards; a block that is a single row is filled to the right.

| The block starts with | It is filled with |
|---|---|
| one number, or any other text | the same in every cell |
| two or more numbers (`1`, `2` or `5`, `10`) | the series in the same steps (`3`, `4` … or `15`, `20` …) |
| a weekday or a month (`Monday`, `Mon`, `January`, `Jan`; also German: `Montag`, `Mo`, `Januar`) | the following days or months, written the same way; two of them set the step (`Mon`, `Wed` gives `Fri`) |
| text ending in a number (`Week 1`, `Q1`) | the same text counting on |
| a formula | the formula, adjusted as by Copy Formula |

**Limits:** the cells behind the start are overwritten without a question (Ctrl-Z brings them back). Without a block nothing is filled.

### Floating cells

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Alt-F7**, **3** Math, **5** Floating Cell |
| 6.2 | **Alt-F7**, **4** Floating Cell |

A floating cell is a formula in ordinary text, outside of any table: *The total is 1,250.00*, with the figure calculated from a table. Use it in a letter that quotes a figure from a table further up.

1. Put the cursor where the result should stand (not inside a table: there Alt-F7 of 5.1 opens Table Edit).
2. Press **Alt-F7**, **3**, **5** (6.2: **Alt-F7**, **4**, or the same keys as in 5.1).
3. Type the formula at `Floating cell formula:`, for example `Table_A.C9`, `SUM(Sales)*19%` or `DATETEXT(TODAY()+14)`, and press **Enter**.

A cell address without a table (`B2`) means the table before the floating cell.

The result stands between the codes `[Flt Cell Begin:formula]` and `[Flt Cell End]` and is replaced whenever the document is calculated (**Alt-F7**, **3**, **4**, or **Calculate** in Table Edit). With the cursor in the result, the same keys show the formula for you to change. Deleting the codes leaves the result as ordinary text.

**In other programs and files:** kept in this program's own .docx files and in WordPerfect 6 files (if WordPerfect 6 has the formula); everywhere else the result stays as text.

### In files and other programs

What becomes of formulas, names, floating cells, number types and cell settings when the document leaves the program:

| Where | What is kept |
|---|---|
| This program's own **.docx** files, opened here again | Everything, exactly: formulas, names, floating cells, number types, locked and ignored cells, and the exact numbers behind the shown ones. |
| The same .docx opened in **Word, LibreOffice** and other programs | The text of the cells **as it is shown**: `$1,234.57`, `45.00%`, `(8.00)`, `May 19, 1903`. They do not see the formulas and do not recalculate. They do not get the exact number behind the shown one, the number type, the lock or the ignore mark; a locked cell can be edited there. Vertical alignment of cells is written for them. If the file is saved there and opened here again, the results are still there but the formulas, names and floating cells are gone. |
| **WordPerfect 6** files (.wpd), in both directions | Attributes of cells and columns, decimal alignment with its position, fixed column widths, row heights, single-line rows and row margins. Formulas with cells, blocks, names, numbers, texts, the operators and the functions WordPerfect 6 has under the same name; floating cells; number types of cells, columns and the table; numbers typed into cells; locked and ignored cells; vertical alignment; the name of the table. Not kept: names of cells, columns, rows and blocks, and formulas WordPerfect 6 does not have (the results stay). |
| **WordPerfect 5.1** files (.wp5) | The results as text, and the numbers as shown; attributes of cells and columns, decimal alignment with its digits, row height and single-line rows. Formulas, floating cell formulas, names, number types, lock, ignore, vertical alignment, fixed widths and the margins of single rows are not kept. |
| **HTML** | Results as text; vertical alignment of cells. |
| RTF, ODT and the other formats | Results as text. |
| A **.docx** from Word with a table inside a table cell | The inner table comes in as the text of the outer cell, without its own lines. |

When you save as WordPerfect 5.1 or WordPerfect 6, the program lists what the file could not keep. More about the formats: [Files and Formats](Files-and-Formats).

So calculate (**Alt-F7**, **3**, **4**) before saving a file for someone else.

**Limits:** these files were checked in LibreOffice and in WordPerfect 6.2. Nothing was tried in Microsoft Word, and WordPerfect 5.1 itself was not run.

## Text columns

Text columns set the text in two or more columns side by side. They are defined once and then switched on and off. The steps below are those of the 5.1 interface. The 6.2 interface has one box for all of it: see [The Text Columns box](#the-text-columns-box-62-interface).

### Defining columns

1. Put the cursor where the columns should start.
2. Press **Alt-F7**, **1** (Columns), **3** (Define). The *Text Column Definition* screen shows (with room for 24 columns):

```
1 - Type                               Newspaper
2 - Number of Columns                  2
3 - Distance Between Columns           0.5"
4 - Margins
Column    Left      Right
 1:       1"        4"
 2:       4.5"      7.5"
```

3. Change what you need:
   - **1 Type**: 1 Newspaper, 2 Parallel, 3 Parallel with Block Protect (and 4 Balanced, from WordPerfect 6: see [Balanced newspaper columns](#balanced-newspaper-columns));
   - **2 Number of Columns**: the margins are recalculated to equal widths;
   - **3 Distance Between Columns**;
   - **4 Margins**: set the left and right edge of each column yourself;
   - **B Column Borders** (from WordPerfect 6, shown unless the extras are hidden): see [Column borders](#column-borders).
4. Press **F7** (Exit). A **[Col Def:…]** code is inserted and the `Columns: 1 On; 2 Off; 3 Define` menu appears again. Press **1** to switch the columns on right away.

### Switching columns on and off

- **Alt-F7**, **1**, **1** (On) — inserts **[Col On]**. From here, text is set in columns.
- **Alt-F7**, **1**, **2** (Off) — inserts **[Col Off]**. Text after it is normal again.

If you choose On without a definition, you get `ERROR: No text columns defined`.

### Newspaper columns

Text runs down the first column to the bottom of the page, then continues at the top of the next column, and so on, like a newspaper. **Ctrl-Enter** ends the current column early (a column break); at the last column it starts a new page.

### Parallel columns

Parallel columns keep related text side by side in rows, for example a term on the left and its translation on the right, or a script with speakers and lines.

1. Type the text of the first column.
2. Press **Ctrl-Enter** to go to the next column.
3. In the last column, **Ctrl-Enter** starts a new row (a new group of columns).

"Parallel with Block Protect" additionally keeps each row together on one page.

### Balanced newspaper columns

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Alt-F7**, **1** Columns, **3** Define, **1** Type, **4** Balanced |
| 6.2 | **Alt-F7**, **1** Columns, **1** Column Type, **2** Balanced Newspaper |

Balanced newspaper columns are newspaper columns that end at the same height. Plain newspaper columns fill the first column to the bottom of the page before the second one starts, so a short text stands in the first column alone. Balanced columns share the text: with 20 lines and two columns, each column gets 10. Use them for a list or a short article above text that goes on in one column.

1. Define the columns as described above, and choose the type Balanced Newspaper.
2. Switch the columns on and type.
3. Switch them off where they should end (**Alt-F7**, **1**, **2**; *6.2 interface: **Alt-F7**, **1**, **F***). The text behind them starts below the columns.

A text that is longer than a page fills its pages like plain newspaper columns; the columns of the last page are made equal. **Ctrl-Enter** still ends a column early. Reveal Codes shows **[Col Def:Balanced Newspaper;2;…]**. The text screen, Page Mode, View Document, print and PDF all show the columns balanced.

**In other programs and files:** kept in this program's own .docx files and in WordPerfect 6 files (read and written as the column type of 6). Word has no such column type, but it makes columns equally long when a section break without a page break follows them. The program writes that section break, and reads columns that Word would balance as balanced columns. WordPerfect 5.1 files get plain newspaper columns; the program tells you so when you save. RTF and ODT files do not hold text columns of this program at all.

**Limits:**

- With the extras hidden (Shift-F1, 2, X) the 5.1 type menu has its three types only.
- Word decides for a whole document whether columns are balanced. A Word file with plain and balanced newspaper columns comes back with all of them balanced.
- The lines are shared by their height. Widow and orphan protection is not looked at when the columns are made equal.

### Column borders

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Alt-F9**, **7** Borders, **3** Columns; or **Alt-F7**, **1**, **3** Define, **B** Column Borders |
| 6.2 | **Alt-F7**, **1** Columns, **5** Column Borders; or **Alt-F9**, **3** Borders, **3** Columns |

A column border is a line between the columns, a box around all of them, or both. Use the line between to keep narrow columns apart for the eye.

1. Put the cursor in the columns (or where columns will be switched on later).
2. Press the keys above. The Column Border box shows:

```
1 - Border Style                       Single
2 - Fill (percent of black)            None
3 - Border Off
4 - Lines                              Between Columns
```

3. **1** chooses the line (None, Single, Double, Dashed, Dotted, Thick, Extra Thick). **2** sets a gray fill behind the columns; it shows with an outside border. **4** chooses where the lines go: **1** Between Columns, **2** Outside, **3** Outside and Between.
4. Press **F7**. To remove the border again, open the box and press **3** Border Off.

The border belongs to the columns the cursor is in, from their first line to their last, and to all columns switched on after them, until a border is set again or switched off. The lines are as long as the columns on each page. Reveal Codes shows **[Col Border:Between;Single]**, **[Col Border:All;Double;Fill 10%]** or **[Col Border:Off]**; a double-click on the code opens the box. The text screen does not show borders; Page Mode, View Document, print and PDF do.

**In other programs and files:** kept in this program's own .docx files and in WordPerfect 6 files (the column border code of 6, with its border styles "between only" and "outside and between"). Word knows the line between columns only: it is written and read; a box around the columns is not shown by Word. WordPerfect 5.1 files cannot hold column borders; the program tells you so when you save.

**Limits:**

- One line style for all lines of the border. The customized borders of paragraphs and pages (a line of its own for each side, colours, round corners, shadows) are not offered for columns.
- From a WordPerfect 6 file the first line style and the gray of the fill are read. Spacing, colours and shadows of its border style are not.
- No room is added above and below the columns for an outside border: it stands close to the lines before and after.

### The Text Columns box (6.2 interface)

In the 6.2 interface **Alt-F7**, **1** (or **Layout**, **Columns** on the menu bar) opens one box, as in WordPerfect 6.2:

| Choice | What it does |
|---|---|
| **1** Column Type | Radio buttons: Newspaper, Balanced Newspaper, Parallel, Parallel with Block Protect. **1** numbers them, then **1** to **4** chooses |
| **2** Number of Columns | 1 to 24; the columns get equal widths between the margins |
| **3** Distance Between Columns | One distance for all columns; the widths are worked out again |
| **4** Line Spacing Between Rows | Shown dim (see Limits) |
| **5** Column Borders | The Column Border box (see above) |
| **W** Custom Widths... (button) | A small box with the widths one by one, on one line: column, space, column, and so on, for example `2", 0.5", 4"` |
| **F** Off (button) | Ends the columns at the cursor (**[Col Off]**) |

**F7**, **Enter** or **Close** accepts the box: outside columns it puts **[Col Def]** and **[Col On]** in at the cursor, so the columns are defined and on in one step. With the cursor in columns it changes the definition those columns have. **Cancel** or **Esc** leaves the text as it was, also when Column Borders was changed from the box.

**Limits:** **4** Line Spacing Between Rows cannot be changed (a row of parallel columns is followed by one blank line, as in 5.1), and Custom Widths is one line to type instead of a list with a Fixed mark for each width.

### Moving between columns

| Keys | Moves to |
|---|---|
| **Ctrl-Home**, **Right arrow** | The next column |
| **Ctrl-Home**, **Left arrow** | The previous column |
| **Ctrl-Home**, **Home**, **Right arrow** | The last column |
| **Ctrl-Home**, **Home**, **Left arrow** | The first column |

The status line shows *Col 1*, *Col 2*… while the cursor is in columns. On screen the columns are shown side by side.

## Math columns

Math columns calculate sums in columns of figures lined up with tabs, the WordPerfect 5.1 way from before there were tables (for invoices and simple accounts). For new work a table is usually easier.

```
Math: 1 On; 2 Off; 3 Define; 4 Calculate; 5 Floating Cell: 0
```

**4 Calculate** calculates the math columns and, with them, every table formula and floating cell of the document. **5 Floating Cell** came from WordPerfect 6 and is described under [Floating cells](#floating-cells).

*6.2 interface: the same keys, in a Math box; Floating Cell is also **Alt-F7**, **4**. The Math Definition screen looks as in 5.1.*

### Defining math columns

Press **Alt-F7**, **3**, **3** (Define). The *Math Definition* screen shows columns **A** to **X** (one per tab stop). Use the **arrow keys** to move and type the settings:

- **Type**: **0** = Calculation (a formula), **1** = Text, **2** = Numeric (the standard), **3** = Total;
- **Negative Numbers**: **(** = shown in parentheses (50.00), **-** = with a minus sign -50.00;
- **Number of Digits to the Right**: 0 to 4 decimal places;
- **Calculation Formulas**: for up to 4 calculation columns, type the formula (for example `B*C`, using column letters). The special formulas `+`, `=`, `+/` and `=/` add up or average the numeric columns in the row.

Press **F7** when done. A **[Math Def]** code is inserted.

### Using math columns

1. Press **Alt-F7**, **3**, **1** (On) — inserts **[Math On]**; the status line shows *Math*.
2. Type each row: press **Tab** to go to the next column, type the number.
3. Where a sum should appear, type one of these operators instead of a number:

| Operator | Meaning |
|---|---|
| **+** | Subtotal of the numbers above |
| **=** | Total of the subtotals above |
| **\*** | Grand total of the totals above |
| **t** | Marks a number as an extra subtotal |
| **T** | Marks a number as an extra total |
| **N** | Makes the following number negative |
| **!** | In a calculation column: calculate the column formula here |

4. Press **Alt-F7**, **3**, **4** (Calculate). The results appear.
5. Press **Alt-F7**, **3**, **2** (Off) at the end — inserts **[Math Off]**.

After changing numbers, calculate again.

## Sorting a table

Tables, lines and paragraphs can be sorted with **Ctrl-F9**. See [Merge and Sort](Merge-and-Sort).

## Spreadsheet data as a table

Spreadsheet files (Excel, Lotus 1-2-3, Quattro Pro, CSV and others) can be brought in as a table with **Ctrl-F5**, **5**. See [Spreadsheets](Spreadsheets).

*6.2 interface: **Alt-F7**, **5** Spreadsheet, or **Tools**, **Spreadsheet**.*
