# The 6.2 Interface

This is the reference page for the **6.2 interface**: every box, and every key that differs from the 5.1 interface, so that a key sequence from the rest of the manual can be translated.

Blue Screen Writer 51 has two interfaces. The first is the one this manual describes everywhere else: the menus of WordPerfect 5.1, full screen or on the bottom line. The second is for people who learned the later DOS version, WordPerfect 6.2: the same menus appear as **dialog boxes** over the document, the menu bar is always on top, and the choices have **the numbers 6.2 gave them**. The function keys, the codes, the files and everything the program can do are the same in both; only where a choice stands and which number it has differ.

- New to this? Start at [For WordPerfect 6 Users](For-WordPerfect-6-Users).
- How the two interfaces fit together: [Two Interfaces, One Program](Two-Interfaces-One-Program).

In the tables, "5.1 keys" are the keys of the 5.1 interface and "6.2 keys" those of the 6.2 interface of this program.

## Switching

1. Press **Shift-F1** Setup, **2** Display, **I** Interface.
2. Choose **2** *6.2 dialog boxes* (or **1** *5.1 menus* to go back).

With the 6.2 interface the way back is the same keys: **Shift-F1**, **2**, **I**, **1**. Row **I** of Work Like (**Shift-F1**, **L**) is the same setting. It is kept in `settings.txt` as `interface=62` or `interface=51`.

## How the boxes work

- A **number** or the **highlighted letter** of a choice selects it, as in the 5.1 menus. The mouse works too.
- **F7** accepts and returns to the document. **Cancel** (Esc, or F1 with the original keyboard) closes one box.
- A choice that 6.2 has and this program does not is simply missing: its number stays free. That is why a box can show 1, 2, 5, 7.
- A choice this program has but 6.2 keeps somewhere else (or does not have at all) has a **letter** instead of a number.
- The letters work in both interfaces. *Shift-F8, P* is Page in both; only the numbers move.

## Format (Shift-F8)

| Choice | 5.1 keys | 6.2 keys |
|---|---|---|
| Line | Shift-F8, 1 | Shift-F8, 1 |
| Margins (all four in one box) | Shift-F8, 1, 7 and Shift-F8, 2, 5 | Shift-F8, 2 |
| Page | Shift-F8, 2 | Shift-F8, 3 |
| Document | Shift-F8, 3 | Shift-F8, 4 |
| Header/Footer/Watermark | Shift-F8, 2, 3 / 4 / W | Shift-F8, 5 |
| Character | (part of Other) | Shift-F8, 6 |
| Other | Shift-F8, 4 | Shift-F8, 7 |
| Make It Fit | Shift-F8, M | Shift-F8, 8 |
| QuickFormat | Shift-F8, Q | Shift-F8, 9 |

### Line Format

| Choice | 5.1 (Shift-F8, 1, …) | 6.2 (Shift-F8, 1, …) |
|---|---|---|
| Tab Set | 8 | 1 |
| Justification (Left, Center, Right, Full, Full All Lines) | 3 | 2 |
| Line Spacing | 6 | 3 |
| Line Numbering | 5 | 4 |
| Paragraph Borders | B | 5 |
| Hyphenation | 1 | 6 |
| Hyphenation Zone | 2 | 7 |
| Line Height | 4 | 8 |
| Margins Left/Right | 7 | M (or Shift-F8, 2) |
| Paragraph Margins | P | Shift-F8, 2, 5 to 8 (Margin Format) |
| Widow/Orphan Protection | 9 | Shift-F8, 7, 3 (Other Format) |

Line Numbering first asks `Line Numbering?`; after **Yes** the box **Line Numbering Format** opens (1, 3 and 5 are free):

| Choice | 5.1 | 6.2 |
|---|---|---|
| Starting Number | 4 | 2 |
| Number Every n Lines | 2 | 4 |
| Position of Number | 3 | 6 |
| Restart Numbering on Each Page | 5 | 7 |
| Count Blank Lines | 1 | 8 |

### Margin Format

**1** Left, **2** Right, **3** Top, **4** Bottom Margin make the same codes as Line, Margins and Page, Margins of 5.1. The paragraph margins:

| Choice | 5.1 (Shift-F8, 1, P, …) | 6.2 (Shift-F8, 2, …) |
|---|---|---|
| Left Margin Adjustment | 1 | 5 |
| Right Margin Adjustment | 2 | 6 |
| First Line Indent | 3 | 7 |
| Paragraph Spacing | 4 | 8 |

See [Formatting](Formatting#paragraph-margins).

### Page Format

| Choice | 5.1 (Shift-F8, 2, …) | 6.2 (Shift-F8, 3, …) |
|---|---|---|
| Page Numbering | 6 | 1 |
| Center Page (top to bottom) | 1 | 2 |
| Center Pages (every page from here on) | G | 3 |
| Paper Size/Type | 7 | 4 |
| Labels | 7 (the label definitions among the papers) | 5 |
| Subdivide Page | V | 6 |
| Envelope | E | 7 |
| Double-sided Printing | L | 8 |
| Suppress | 8 | 9 |
| Delay Codes | D | D |
| Page Borders | B | B |
| Force Odd/Even Page | 2 | F |
| Headers, Footers, Watermarks | 3, 4, W | H, O, W (or Shift-F8, 5) |
| Header/Footer Distance (Space Below Header, Space Above Footer) | T, then 1 / 2 | Shift-F8, 5, then B / A |
| Margins Top/Bottom | 5 | M (or Shift-F8, 2) |

Page Numbering:

| Choice | 5.1 | 6.2 |
|---|---|---|
| Page Number Position | 4 | 1 |
| New Page Number | 1 | 2 Page Number (the box Set Page Number: 1 New Number, 2 Numbering Method, 3 Increment Number, 4 Decrement Number, 5 Display in Document) |
| Numbering Method and More (the same five choices) | M | 2 Page Number |
| Secondary Page Number | E | 3 |
| Chapter Number | C | 4 Chapter |
| Volume Number | V | 5 Volume |
| Page Number Style | 2 | 6 Page Number Format |
| Insert Page Number | 3 | 7 Insert Formatted Page Number |

Suppress (this page only):

| Choice | 5.1 | 6.2 |
|---|---|---|
| Header A / Header B | 5 / 6 | 1 / 2 |
| Footer A / Footer B | 7 / 8 | 3 / 4 |
| Watermark A / Watermark B | W / M | 5 / 6 |
| Page Numbering | 4 | 7 |
| Print Page Number at Bottom Center | 3 | 8 |
| Suppress All | 1 | A |
| Suppress Headers and Footers | 2 | H |

### Document Format

| Choice | 5.1 (Shift-F8, 3, …) | 6.2 (Shift-F8, 4, …) |
|---|---|---|
| Initial Codes of this document | 2 | 1 Document Initial Codes |
| Initial Codes of all new documents | Shift-F1, 4, 5 | 2 Initial Codes Setup |
| Initial Base Font | 3 | 3 Initial Font: 1 Current Document Only, 2 All New Documents, 3 Standard Font for New Documents |
| Summary | 5 | 4 |
| Summary: Setup / Extract / Print / Save / Delete | Shift-F1 or U / Shift-F10 or X / Shift-F7 or P / F10 or F / Del | Shift-F1 / Shift-F10 / Shift-F7 / F10 / F9 |
| Summary: Descriptive Type, Account, Keywords | Y, O, K | fields of the box |
| Redline Method | 4 (Right is an extra) | 5 |
| Redline Character | 4, asked after Left, Alternating or Right | 6 |
| Display Pitch | 1 | 7 |
| Baseline Placement for Typesetters | Shift-F8, 4, 6, 5 | 8 |

### Header/Footer/Watermark

**Shift-F8, 5**, then **1** Headers, **2** Footers or **3** Watermarks, then **1** (A) or **2** (B). The same box has **B** Space Below Header and **A** Space Above Footer (5.1: Shift-F8, 2, T).

| Choice | 5.1 | 6.2 |
|---|---|---|
| Every Page | 2 | 1 All Pages |
| Even Pages | 4 | 2 |
| Odd Pages | 3 | 3 |
| Discontinue | 1 | F Off |
| Edit | 5 | E |

### Character Format

Only in 6.2 (**Shift-F8, 6**). It holds what 5.1 has in other places:

| Choice | 5.1 keys | 6.2 (Shift-F8, 6, …) |
|---|---|---|
| Decimal/Align Character | Shift-F8, 4, 3 (first value) | 1 |
| Thousands Separator | Shift-F8, 4, 3 (second value) | 2 |
| Dot Leader Character, Spaces Between Dots | Shift-F8, 4, T | 3 |
| Counters | Shift-F8, 4, N | 4 |
| Create Overstrike | Shift-F8, 4, 5, 1 | 5 |
| Edit Overstrike | Shift-F8, 4, 5, 2 | 6 |
| Convert Overstrike to a Character (not in WordPerfect) | Shift-F8, 4, 5, 3 | V |
| Drop Cap | Ctrl-F8, 6, 3 | 8 |

7 (Special Codes in 6.2) is free.

### Other Format

| Choice | 5.1 (Shift-F8, 4, …) | 6.2 (Shift-F8, 7, …) |
|---|---|---|
| Conditional End of Page | 2 | 2 |
| Widow/Orphan Protect | Shift-F8, 1, 9 | 3 |
| End Centering/Alignment | E | 4 |
| Insert Filename (1 Insert Filename, 2 Insert Path and Filename) | F | 5 |
| Advance | 1 | 6 |
| Language | 4 | 7 |
| Bar Code (POSTNET) | R | 8 |
| Printer Functions | 6 | 9 |
| Underline Spaces/Tabs | 7 | U |
| Border Options | 8 | B |
| Decimal/Align Character, Overstrike, Dot Leader Character, Counters | 3, 5, T, N | Shift-F8, 6 (Character) |

1 (Block Protect in 6.2) is free: Block Protect is **Shift-F8** with Block on, in both interfaces.

Advance:

| Choice | 5.1 | 6.2 |
|---|---|---|
| Left / Right | 4 / 5 | 1 / 2 |
| Position (from the left edge) | 6 | 3 |
| Up / Down | 1 / 2 | 4 / 5 |
| Line (from the top of the page) | 3 | 6 |

Printer Functions:

| Choice | 5.1 | 6.2 |
|---|---|---|
| Word Spacing Justification Limits | 4 | 1 |
| Kerning | 1 | 3 |
| Leading Adjustment | 6 | 4 |
| Printer Command | 2 | 5 |
| Word Spacing/Letter Spacing | 3 | 6 |
| Baseline Placement for Typesetters | 5 | Shift-F8, 4, 8 (Document) |

## Setup (Shift-F1)

| Choice | 5.1 keys | 6.2 keys |
|---|---|---|
| Mouse: Double Click Interval (the rest is set in your system) | Shift-F1, 1, 3 | Shift-F1, 1, D |
| Display | Shift-F1, 2 | Shift-F1, 2 |
| Environment | Shift-F1, 3 | Shift-F1, 3 |
| Keyboard Layout | Shift-F1, 5 | Shift-F1, 4 |
| Location of Files | Shift-F1, 6 | Shift-F1, 5 |
| Color Printing Palette | Ctrl-F8, 6, 4, 4 (in Font Setup) | Shift-F1, 6 |
| Initial Settings (2 Date Format, 3 Date Language, 5 Initial Codes, 6 Repeat Value, F Initial Font) | Shift-F1, 4 | Shift-F1, I |
| Windows: open .docx/.wpd… files | Shift-F1, 7 | Shift-F1, W |
| Work Like | Shift-F1, L | Shift-F1, L |

Work Like is described in [Setup](Setup#l-work-like).

### Display

In 6.2, Display has only **2** Text Mode Screen Type/Colors, **S** Screen Setup and **I** Interface (1, Graphics Mode Screen Type/Colors in 6.2, is free). Everything else the 5.1 Display menu holds is in **Screen Setup** (also **View**, **Screen Setup**): **1** Screen Options, **2** Display Characters, **4** Window Options, **5** Reveal Codes Window Size, **6** Zoom (3 is free).

| Choice | 5.1 (Shift-F1, 2, …) | 6.2 (Shift-F1, 2, …) |
|---|---|---|
| Text Screen Type | 3 | 2, 1 Screen Type |
| Colors | 1 | 2, 2 Color Schemes |
| Screen Font Attributes | 2 | 2, F |
| Ribbon | N | S, 1, R |
| Outline Bar | O | S, 1, O |
| Button Bar | B | S, 1, B |
| Select Button Bar, Button Bar Options | T, 2 and T, 3 | S, 1, 8 and S, 1, 9; View menu, Button Bar Setup |
| Menu Options (for the 5.1 menus) | 4 | S, 1, M |
| Pull-Down Menus (the menu bar of the 6.2 interface stays visible) | — | S, 1, 1; View menu |
| Alt Key Activates Menus | 4, 4 | S, 1, 2 |
| Framed Window | W | S, 4, 1; Ctrl-F3, 1, 2 |
| Horizontal Scroll Bar | H | S, 4, 3; View menu |
| Vertical Scroll Bar | V | S, 4, V |
| Ruler on Top | U | S, 4, R |
| Comments Display | 8 | S, 4, C |
| Filename on the Status Line | 7 | S, 4, F |
| Hard Return Display Character | R, H | S, 2, H |
| Space Display Character | R, S | S, 2, S |
| Reveal Codes Window Size | 6 | S, 5 |
| Screen Size | 5 | S, 6 Zoom; View, Zoom |
| Window Margin (not in 5.1 or 6.2) | M | S, M |
| Window at Start (not in 5.1 or 6.2) | A | S, A |
| WordPerfect 6 Extras (shown or hidden) | X | — (the extras are choices of the 5.1 menus) |
| Interface | I | I |

Window Options has 2 free. Colors (5.1) also offers **5** Color Schemes…, the same list as 6.2's Color Schemes.

**Color Schemes** opens a list of named colour schemes with **1** Select, **2** Create, **3** Edit, **4** Delete, **5** Copy and **N** Name Search (see [Setup](Setup#color-schemes-shift-f1-2-1-5)). Edit opens the box **Edit Text Screen Colors**: the attributes in a list, every attribute in its colors beside it.

| Choice | 5.1 keys in Setup: Colors | 6.2 keys in Edit Text Screen Colors |
|---|---|---|
| Choose the attribute | Up, Down | Up, Down, the mouse, or N Name Search |
| Color of the attribute | Left / Right for foreground or background, then a letter A–P | 4 or C: the box **Colors** shows every foreground on every background; the arrows or the mouse choose, Enter takes it |
| RGB value of one of the 16 colors | 1 | R |
| Reset to one of the built-in sets | 2 | T |

**1** Text Attributes and **2** Menus & Dialogs choose what the list holds: the attributes of the text, or the parts of the boxes (Dialog Text, Titles & Letters, Selected Button, Other Buttons, Shadow); with 2 the samples show a box in those colors. 5 (Font) of 6.2 is free. The colors change at once, as in 5.1; OK and Cancel both leave the box.

### Environment

| Choice | 5.1 (Shift-F1, 3, …) | 6.2 (Shift-F1, 3, …) |
|---|---|---|
| Backup Options | 1 | 1 |
| Beep Options | 2 | 2 |
| Units of Measure | 8 | 3 |
| Language | G | 4 |
| Delimited Text Options | D | 5 |
| Cursor Speed | 3 | 6 |
| Auto Code Placement | Shift-F1, L, A | T (also Shift-F1, L, A) |
| Prompt for Hyphenation | 7 | 7 |
| Alternate Keyboard | 9 | K |
| Leave Block On (5.1: After Formatting; 6.2: After Block Operation) | L | V |
| Typing Replaces Blocked Text | R | Y |
| Typing Aids | T | Q |
| Default Save Format | F | S |
| Formula Order in Tables | O (also Shift-F1, L, F) | O (also Shift-F1, L, F) |

Auto Code Placement and Formula Order are the same settings as the Work Like rows A and F. Beep Options (2) opens a box with three choices: Beep on Error, Beep on Hyphenation, Beep on Search Failure.

Backup Options:

| Choice | 5.1 | 6.2 |
|---|---|---|
| Timed Document Backup (Yes/No) | 1, first value | 1 |
| Minutes Between Backups | 1, second value | 2 |
| Original Document Backup (.BK!) | 2 | 3 |
| Backup Directory | 3 | D |
| Autosave Word documents | 4 | A |

### Location of Files

| Choice | 5.1 (Shift-F1, 6, …) | 6.2 (Shift-F1, 5, …) |
|---|---|---|
| Backup Files | 1 | 1 |
| Keyboard/Macro Files (6.2: Macros/Keyboards) | 2 | 2 |
| Grammar Checker (LanguageTool) and its Port | G | 3 Writing Tools |
| Style Files, Library Filename, Shared Library Filename | 5 | 5 |
| Documents | 7 | 7 |
| Template Files | T | T |
| Settings Folder (open it) | 8 | E |

4 and 6 (Printer Files and Graphics Files in 6.2) are free.

## Print (Shift-F7)

The box is called Print (6.2 calls it Print/Fax; there is no fax here).

| Choice | 5.1 (Shift-F7, …) | 6.2 (Shift-F7, …) |
|---|---|---|
| Full Document | 1 | 1 |
| Page | 2 | 2 |
| Document on Disk | 3 | 3 |
| Multiple Pages | 5 | 4 |
| Control Printer | 4 | 6 |
| View Document | 6 | 7 Print Preview |
| Initialize Printer | 7 | 8 |
| Select Printer, Number of Copies, Binding Offset | S, N, B | S, N, B |
| Booklet | O | 4 Multiple Pages, 7 Print as Booklet |
| Print Job Graphically | J | J |
| Output Options | — | O: 1 Sort, 2 Group, 3 Output Bins, 4 Offset Jogger, 5 Printer Properties |
| Collate Copies | L | O, then 1 Sort or 2 Group |
| Printer Properties | R | O, 5 |
| Multiple Copies Generated by, Text Quality, Graphics Quality | U, T, G | U, T, G |

With Block on, Shift-F7 asks whether to print the block in both interfaces (6.2's *5 Blocked Text*).

**Multiple Pages** (4) is the box Print Multiple Pages: **1** Page/Label Range, **2** Secondary Page(s), **3** Chapter(s), **4** Volume(s), **5** Odd/Even Pages, **6** Document Summary, **7** Print as Booklet, **8** Descending Order (Last Page First). Enter prints. In the 5.1 interface the same is typed at `Page(s):` (`o`, `e`, `s`, `d` with a page list).

**Control Printer** (6) shows the print queue of your system: **C** Cancel Job, **R** Rush Job (not possible, it says so), **\*** (Un)mark, **A** (Un)mark All, **S** Stop, **G** Go, **U** Update. In the 5.1 interface: 1 Cancel Job(s), 2 Rush Job, 3 Display Jobs, 4 Go, 5 Stop.

**Print Preview** (7) has the menus **File** (Setup: Black and White; Close), **View** (100% View, 200% View, Zoom In, Zoom Out, Zoom Area, Select Area, Reset, Full Page, Facing Pages, Thumbnails, Button Bar, Button Bar Setup) and **Pages** (Go To Page, Previous Page, Next Page), and a Button Bar. In the 5.1 interface View Document keeps its line 1 100%, 2 200%, 3 Full Page, 4 Facing Pages, with 5 Thumbnails and 6 Zoom behind it. See [Printing, View Document and PDF](Printing-View-Document-and-PDF#view-document).

## The other function keys

### Notes (Ctrl-F7)

| Choice | 5.1 keys | 6.2 keys |
|---|---|---|
| Footnote | Ctrl-F7, 1 | Ctrl-F7, 1 |
| Comment | Ctrl-F5, 4 | Ctrl-F7, 2 |
| Endnote | Ctrl-F7, 2 | Ctrl-F7, 3 |
| Endnote Placement | Ctrl-F7, 3 | Ctrl-F7, 4 |

Below Footnote and Endnote the choices are the same in both: 1 Create, 2 Edit, 3 New Number, 4 Options. The Footnote Options and Endnote Options appear as a box with 5.1's numbers. Comment has 1 Create, 2 Edit, 3 Convert to Text (5.1: Ctrl-F5, 4, the same numbers). Endnote Placement first asks `Restart endnote numbering?`.

### Move (Ctrl-F4)

The Move boxes keep 5.1's numbers. Without Block: **1** Sentence, **2** Paragraph, **3** Page, **4** Retrieve (then 1 Block, 2 Tabular Column, 3 Rectangle). With Block on: 1 Block, 2 Tabular Column, 3 Rectangle, then 1 Move, 2 Copy, 3 Delete, 4 Append, 5 Append to Clipboard.

### Date (Shift-F5)

| Choice | 5.1 keys | 6.2 keys |
|---|---|---|
| Date Text, Date Code, Date Format | Shift-F5, 1 / 2 / 3 | Shift-F5, 1 / 2 / 3 |
| Outline | Shift-F5, 4 | Shift-F5, O |
| Paragraph Number | Shift-F5, 5 | Shift-F5, P |
| Define | Shift-F5, 6 | Shift-F5, D |

### Columns/Tables (Alt-F7)

| Choice | 5.1 keys | 6.2 keys |
|---|---|---|
| Columns, Tables, Math | Alt-F7, 1 / 2 / 3 | Alt-F7, 1 / 2 / 3 |
| Columns: define | Alt-F7, 1, 3: 1 Type, 2 Number of Columns, 3 Distance Between Columns, 4 Margins; F7 | Alt-F7, 1 opens Text Columns: 1 Column Type, 2 Number of Columns, 3 Distance Between Columns, W Custom Widths (4 is free) |
| Columns: on / off | Alt-F7, 1, 1 / Alt-F7, 1, 2 | Alt-F7, 1, F7 (OK defines the columns and turns them on) / Alt-F7, 1, F |
| Balanced Newspaper columns | Alt-F7, 1, 3, 1, 4 | Alt-F7, 1, 1, 2 |
| Column Borders | Alt-F9, 7, 3; or Alt-F7, 1, 3, B | Alt-F7, 1, 5; or Alt-F9, 3, 3 |
| Floating Cell | Alt-F7, 3, 5 | Alt-F7, 4 |
| Spreadsheet | Ctrl-F5, 5 | Alt-F7, 5 |

### Table Edit (Alt-F7 in a table)

With the 6.2 interface Table Edit shows the letters of the columns above the table and the numbers of the rows beside it, and its commands in a frame at the bottom:

```
╔═════════════════════════════════ Table Edit ═════════════════════════════════╗
║ Col Width Ctrl ->   Ins   Del   Move/Copy   AutoFill   Calc   Names   Close  ║
║  1 Cell  2 Column  3 Row  4 Table  5 Formula  6 Lines/Fill  7 Join  8 Split  ║
╚══════════════════════════════════════════════════════════════════════════════╝
```

The numbers, the letters shown in red (**C**ell, C**o**lumn, **R**ow, **T**able, **F**ormula, **L**ines/Fill, **J**oin, **S**plit; **I**ns, **D**el, **M**ove/Copy, A**u**toFill, C**a**lc, **N**ames) and the mouse choose a command. The line above the frame shows the cell, `Block on` and messages. F7 or Close leaves Table Edit; in a box, F7 returns to Table Edit.

| Choice | 5.1 keys in Table Edit | 6.2 keys in Table Edit |
|---|---|---|
| Justification of the cell | 2, 1, then 1–4 | 1 (Cell), 4 |
| Vertical Alignment of the cell | 2, 1, 8 | 1, 5 (1 Top, 2 Bottom, 3 Center) |
| Number Type of the cell | 2, 1, 5 | 1, 6 |
| Lock | 2, 1, 6 | 1, 8 |
| Text attributes of the cell | 2, 1, 9, then 1 Size, 2 Appearance, 3 Normal, 4 Reset | 1, then 1 Appearance, 2 Size, 3 Normal; 7 Use Column |
| Ignore When Calculating | 2, 1, 7 | 1, 9 |
| Justification of the column | 2, 2, then 1–4 | 2 (Column), 4 |
| Number Type of the column | 2, 2, 5 | 2, 6 |
| Text attributes of the column | 2, 2, 6 | 2, then 1 Appearance, 2 Size, 3 Normal |
| Decimal alignment and its position | 2, 2, 7 and 8 (one cell: 2, 1, 9, 5) | 2 (or 1), 4, 6; 2, 5 |
| Fixed width of the column | 2, 2, 9 | 2, 9 |
| Size Column to Fit | — | 2, Z |
| Width of the column | Ctrl-Right / Ctrl-Left | the same, or 2, 8 and the width |
| Space above and below the text of the cells | 6, 1 (Top, Bottom): every row | 3 (Row), 1 and 2: this row or the rows of the block |
| Row height, one or several lines of text | 2, 3 | 3, 3 Fixed / 4 Auto, 5 Single / 6 Multiple |
| Header rows | 4 | 3, 7 |
| Justification of every cell | — | 4 (Table), 4 |
| Number Type of the table | 6, 5 | 4, 6 |
| Space left and right of the text of the cells | 6, 1 (Left, Right) | 4, 7 |
| Position of Table | 6, 3 | 4, P |
| Display Negative Results | 6, 2 | 4, D |
| Size (number of rows and columns) | 1 | 4, S |
| Join with the next table, split the table | 1, 3 / 4 | 4, J / H |
| Formula | 5, 2 | 5 (Formula), 1 |
| Point Mode (show the cell instead of typing it) | F4 in the formula | F4 in the formula |
| Formula Recognition while Typing | 6, 6 | 5, 2 |
| Copy Formula | 5, 3 | 5, P |
| + Subtotal, = Total, * Grand Total | 5, 4 / 5 / 6 | 5, + / = / * |
| Functions | 5, 7 | 5, U |
| Calculate | 5, 1 | A (Calc) |
| Names | 5, 8 | N (Names): 1 Cell, 2 Column, 3 Row, 4 Table, B Block, L List |
| Fill a block with a series | 5, 9 | U (AutoFill) |
| Lines: Left, Right, Top, Bottom, Inside, Outside | 3, 1–6 | 6 (Lines/Fill), 3–8 |
| Lines: All | 3, 7 | 6, A |
| Shading On / Off | 3, 8 | 6, F, 1 / 2 |
| A line with any style and a colour | 3, the side, 8 More | 6, the side, 8 More |
| A fill style with colours | 3, 8, 3 | 6, F, 4 |
| Gray Shading (% of black) | 6, 4 | 6, F, 3 |
| Join, Split | 7, 8 | 7, 8 |
| Insert rows / columns | Ins, 1 / 2, then the number | Ins opens the box **Insert**: 1 Columns, 2 Rows, 3 How Many?, 4 Before Cursor Position, 5 After Cursor Position; Enter inserts |
| Delete rows / columns | Del, 1 / 2 | Del, 2 / 1 |
| Move/Copy: Block, Row, Column | Ctrl-F4, 1 / 2 / 3 | Ctrl-F4 or M, 1 / 2 / 3; 4 is the single cell |
| Move/Copy: Retrieve | Ctrl-F4, 4 | Ctrl-F4 or M, R |

Free numbers: 7 in Column Format; 1, 2, 3, 5 and 8 in Table Format. Header Rows is the number of rows repeated at the top of each page, not a mark on one row. In the 5.1 interface Ins inserts at the cursor; the 6.2 Insert box also inserts after it (5).

### File Manager (F5)

F5 opens the box **Specify File Manager List** with the directory and pattern (`*.*`): type another, or press Enter. **F6** QuickList and **F4** QuickFinder are there too, **=** changes the default (or home) directory, **F8** shows the Directory Tree, and **F5** once more (Redo) shows the last list again. The list then stands in the box **File Manager**, the commands in a column at its right:

| Choice | 5.1 keys in List Files | 6.2 keys in the File Manager |
|---|---|---|
| Open into New Document (into an empty document; the one on the screen stays) | — | 1, O or Enter; double click |
| Retrieve into Current Doc | 1 | 2 or R |
| Look | 6 or Enter | 3 or L |
| Copy | 8 | 4 or C |
| Move/Rename | 3 | 5 or M |
| Delete | 2 | 6 or D |
| Print | 4 | 7 or P |
| Print List° | I or Shift-F7 | 8, T or Shift-F7 |
| Create Dir | — | 9 or I |
| Change Default Dir (Other Directory) | 7 | H |
| Current Dir: another directory or pattern | Enter on a directory | U or F5; Enter on a directory |
| QuickFinder | K° or F4 (the indexes; 7 there is the search screen) | F or F4 (the box QuickFinder Search; F4 there lists the indexes) |
| Find: the files that contain a word | 9 | E Search for Word |
| Name Search | N or F2 | N or F2 |
| QuickList | Q° or F6 | Q or F6 |
| Sort/Setup° (found files: sort by name or relevance) | U or Shift-F1 | S or Shift-F1 |
| Short/Long Display | 5 | S, then 6 |
| Directory Tree° | T or F8; F8 at the Dir prompt | F8; F8 in Specify File Manager List |
| (Un)mark | * | * |
| (Un)mark All | Alt-F5 | Home, * or Alt-F5 |

The long display shows the name, the size (large sizes as K, M or G) and the date; the short display the names alone, so that long names fit. The bottom of the list counts the files and the marked ones, and the top of its frame names the order (`Sort by: Date/Time, Descending`). Choices marked ° are extras of the 5.1 interface: they disappear when the extras are hidden.

**File Manager Sort/Setup** (S or Shift-F1) has **1 Sort List by** (Filename, Extension, Date/Time, Size, Descriptive Name, Descriptive Type, No Sort), **2 Display List Mode** (File Names, or Descriptive Names and Types), **3 Descending Sort**, **4 WordPerfect Documents Only**, **5 Compressed Print for List** and **6 Short Display (Names Only)**. In 1 and 2 choose with the letter, the number or the arrows. OK uses the choices until the program ends; **D** Save Defaults to Setup File keeps them. 6.2 has a speedup file for descriptive names at 6; this program does not need one, so 6 is the short display. In the 5.1 interface the same choices are a menu, **1** to **5**, with **6** Save as Defaults.

**Directory Tree** (F8) shows the directories of the drive as a tree, opened down to the directory you came from. Right opens a directory, Left closes it or goes to its parent. **1** Select Directory (or Enter, or a double click) lists it, **2** Other Drive asks for a drive or a directory, **3** Rescan Drive reads the disk again, **4** Use as Pattern puts the directory into the prompt so that you can change the pattern, **N** Name Search goes to a name, and **Shift-F7** prints the tree. In 6.2 Other Drive is a list of drives; here you type the drive.

**QuickFinder Search** (F or F4) has Search For (F), Search In (I: Directory, Subtree, QuickList Entry, Index), File Pattern (P), File Date Range (D: All Dates, On, Before, After, Between), Document Component (C: Entire Document, Text Only, Summary Fields Only, First Page Only) and Index Groups (G); the buttons are Indexer (F4), QuickList (F6), Clear (L), OK and Cancel. A directory, a subtree and a QuickList entry are searched without an index. In Search In, Index, several index names with `;` between them or the name of an index group search several indexes at once. 6.2 has Document Component in its Operators box and has no index groups in this box; Drive, Search Results, Setup, File List, Redo, Operators and Update Index are not there.

**Look** (3) shows the document summary first when the document has one: 1 Next, 2 Prev, 3 Look at Text, 4 Print Summ, 5 Save to File. From the text, 3 goes back to the summary. Look at a picture file shows the picture in Graphics Mode and Page Mode, and its type, file size and dimensions in Text Mode.

### Speller (Ctrl-F2)

| Choice | 5.1 keys | 6.2 keys |
|---|---|---|
| Word, Page, Document | Ctrl-F2, 1 / 2 / 3 | Ctrl-F2, 1 / 2 / 3 |
| From Cursor (from the word of the cursor to the end) | — | Ctrl-F2, 4 |
| Look Up Word | Ctrl-F2, 5 | Ctrl-F2, 5 |
| Supplemental dictionary for this session (its file name) | Ctrl-F2, 4 | — |
| Edit Supplemental Dictionary | Ctrl-F2, E° | Ctrl-F2, 6 |
| Speller Setup (dictionary chains; numbers, double words, capitals; auto-replace; document dictionary) | Ctrl-F2, S° | Ctrl-F2, Shift-F1 |
| Count Words | Ctrl-F2, 6 | Ctrl-F2, C |
| Language | Ctrl-F2, 7 | Ctrl-F2, N |
| Grammar | Ctrl-F2, G° | Ctrl-F2, G |

When a word is not in the dictionary, the text stands in the upper part of the screen with the word marked, and under it the box **Word Not Found** with the suggestions A to X at the left and the choices at the right:

| Choice | 5.1 keys | 6.2 keys |
|---|---|---|
| Skip Once | 1 | 1 |
| Skip in this Document | 2 | 2 |
| Add to Dictionary | 3 | 3 |
| Edit Word | 4, or Left / Right | 4, or Left / Right |
| Look Up | 5 | 5 |
| Ignore Numbers | 6 (3 for a word with a number) | 6 |
| Replace Word with a suggestion | its letter | its letter; or Up / Down to choose one, then 7 |
| Select Dictionary (the language; the word is then checked again) | — | 8 |
| More suggestions | Enter | Enter |

° Extras of the 5.1 interface.

A double word and a word with irregular case get boxes of their own with the numbers of 5.1 (1 Skip, 3 Delete 2nd Word or Replace Word, 4 Edit Word, 5 Disable). The mouse chooses a suggestion or a choice. Esc ends the check and shows the word count.

### Writing Tools (Alt-F1)

In the 6.2 interface **Alt-F1** opens the box **Writing Tools**: **1** Speller, **2** Thesaurus, **3** Grammar, **4** Document Information. Each opens what it names. **Tools**, **Writing Tools** on the menu bar opens the same box. 6.2 has Grammatik in place of Grammar. In the 5.1 interface Alt-F1 is the Thesaurus, as in 5.1.

### Thesaurus (Alt-F1, 2)

The box **Thesaurus** stands under the text: three columns, the field Word and six buttons. The words have no letters; the arrows choose one.

| Choice | 5.1 keys | 6.2 keys |
|---|---|---|
| Replace (the word of the text) | 1, then the letter | R (the chosen word) |
| View | 2 | V |
| Look Up (a word typed) | 3 | L |
| Clear Column | 4 | C |
| History (the words looked up in this session) | 5° | H; in the list Enter or S |
| Look up a word of a column | its letter | Up / Down, then Enter; or a double click |
| Another column | Left / Right | Left / Right |

° An extra of the 5.1 screen.

### Keyboard Layout (Shift-F1, Keyboard Layout)

The keyboards stand in a box, the choices beside it; the one in use has a `*`.

| Choice | 5.1 keys in the list | 6.2 keys in the list |
|---|---|---|
| Select | 1 or Enter | 1 or Enter |
| Create | 4 | 2 |
| Edit | 7 | 3 |
| Delete | 2 | 4 |
| Copy | 5 | 5 |
| Rename | 3 | 6 |
| Map | 8 | 7 |
| Original keyboard | 6 | O |
| Alternate keyboard (built in) | A | A |
| Name Search | N | N |

**3** Edit opens the box **Edit Keyboard**: the keys of the keyboard with their actions in a list, the choices beside it.

| Choice | 5.1 keys in Keyboard: Edit | 6.2 keys in Edit Keyboard |
|---|---|---|
| Create (a key and its action) | 4 | 1 or C |
| Edit (the action of the key of the bar) | 1 or Enter | 2, E or Enter |
| Delete Mapping (the key has its original action again) | 3 | 3 or D |
| Description | 2 | P |
| Move (the action to another key) | 5 | M |
| Macro: Save, Retrieve | 6, 7 | S, R |
| Key Name Search (press the key; the bar goes to it) | — | N |

**7** Map opens the box **Keyboard Map** with the five rows of keys and the action of each under it. The arrows or the mouse choose a key; its action and description stand below the rows.

| Choice | 5.1 keys in Keyboard: Map | 6.2 keys in Keyboard Map |
|---|---|---|
| Create, Edit (the action of the key, in the macro editor) | 2 | 1 or 2 |
| Delete Mapping | 4 | 3 or D |
| Key (the original action of another key) | 1 | K |
| Description | 3 | P |
| Compose (a character) | 5 | O |
| Key Name Search | — | N |

In both boxes OK (F7) writes the keyboard file.

### Styles (Alt-F8)

The styles of the document stand in the box **Style List**, the choices under the list.

| Choice | 5.1 keys in Styles | 6.2 keys in the Style List |
|---|---|---|
| Select (turn the style on) | 1 or Enter | 1, S or Enter |
| Create | 3 | 2 or C |
| Edit | 4 | 3 or E |
| Delete | 5 | 4 or D |
| Copy (to the document or a library, or under another name) | P° | 5 or P |
| Options (the library files; list the styles made by the user, the system styles) | — | 6 or O |
| Save | 6 | 7 or V |
| Retrieve | 7 | 8 or R |
| Mark (several styles for Copy and Delete) | — | 9 or M |
| Off | 2 | F |
| Update (from the style library) | 8 | U |
| Name Search | N | N |
| Styles from: Document, Personal Library, Shared Library | L° List from | T, L, H |

° Extras of the 5.1 interface.

**2** Create first opens the box **Create Style** (1 Style Name, 2 Style Type, 3 From the Current Paragraph), then **Edit Style**; **3** Edit opens Edit Style at once:

| Choice | 5.1 keys in Styles: Edit | 6.2 keys in Edit Style |
|---|---|---|
| Style Name | 1 | 1 |
| Description | 3 | 2 |
| Style Type | 2 | 3 |
| Based On | B | B |
| Style Contents (the codes) | 4 | 4 |
| Show Style Off Codes | — | 5 |
| Enter Key Action (HRt, Off, Off/On) | 5 | 6 |

The letters N, D, T, C and E are the same in both.

### Tab Set (Shift-F8, 1, 1)

The box **Tab Set** shows the ruler, the tabs under it and the text from the line of the cursor on. It has letters, no numbers, as in 6.2. The arrows move along the ruler (Up and Down from tab to tab); a click on the ruler goes there.

| Choice | 5.1 keys in Tab Set | 6.2 keys in the Tab Set box |
|---|---|---|
| Left, Right, Center, Decimal tab at the cursor | L, R, C, D | L, R, C, D |
| Dot Leader (for the tab of the cursor and the next ones set) | . | T |
| Absolute | T (changes between the two) | B |
| Relative (to the left margin) | T | E |
| Set Tab at a position | the number, Enter | S, the number, Enter (or the number alone) |
| Repeat Every (from the cursor on) | start,distance and Enter | P, the distance, Enter |
| Clear One | Del | O or Del |
| Clear All | Left until the cursor is before the first tab, then Ctrl-End | A |
| Clear from the cursor to the right | Ctrl-End | Ctrl-End |
| OK | F7 | F7 or Enter |

Set Tab and Repeat Every set tabs of the kind marked, with the dot leader if it is marked.

### Paper Size/Type and Labels (Shift-F8, 3, 4 and 5)

The paper definitions stand in the box **Paper Size/Type**, with the size, orientation, type and labels of the chosen one under the list.

| Choice | 5.1 keys in Paper Size/Type | 6.2 keys in Paper Size/Type |
|---|---|---|
| Select | 1 or Enter | 1, S or Enter |
| Create (Add) | 2 | 2 or C |
| Edit | 5 | 3 or E |
| Delete | 4 | 4 or D |
| Copy | 3 | Y |
| Name Search | N | N |

Create asks for the Paper Type (1 to 9) and the Paper Size (1 to 9, O Other) in boxes, then opens **Edit Paper Size/Type**:

| Choice | 5.1 keys in Edit Paper Definition | 6.2 keys in Edit Paper Size/Type |
|---|---|---|
| Paper Name | N | 1 |
| Paper Type | 2 | 2 |
| Paper Size | 1 | 3 |
| Location (Continuous, Bin Number, Manual) | 5 | 4 Paper Location |
| Prompt to Load | 4 | 5 |
| Labels | 8 | L |

**Shift-F8, 3, 5** Labels (only in 6.2; in 5.1 the labels are among the papers) shows the label definitions alone, with **1** Select, **2** Create, **3** Edit, **4** Delete, **F** Labels Off and **N** Name Search. Edit opens the label form itself:

| Choice | 5.1 keys in Format: Labels | 6.2 keys in Edit Label |
|---|---|---|
| Label Description (its name) | — | 1 |
| Label Paper Size | — | 2 |
| Label Size | 1 | 3 |
| Number of Labels | 2 | 4 |
| Top Left Corner | 3 | 5 |
| Distance Between Labels | 4 | 6 |
| Label Margins | 5 | 7 |
| Printer Info | — | I |

### Sort (Ctrl-F9, 2)

Where 5.1 asks two questions (input file, output file), 6.2 has the box **Sort (Source and Destination)**: **1** Document on Screen or **2** File for the source, **3** Document on Screen or **4** File for the destination, then Enter. With Block on, Ctrl-F9 goes straight to Sort in both.

The box **Sort** stands under the text:

| Choice | 5.1 keys in Sort | 6.2 keys in the Sort box |
|---|---|---|
| Record Type (Merge Data File, Line, Paragraph; Table and Parallel Columns come by themselves) | 7 | 1, R or T |
| Sort Keys | 3 | 2 or K |
| Select Records | 4 | 3 or S |
| Select Without Sorting | 5 (Action), 2 | 4, W or A (marks and unmarks) |
| Order (Ascending, Descending) | 6 | O (changes between the two) |
| Case (Lowercase First, Uppercase First, Ignore Case) | 6, 3° | 5 or C |
| Perform Action | 1 | P |
| View | 2 | V |

The keys stand in a list, one below the other: Up and Down go from key to key, Right at the end adds a key, Del removes one; a click on a key edits it. Each key has its own order, as in 6.2: with the cursor on the Type of a key, **d** makes that key descending (↓) and **u** ascending (↑). **O** Order sets all keys at once. 6 (Allow Undo) of 6.2 is free: a sort can always be undone. In the 5.1 interface the order is one for all keys, as in 5.1.

### Help

Help is a box with its topics in the upper part and four buttons under them. What the keys did in 5.1 they still do: a function key shows the page of that key, a letter goes to the features that begin with it, Help once more shows the keyboard template.

| Choice | 5.1 keys in Help | 6.2 keys in the Help box |
|---|---|---|
| Contents (Index, What's New, How Do I, Glossary, Keyboard Template, Keystrokes, Error Messages, Macros, System Information) | the opening screen; 1 to 6 for the topics | C; Up and Down choose a topic |
| Look (open the topic, or the page of the key of a feature) | — | L or Enter; double click |
| Index | a letter: the features with that letter, page by page | a letter: the one list of all features, at that letter |
| Name Search (more than one letter) | — | N, the letters, then Enter; in the Index, the Glossary, Keystrokes and Error Messages |
| Previous (the page shown before) | — | P |
| The page of a function key | the key | the key |
| Keyboard Template | Help again | Help again, or Contents, Keyboard Template |
| Leave Help | Enter | Cancel (Esc) or F7 |
| Help for the open menu or box | Help in the menu | Help in the box; Cancel goes back to it |

The Index shows each feature, its key and the keystrokes of the 6.2 boxes. The page of a function key lists the 6.2 keystrokes of its features first, then the text, which gives the numbers of the 5.1 menus. See [Help, How Do I and Coaches](Help-How-Do-I-and-Coaches).

### Graphics (Alt-F9)

In 6.2 **1** Graphics Boxes has **1** Create, **2** Edit, **3** Numbering and **4** Styles; **5** Options holds the box options of each kind of 5.1. Create starts a Figure Box; **Y** (Box Style) in the box makes it another kind. Create and Edit open the box **Create Graphics Box** or **Edit Graphics Box**, see [Graphics](Graphics#the-box-editor-of-the-62-interface).

| Choice | 5.1 keys | 6.2 keys |
|---|---|---|
| Figure: create | Alt-F9, 1, 1 | Alt-F9, 1, 1 |
| Table Box, Text Box, User Box, Equation: create | Alt-F9, 2 / 3 / 4 / 6, then 1 | Alt-F9, 1, 1, then Y and the style |
| Edit a box | Alt-F9, the kind, 2, its number | Alt-F9, 1, 2: by its number in the document, by its number of its kind, the next or the previous box |
| New Number | Alt-F9, the kind, 3 | Alt-F9, 1, 3 Numbering: the box Counters, with a counter for each kind of box |
| Box options of a kind | Alt-F9, the kind, 4 | Alt-F9, 1, 5 Options, then the kind |
| Box styles | Alt-F9, 8 | Alt-F9, 1, 4 Styles |
| Retrieve Image | Alt-F9, 1, 1, 1 and the name | Graphics menu, Retrieve Image |
| Line | Alt-F9, 5 | Alt-F9, 2 |
| Borders | Alt-F9, 7 | Alt-F9, 3 |

The settings of a box, on the Definition screen of 5.1 and in the box of 6.2:

| Setting | 5.1 keys (Definition screen) | 6.2 keys (Create / Edit Graphics Box) |
|---|---|---|
| Filename | 1 | 1 (F5 there: the built-in pictures) |
| Contents | 2 | 2, a pop-up list |
| Edit the text, picture or equation | 9 | 3 |
| Caption | 3 | 4 |
| Content options, caption options | P, N | 5, then 1 or 2 |
| Border and fill of the box | B | 6 |
| Anchor Type / Attach To | 4 or A | 7, a pop-up list |
| Position | 5, 6 or A | 8 |
| Size | 7 | 9 |
| Text flow, contour | 8 or L | T, then 1 (a pop-up list) or 2 |
| Box style | Y | Y |
| Keep / leave the box | F7 / F1 | F7 or OK / Esc or Cancel |
| The box before / after (Edit only) | — | Home, PgUp / Home, PgDn |

### Mark (Alt-F5)

| Choice | 5.1 keys | 6.2 keys |
|---|---|---|
| Index | Alt-F5, 3 | Alt-F5, 1, 1 |
| ToA Short Form | Alt-F5, 4 | Alt-F5, 1, 2 |
| Cross-Reference | Alt-F5, 1 | Alt-F5, 1, 3 |
| Define | Alt-F5, 5 | Alt-F5, 2 |
| Expand Master Document | Alt-F5, 6, 3 | Alt-F5, 3, 1 |
| Condense Master Document | Alt-F5, 6, 4 | Alt-F5, 3, 2 |
| Subdocument | Alt-F5, 2 | Alt-F5, 3, 3 |
| Generate tables, indexes, references | Alt-F5, 6, 5 | Alt-F5, 4 |
| Bookmark (create, find) | Alt-F5, 8, 2 / 3 | Alt-F5, 5, 3 / 1 |
| Bookmark list (Find and Block, Rename, Delete, Move) | Alt-F5, 8, 5 | Alt-F5, 5 |
| Hyperlink (create, follow) | Alt-F5, 8, 1 / 4 | Alt-F5, 6, 1 / 4 |
| Hypertext: Edit, Delete, Return from Jump, Next, Previous, Hypertext is Active | Alt-F5, 8, 6° | Alt-F5, 6, 2 / 3 / 5 / 6 / 7 / 9 |
| Hidden Text | Ctrl-F8, 6, 1 | Alt-F5, 7; or Ctrl-F8, 6 |
| Compare with another document | Alt-F5, 6, 2 | Alt-F5, 8 Add Markings |
| Remove redline and strikeout | Alt-F5, 6, 1 | Alt-F5, 9 Remove Markings |
| Track Changes | Alt-F5, 7 | Alt-F5, C |

With Block on, Alt-F5 offers the same choices in both interfaces: 1 ToC, 2 List, 3 Index, 4 ToA, and for the Block 5 Track Changes and 6 Bookmark/Link.

### Merge/Sort, Shell, Screen

| Choice | 5.1 keys | 6.2 keys |
|---|---|---|
| Merge with two file names | Ctrl-F9, 1 | (the Run Merge box) |
| Run Merge box | Ctrl-F9, R | Ctrl-F9, 1 |
| Convert Old Merge Codes | Ctrl-F9, 3 | Ctrl-F9, C |
| Field | Shift-F9, 1 | Shift-F9, 1 (form file) |
| End Record | Shift-F9, 2 | Shift-F9, 2 (text data file) |
| Input / Keyboard | Shift-F9, 3 | Shift-F9, 2 (form file) |
| Page Off | Shift-F9, 4 | Shift-F9, 3 (form file) |
| Next Record | Shift-F9, 5 | Shift-F9, M, then NEXTRECORD |
| All merge codes | Shift-F9, 6 | Shift-F9, M (or Shift-F9 twice) |
| Field Names | Shift-F9, 7 | Shift-F9, 3 (text data file) |
| Data table with field names | Shift-F9, 8 | Shift-F9, 1 (table data file) |
| Display of Merge Codes | Shift-F9, 9 | Shift-F9, 6 (form), 4 (text data), 8 (table data) |
| Change File Type (form, data) | (not needed) | Shift-F9, T |
| Shell Command | Ctrl-F1, 2 | Ctrl-F1, 6 |
| Save to / Append to / Retrieve Clipboard | Ctrl-F1, 3 / 4 / 5 | Ctrl-F1, 3 / 4 / 5 |
| Line Draw | Ctrl-F3, 2 | Ctrl-F3, 5 |
| Rewrite | Ctrl-F3, 3 (or Ctrl-F3 twice) | Ctrl-F3, R (or Ctrl-F3 twice) |
| Page Mode / Text Mode | Ctrl-F3, 4 | Ctrl-F3, 4 / 2 |
| Graphics Mode | Ctrl-F3, 5 (6 from Page Mode) | Ctrl-F3, 3 |
| Zoom (in Page Mode) | Ctrl-F3, 5 | Ctrl-F3, 7 |

### Font (Ctrl-F8)

The 6.2 Font box has check boxes and buttons instead of menus: **1** Font, **3** Appearance, **4** Relative Size, **5** Position, **6** Hidden Text, **7** Drop Cap, **8** Print Color (2 is free; 6.2 has Size there, here the size is chosen with the font under 1). Mark with Space or the highlighted letter, change the group with Tab, accept with Enter. The Font menu of the menu bar switches each attribute directly. Print Color (5.1: Ctrl-F8, 5) is **8** in the Font box, and *Print Color...* on the Font menu; its box has 5.1's numbers and letters. **Shift-F1** in the Font box opens Font Setup: **1** Select Initial Font, **2** Select Graphics Fonts (which fonts the lists show), **R** Size Ratios, **C** Color Printing Palette. In the 5.1 interface it is **Ctrl-F8**, **6** Other, **4** Font Setup, with the same choices numbered 1 to 4. The Color Printing Palette is also **6** in the Setup box. See [Formatting](Formatting#font-setup).

### Open and Save (Shift-F10, F10)

| 5.1 | 6.2 |
|---|---|
| Shift-F10: the prompt `Document to be retrieved:` | The box **Open Document**: Filename; Method (Shift-F10 changes it): Open into New Document, Retrieve into Current Document, Open as Copy; Down: the last four files; F4 Templates, F5 File Manager, F6 QuickList |
| F10: the prompt `Document to be saved:` | The box **Save Document**: Filename; Format (the list of all formats); Shift-F1 Save Setup (1 Fast Save, 2 Default Save Format); F9 Code Page; F5 File List; F6 QuickList; F8 Password |

Fast Save is remembered and changes nothing. See [Files and Formats](Files-and-Formats).

### Search and Replace (F2, Shift-F2, Alt-F2)

| 5.1 | 6.2 |
|---|---|
| F2, Shift-F2: the prompts `-> Srch:` and `<- Srch:` | The box **Search**: Search For; B Backward Search, C Case Sensitive Search, W Find Whole Words Only, X Extended Search; F5 Codes, Shift-F5 Specific Codes; F2 searches |
| Alt-F2: `w/Confirm?`, `-> Srch:`, `Replace with:` | The box **Search and Replace**: the same and Replace With, F Confirm Replacement, L Limit Number of Matches; F2 replaces |
| At a prompt: Shift-F1 the options, F5 the codes, Shift-F5 codes with a value (extras) | in the boxes |

See [Editing Basics](Editing-Basics#search-f2-shift-f2).

### Convert Case, Characters, QuickMenu

- **Shift-F3** with Block on: the box Convert Case with 1 Uppercase, 2 Lowercase, 3 Initial Caps.
- **Ctrl-V**, **Ctrl-2** (and **Ctrl-W** with the Ctrl-letter keys of 6.2): the box **WordPerfect Characters** with 1 Set, 2 Number, 3 Characters. In the 5.1 interface press the Compose key twice.
- The right mouse button opens the menu bar, or a QuickMenu when **Shift-F1**, **L**, **R** says so. This choice does not depend on the interface.

## The menu bar

With the 6.2 interface the bar has the ten menus of 6.2. Each item does what the key shown beside it does. An item in brackets cannot be chosen at the moment (Cut and Copy need a Block; the Table items below Edit need the cursor in a table). A ► opens a submenu, given here in parentheses.

| Menu | Items |
|---|---|
| **File** | New, Open, Retrieve, Open as Copy, Template, Close, Save, Save As; File Manager, Master Document (Expand, Condense, Subdocument), Compare Documents (Add Markings, Remove Markings, Compare with Disk Document, Accept All Changes, Reject All Changes, Revisions), Summary, Password (Add/Change, Remove); Setup (Mouse, Display, Environment, Keyboard Layout, Location of Files, Color Printing Palette, Initial Settings, Work Like), Print, Print Preview; Go to Shell, Exit, Exit All Docs |
| **Edit** | Undo, Redo, Undelete, Repeat; Cut, Copy, Paste, Append (To File); Block, Select (Sentence, Paragraph, Page), Convert Case (To Upper, To Lower); Search, Replace, Bookmark, Set QuickMark, Find QuickMark, Go to |
| **View** | Text Mode, Graphics Mode, Page Mode (the one in use has a check mark); Reveal Codes, Split Window, Print Preview; Button Bar, Button Bar Setup (Edit, Select, Options), Zoom (Automatic, Whole Page Width, Classic 80 Columns, Larger Text, Smaller Text; in Text Mode Ctrl+= and Ctrl+Shift+- do the last two, in Page and Graphics Mode they zoom the page), Ribbon, Outline Bar, Ruler, Pull-Down Menus, Horizontal Scroll Bar, Vertical Scroll Bar; Screen Setup |
| **Layout** | Character, Line, Page, Document, Columns; Envelope, Make It Fit, Other; Margins, Justification (Left, Center, Right, Full, Full, All Lines), Tab Set, Alignment (`Indent ->`, `Indent -><-`, `Margin Rel <-`, Center, Flush Right, Tab Align, Hard Page); Header/Footer/Watermark, Footnote and Endnote (Create, Edit, New Number, Options; Endnote also Placement), Comment (Create, Edit, Convert to Text); Styles, QuickFormat |
| **Tools** | Writing Tools (the Writing Tools box, as Alt-F1), Macro (Play, Record, Control; Stop and Edit), Outline (On, Off, Move Family, Copy Family, Delete Family, Outline Style; Edit Outline, Show Levels, Hide/Show Body Text, Hide Family, Show Family, Change to Body Text / Outline Level), Merge Codes, Merge, Sort, Date (Text, Code, Format); Mark Text (Index, Table of Contents, List, Cross-Reference, Table of Authorities; Define, Generate; Bookmark, Hypertext, Hidden Text; Track Changes); Math (On, Off, Define, Calculate, Floating Cell), Spreadsheet, Hypertext |
| **Font** | Font, Normal, Size/Position (Superscript, Subscript; Fine, Small, Large, Very Large, Extra Large); Bold, Underline, Double Underline, Italics, Outline, Shadow, Small Caps, Redline, Strikeout; Characters, Hidden Text, Drop Cap, Print Color |
| **Table** | Create Table, Edit; Insert, Delete, Move/Copy, Join Cells, Split Cell(s); Cell Format, Column Format, Row Format, Table Format, Lines/Fill; Calculate, Formula, Functions, Names |
| **Graphics** | Retrieve Image, Graphics Boxes (Create, Edit, Numbering, Styles, Options), Graphics Lines (Create Horizontal, Create Vertical, Edit Horizontal, Edit Vertical), Borders (Paragraph, Page), Line Styles, Line Draw |
| **Window** | Minimize, Frame, Maximize; Tile, Cascade; Next, Previous, Switch, Switch to; Move, Size, Split Screen |
| **Help** | Contents, Index, How Do I, Template; Coaches, Macros, Tutorial; System Information |

**Help, How Do I** presses the right keys for the interface in use and shows them; **Help, Coaches** teaches a task step by step.

**Tools**, **Macro** has the three items of 6.2: Play (Alt+F10), Record (Ctrl+F10) and Control (Ctrl+PgUp). Two items are this program's own: Stop ends the recording, and Edit opens a macro in the macro editor (Home, Ctrl-F10). Record and Edit can be chosen while no macro is recorded, Stop only while one is.

## What stays as in 5.1

- **Ctrl-F5** is still Text In/Out (1 Dos Text, 2 Password, 3 Save As, 4 Comment, 5 Spreadsheet, 6 Revisions, 7 Document Info, 8 Link/Bookmark), in a box with its 5.1 numbers. In 6.2 that key is Outline, and those choices are spread over other boxes; here they are reachable both ways. With Block on, the 5.1 interface first asks `Create a comment?` and shows the menu after No; the 6.2 box opens at once with the Block kept (7 Document Info counts it, 8 makes a link of it), and asks that question under 4 Comment.
- **Footnote Options** and **Endnote Options** are boxes, but with 5.1's numbers.
- These screens fill the screen and are numbered as in 5.1: **Page Number Position**, **Math Definition**, **Paragraph Number Definition** (Shift-F5, D), the definition screens of **Mark Text, Define** (the Define box itself is new), the options screens of each kind of **graphics box** (after the box Box Options) and the **graphics line** screens (after the box Graphics Lines), **Select Printer**, the **Base Font** list (also under 1 Font of the Font box), **Document Information**, **Spreadsheet: Import**, and the **macro editor** (Macro: Edit).
- Line Draw, Go To and Outline Edit stay on the bottom line.
- A macro that presses menu numbers was recorded for one interface. Where the numbers differ, it does not do the same in the other. Macros that use the letters work in both.

## What 6.2 has and this program does not

The list is in [For WordPerfect 6 Users](For-WordPerfect-6-Users#not-here). In the boxes on this page these numbers are left free:

| Box | Free | What 6.2 has there |
|---|---|---|
| Display (Shift-F1, 2) | 1 | Graphics Mode Screen Type/Colors |
| Screen Setup (Shift-F1, 2, S) | 3 | Display of Merge Codes |
| Window Options (Shift-F1, 2, S, 4) | 2 | |
| Location of Files (Shift-F1, 5) | 4, 6 | Printer Files, Graphics Files |
| Line Numbering Format | 1, 3, 5 | |
| Character Format (Shift-F8, 6) | 7 | Special Codes |
| Other Format (Shift-F8, 7) | 1 | Block Protect (here: Shift-F8 with Block on) |
| Print (Shift-F7) | 5 | Blocked Text (here: Shift-F7 with Block on) |
| Font (Ctrl-F8) | 2 | Size (here: asked after the font under 1) |
| Text Columns (Alt-F7, 1) | 4 | |
| Column Format, Table Format (Table Edit) | 7; 1, 2, 3, 5, 8 | |
| Shell (Ctrl-F1) | 2 | |
| Hypertext (Alt-F5, 6) | 8 | |
| Sort | 6 | Allow Undo (a sort can always be undone) |
| Edit Text Screen Colors | 5 | Font |

The Font box has Hidden Text and Drop Cap on **6** and **7**, where 6.2 has its Underline group; Underline Spaces/Tabs is **U** in Other Format.
