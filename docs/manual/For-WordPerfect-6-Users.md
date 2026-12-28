# For WordPerfect 6 Users

If you learned WordPerfect 6.0, 6.1 or 6.2 for DOS, this page is your start. It tells you how to make the program work like 6.2, where each 6.2 function is, what is not here, and what works differently.

Be aware of what the program is: it started as a re-creation of WordPerfect **5.1**, and it still starts up as 5.1. The features, the look and the habits of 6.2 were added in version 2. Nearly all of 6.2 is here. Some of it is not, and this page says so plainly.

## Switching on

One preset makes the program work like 6.2 in every respect it can:

1. Press **Shift-F1** (Setup).
2. Press **O** Work Like.
3. Press **2** Everything like WordPerfect 6.2.
4. Press **Y**.

The change is immediate and is kept for the next start. The Setup box now reads *Work Like: WordPerfect 6.2*. Work Like is **O** in Setup in both interfaces (**L** is Location of Files, as in 5.1 and 6.2). To go back to the program as it first started: **Shift-F1**, **O**, **1**, **Y**.

The preset sets ten things at once. Each is a row of Work Like and can also be set by itself:

| Row | What you get with the 6.2 way |
|---|---|
| **I** Interface | Every menu is a dialog box, numbered as in 6.2; the menu bar of 6.2 is always on top. |
| **C** Ctrl-Letter Keys | Ctrl-B, Ctrl-I, Ctrl-U, Ctrl-N, Ctrl-X, Ctrl-C, Ctrl-V and the others. See [below](#the-ctrl-letter-keys-of-62). |
| **M** Macros Recorded as | Ctrl-F10 records commands (`Font("Courier New")`), not keystrokes. |
| **G** Merge Codes Written as | `FIELD(1)`, `ENDRECORD`, not `{FIELD}1~`, `{END RECORD}`. |
| **F** Formula Order | Multiplication and division before addition and subtraction. |
| **D** Formula Results Displayed as | `5`, not `5.00`. |
| **R** Right Mouse Button | The QuickMenu at the pointer. |
| **A** Auto Code Placement | Format codes go to the start of the paragraph or the top of the page. |
| **N** New Documents Start with | Left justification. |
| **H** Headers and Footers Start with | The document's Initial Codes only, not the margins and font in front of the header code. |

[Setup](Setup#o-work-like) describes each row exactly. If you only want the look of 6.2 and none of the rest, set the first row alone: **Shift-F1**, **2** Display, **I** Interface, **2**.

Then choose your view, as in 6.2: **View**, **Text Mode**, **Graphics Mode** or **Page Mode** (or **Ctrl-F3**, **2**, **3**, **4**). The program starts in Text Mode.

**The keyboard.** The program starts with the keyboard of 6.2: F1 = Help, Esc = Cancel, **F3 = Switch To** (the list of the open documents) and **Ctrl-R = Repeat**. **Home**, **1** to **9** goes straight to a document. If you used the "WP 5.1 keyboard" in 6.2 (F1 Cancel, F3 Help, Esc Repeat), choose it in **Shift-F1**, **3** Environment, **K** Alternate Keyboard, **N**. Your own keyboard files of 6.2 (`.WPK`) can be selected in **Shift-F1**, **4** (see [Keyboards of 6.2](#keyboards-of-62)).

## What then looks and works like 6.2

- **The menu bar** is on top, with the ten menus of 6.2: File, Edit, View, Layout, Tools, Font, Table, Graphics, Window, Help. Open it with **Alt-=** or the mouse. **View**, **Pull-Down Menus** takes it off the screen and puts it back; Screen Setup has *Alt Key Activates Menus*.
- **Every menu is a dialog box** over your document, with the title, the numbers and the letters 6.2 gave it: Format (1 Line, 2 Margins, 3 Page, 4 Document, 5 Header/Footer/Watermark, 6 Character, 7 Other, 8 Make It Fit, 9 QuickFormat), Setup, Print, Font, Notes, Mark, Graphics, Columns/Tables, Date, Merge/Sort, Screen.
- **The larger screens are arranged as in 6.2:** Table Edit with its frame of commands, the File Manager with its column of commands, Open Document and Save Document, Search and Search and Replace, the Speller with the Word Not Found box, the Thesaurus, the Style List and Edit Style, Tab Set, Paper Size/Type and Labels, Sort, Run Merge, the editor for graphics boxes, Bookmark, Hypertext, Counters, Keyboard Layout with Edit Keyboard and Keyboard Map, the colour schemes, Print Preview, and Help with Contents, Look and Name Search.
- **The function keys** are those of 6.2, as its keyboard template shows them (Help, Keyboard Template): Shift-F8 Format, Ctrl-F8 Font, Alt-F7 Columns/Tables, Alt-F9 Graphics, Shift-F7 Print, F5 File Manager, Ctrl-F2 Speller, Ctrl-F5 Outline, F10 Save As, Ctrl-F12 Save, and F11 and F12 with Shift, Ctrl and Alt (Ctrl-F11 Tab Set, Shift-F11 WP Characters, Alt-F11 Table Edit, Shift-F12 Bookmark, Alt-F12 Envelope). In the 5.1 interface the keys are those of 5.1.
- **The Ctrl-letter keys**, the QuickMenu, macro recording, merge codes, formulas and code placement behave as in 6.2.
- **In a box:** a number or the highlighted letter chooses, as in 6.2; the mouse works; **F7** accepts and returns to the document; **Esc** closes one box; **F1** opens the help for the box.
- **A number that is missing** in a box (the box shows 1, 2, 5, 7) belongs to a 6.2 choice this program does not have. Its place is left free so that the other numbers stay where your fingers expect them.

[The 6.2 Interface](The-6.2-Interface) lists every box and every key. If you want to understand how the 5.1 and the 6.2 side fit together, read [Two Interfaces, One Program](Two-Interfaces-One-Program).

## The screen: views and bars

| In 6.2 | Here |
|---|---|
| Text Mode, Graphics Mode, Page Mode | The same three, on the **View** menu and on **Ctrl-F3**. Graphics Mode and Page Mode have no screen types or colour schemes of their own. |
| Zoom | In Graphics and Page Mode: **Ctrl-F3**, **7**, then Percentage (typed) or Page Width; Ctrl + = and Ctrl + Shift + minus step through 50 to 400 %. Margin Width and Full Page are not choices. **View**, **Zoom** sets the size of the *text* screen instead. |
| Button Bar | **View**, **Button Bar**; **View**, **Button Bar Setup**: Edit (Add Menu Item, Add Feature, Add Macro, Delete Button, Move Button), Select (several named bars: create, delete, rename), Options (top, bottom, left or right side). The buttons show text only; no Add Button Bar or Paste Button. See [Screen Views and Bars](Screen-Views-and-Bars#button-bar). |
| Color Schemes (text mode) | **Shift-F1**, **2**, **2**, **2**: named schemes with Select, Create, Edit, Delete and Copy. Edit has Text Attributes and Menus & Dialogs: the colours of the boxes are part of the scheme. See [Setup](Setup#color-schemes-shift-f1-2-1-5). |
| Ribbon | **View**, **Ribbon**: justification, font, size, Styles, columns. A click opens the menu; there are no drop-down lists and no Zoom field. |
| Outline Bar | **View**, **Outline Bar**. |
| Ruler (in 6.2: a Window option) | **View**, **Ruler**. |
| Scroll bars | **View**, **Vertical Scroll Bar** and **Horizontal Scroll Bar**. One setting each, for all views. |
| Reveal Codes | **Alt-F3** or **F11**, as always. A double click on a code opens its box. |
| Framed windows, Tile, Cascade | **Ctrl-F3**, **1** Window, or the **Window** menu: Minimize, Frame, Maximize, Tile, Cascade, Next, Previous, Switch to, Move, Size, for up to nine documents. Frames are moved and sized with the mouse or the arrow keys. The position stays on the status line, not in the frame. See [Screen Views and Bars](Screen-Views-and-Bars). |

All of these are described in [Screen Views and Bars](Screen-Views-and-Bars).

## Where is it? Feature by feature

Keys are for the 6.2 interface. "Differences" names only what a 6.2 user would stumble over; the pages linked have the rest.

### File

| In 6.2 | Here | Differences |
|---|---|---|
| File, New | **File**, **New** | Goes to the first of nine documents that is free. |
| File, Open; Retrieve | **Shift-F10**; **File**, **Open** or **Retrieve** | The box Open Document: Filename, the Method (Open into New Document, Retrieve into Current Document, Open as Copy; Shift-F10 changes it), the last four files on **Down**, F4 Templates, F5 File Manager, F6 QuickList. The file format is recognized; there is no format list for opening. |
| Open as Copy | **File**, **Open as Copy** | Opens the file as a document without a name. |
| Save, Save As | **Ctrl-F12**; **F10** | The box Save Document: Filename, Format (every format the program writes), Shift-F1 Save Setup, F9 Code Page for text files, F8 Password. Without a format chosen the extension you type decides; without an extension it is a **Word document**, unless you change the Default Save Format. Fast Save is a check box that is remembered and changes nothing. See [Files and Formats](Files-and-Formats). |
| File Manager | **F5** | Laid out as in 6.2, with Print List (**8**), Sort/Setup (**Shift-F1**: by file name, extension, date and time, size, descriptive name or type; descending; descriptive names shown; short display) and the Directory Tree (**F8**). In the 5.1 interface: **Shift-F7**, **Shift-F1** and **F8** in List Files. Other Drive in the tree is typed, not picked from a list. |
| QuickFinder | **F4** in the File Manager | The box QuickFinder Search with Setup, Indexer, Clear, Redo, Operators (**F2**), Update Index and QuickList: with an index, several indexes or an index group, or without an index over a directory, a subtree, a drive, a QuickList entry or the last search results; by file date range; by document component. The Operators box has the four lists of 6.2 and every operator: `& \| ! .. ( ) " " ? *`, `/Entire /Text_Only /FirstPage /Summary` and the summary fields, `/Case /NoCase`, `/Document /HardPage /Page /Paragraph /Sentence /Line /Field /Record` and `/5`. **F4** opens the File Indexer: Create Index Definition, Edit, Generate Marked Indexes, Delete, Rename, **\*** and **+** marks, Index Details; the Index Options Level, Exclude Files, the document component, Index Documents Only, Include Numbers and Manual Update Only. See [QuickFinder, QuickList and Templates](QuickFinder-QuickList-and-Templates). |
| QuickList | **F6** in the File Manager | One list. |
| Template | **File**, **Template** | Letter, Memo and Fax Cover Sheet come with the program and fill in your Personal Information, which is asked once. Any document in the template folder is a template too. The templates of 6.2 itself are not here. |
| Summary | **File**, **Summary** (Shift-F8, 4, 4) | Descriptive Name and Type, Author, Typist, Subject, Account, Keywords, Abstract, with Setup (Shift-F1), Extract (Shift-F10), Print (Shift-F7), Save (F10) and Delete (F9). No field selection or field order. |
| Password | **F10**, **F8** (Password... in the box Save Document) | A Word document is encrypted the way Word does it, a `.wp5` file the 5.1 way. **A `.wpd` file is written without a password.** |
| Master Document, Compare Documents | **File** menu; **Alt-F5**, **3** and **8**, **9** | Compare marks the differences with redline and strikeout; there is no choice of word, phrase, sentence or paragraph. |
| Print/Fax | **Shift-F7** | The box is called Print and has 6.2's frames and buttons (Setup, Print, Close, Cancel); there is no fax (no 9 Fax Services). 1 to 5 mark what is printed, Print (Enter) prints it. Multiple Pages, Control Printer, Print Job Graphically, Output Options and the Document Settings (Text Quality, Graphics Quality, Print Color) are there. Binding Offset is in Format: Other, Printer Functions, as in 6.2. Control Printer shows the print queue of your system; Rush Job is not possible. See [Printing, View Document and PDF](Printing-View-Document-and-PDF). |
| Print Preview | **Shift-F7**, **7**; View, Print Preview | The menus File, View and Pages, thumbnails, Zoom In and Out, Zoom Area, Select Area and a Button Bar. The Button Bar cannot be edited. An area is marked with two clicks, not by dragging. |
| Go to Shell | **Ctrl-F1** | **1** opens a command prompt; **6** runs one command. **3**, **4**, **5** save to, append to and retrieve the clipboard of your system: there is one clipboard, not the numbered ones of the Shell. No mail. |
| Exit, Exit WP | **F7**; **File**, **Exit All Docs** | |

### Edit

| In 6.2 | Here | Differences |
|---|---|---|
| Undo (Ctrl+Z), Undelete (Esc) | The same keys | Undo goes back many steps. **Edit**, **Redo** puts a step back; **Ctrl-Y** does it too, unless the Ctrl-letter keys of 6.2 are on (then Ctrl-Y is the next document, as in 6.2). |
| Cut, Copy, Paste | **Ctrl-F4** Move; **Shift-Del**, **Ctrl-Ins**, **Shift-Ins** with the clipboard of your system | Ctrl+X, Ctrl+C and Ctrl+V work when the Ctrl-letter keys of 6.2 are on. Without them, Ctrl-V is Compose, as in 5.1. |
| Cut and Paste (Ctrl+Del), Copy and Paste (Ctrl+Ins) | The same keys and Edit menu items in the 6.2 interface | With Block on, as in 6.2: Enter puts the text where the cursor is. Without a block Ctrl-Del deletes the word and Ctrl-Ins copies nothing; in the 5.1 interface Ctrl-Ins copies the Block to the clipboard of your system. |
| Block (Alt+F4), Select | The same; **Shift** with the cursor keys also blocks | |
| Convert Case | **Shift-F3** with Block on | 1 Uppercase, 2 Lowercase, 3 Initial Caps. |
| Search, Replace | **F2**, **Shift-F2**, **Alt-F2** | The boxes Search and Search and Replace: Backward, Case Sensitive, Whole Words Only, Extended Search, Confirm Replacement, Limit Number of Matches, Codes (F5) and Specific Codes (Shift-F5). With Case Sensitive off the rule of 5.1 holds: small letters find capitals too, capitals only capitals. Specific Codes has the fourteen entries of 6.2 (margins, margin adjustments, font, font size, justification, line spacing, horizontal and vertical advance, overstrike, style), each with the small value box of 6.2. |
| Bookmark | **Alt-F5**, **5** | The box Bookmark: 1 Find, 2 Find and Block, 3 Create, 4 Rename, 5 Delete, 6 Move, Name Search, Set QuickMark on Save. Also **Shift-F12**. |
| QuickMark | **Ctrl-Q** sets, **Ctrl-F** finds | As in 6.2. |
| Go to | **Ctrl-Home** | The 5.1 prompt on the bottom line. |

### View

See the table under *The screen* above. **View**, **Screen Setup** (also Shift-F1, 2, 3, and Ctrl-F3, Shift-F1) holds the bars, the scroll bar, the ruler, the comments display, the file name on the status line, the Reveal Codes window size and the zoom of the text screen.

### Layout

| In 6.2 | Here | Differences |
|---|---|---|
| Line, Page, Document, Other, Character | **Shift-F8**, **1**, **3**, **4**, **7**, **6** | 6.2 numbers. |
| Margins | **Shift-F8**, **2** | The four document margins and the paragraph margins: Left and Right Margin Adjustment, First Line Indent, Paragraph Spacing. With a Block on they are not set for the block only. See [Formatting](Formatting#paragraph-margins). |
| Tab Set | **Shift-F8**, **1**, **1** | The 6.2 box with its letters. |
| Justification | **Shift-F8**, **1**, **2** | Left, Center, Right, Full and Full, All Lines. |
| Columns | **Alt-F7**, **1** | The Text Columns box: Newspaper, Balanced Newspaper, Parallel, Parallel with Block Protect, the number, the distance, Column Borders, Custom Widths, Off. No Line Spacing Between Rows; Custom Widths is typed on one line. See [Tables, Columns and Math](Tables-Columns-and-Math#text-columns). |
| Tables | **Alt-F7**, **2**; the **Table** menu | See *Table* below. |
| Envelope | **Shift-F8**, **3**, **7**; Layout, Envelope | A box with Envelope Size (with sizes of your own), Omit Return Address, Save Return Address as Default, the two addresses (the mailing address taken from the letter), a POSTNET bar code and Setup (bar code made, typed or none; address positions). The addresses are typed in their frames in the box; Last Return Addresses and Last Mailing Addresses list the addresses used before. Print prints the envelope alone, Insert adds it as the last page with the codes 6.2 writes; Close asks before it clears the addresses, as in 6.2. Setup has Bar Code Position, Above or Below Address. Also **Alt-F12**. |
| Header/Footer/Watermark | **Shift-F8**, **5** | Headers A and B, Footers A and B, Watermarks A and B; **B** Space Below Header, **A** Space Above Footer. |
| Footnote, Endnote | **Ctrl-F7**, **1**, **3** | |
| Comment | **Ctrl-F7**, **2** | Comments are exchanged with Word. |
| Page Numbering | **Shift-F8**, **3**, **1** | The 6.2 box: Position, Page Number, Secondary Page Number, Chapter, Volume (each with New Number, Numbering Method, Increment, Decrement, Display in Document), Page Number Format, Insert Formatted Page Number. The number names of a format are typed (`[chpt #]`); there is no Number Codes list, and no font for the page number. |
| Paper Size/Type, Labels | **Shift-F8**, **3**, **4** and **5** | Labels lists your label definitions and then 37 built-in letter and A4 sheets (Edit makes your own copy of one; Delete refuses them). There is no Label File choice to load other lists, and no Laser/Tractor-Fed display. Edit of a paper has **4** Paper Location and **5** Prompt to Load; Edit of a label has them under **I** Printer Info. Printing from the Print box asks you to load such paper first. The bin number is only kept. See [Formatting](Formatting#built-in-label-sheets). |
| Center Current Page, Center Pages | **Shift-F8**, **3**, **2**, **3** | |
| Suppress | **Shift-F8**, **3**, **9** | With Watermark A and B on **5** and **6**. |
| Subdivide Page, Double-sided Printing, Delay Codes, Page Borders | **Shift-F8**, **3**, **6**, **8**, **D**, **B** | |
| Make It Fit | **Shift-F8**, **8** | |
| QuickFormat | **Shift-F8**, **9** | The box of 6.2 (Style Name, Allow Automatic Update; both shown, fixed). Copies fonts and attributes, or paragraph format. Headings are not linked for automatic update. |
| Styles | **Alt-F8** | The Style List of 6.2: the document, the personal or the shared library (**T**, **L**, **H**); 1 Select, 2 Create, 3 Edit, 4 Delete, 5 Copy, 6 Options (library files, user and system styles), 7 Save, 8 Retrieve, 9 Mark. Types: Paragraph, Character and Open (outline styles are made through Outline Style); no (Auto) types. Based On is a choice of Edit Style (**B**), not a code in the contents. Enter Key Action can link to another style. See [Styles and Outlines](Styles-and-Outlines#styles-of-wordperfect-6). |
| Block Protect | **Shift-F8**, **7**, **1** with Block on | In the 5.1 interface Shift-F8 with Block on asks `Protect block?`. |
| Drop Cap | **Font**, **Drop Cap...** on the menu bar; or Shift-F8, 6, 8 | In Text, In Margin, **E** Edit, **P** Previous (Use Previous), Off. Edit has the number of characters, the first word, the height, the percent in the margin, wrap, and the font and appearance of the drop cap. Not there: Adjust Paragraph Text Down, Shift Text, the descender and diacritic boxes, Border/Fill. |
| Hidden Text | **Font**, **Hidden Text...** on the menu bar; or Alt-F5, 7 | |
| Counters | **Shift-F8**, **6**, **4** | The Counters box: your own counters with levels and numbering methods, and the five counters of the graphics boxes. A counter in a caption or inside a box counts on its own. No cross-references to counters. See [Formatting](Formatting#counters). |
| Insert Filename, Bar Code | **Shift-F8**, **7**, **5** and **8** | The file name with or without its path; a POSTNET bar code of 5, 9 or 11 digits. |
| Redline Method | **Shift-F8**, **4**, **5** and **6** | Printer Dependent, Left, Alternating, Right, and the Redline Character. |

### Tools

| In 6.2 | Here | Differences |
|---|---|---|
| Speller | **Ctrl-F2** | 6.2 box and Word Not Found box, Speller Setup (**Shift-F1**) with dictionary chains, Edit Supplemental Dictionary (**6**) with Skip, Replacement and Alternates words, and a dictionary kept in the document. The dictionaries are Hunspell dictionaries; the language is on **N**. |
| Thesaurus | **Alt-F1**, **2** (Alt-F1 is the Writing Tools box) | The 6.2 box with three columns, Replace, View, Look Up, History and Clear Column. The words come from LibreOffice thesaurus files, not from those of 6.2. |
| Grammatik | **Ctrl-F2**, **G** | Not Grammatik. An optional connection to the free program **LanguageTool**, which you install yourself. It has never been run against a real LanguageTool server by the authors. See [Spelling, Thesaurus and Languages](Spelling-Thesaurus-and-Languages). |
| QuickCorrect | **Alt-F1**, **6** (also **Shift-F1**, **3**, **X**, **1** Typing Aids) | The QuickCorrect box: Capitalize First Letter, Correct TWo IRregular CApitals, Double Space to Single Space, the end-of-sentence spaces, Turn on Single Quotes and Turn on Double Quotes with the characters for Open and Close (List Quotes F5), Use Regular Quotes with Numbers, Replace Words as You Type and the Replacement Word List (Add, Edit, Delete). The built-in list of slips is our own, not that of 6.2. |
| Document Information | **Alt-F1**, **4** | Words, characters, standard lines and pages, an invoice amount. Not sentences or average word length. |
| Macro: Play, Record | **Alt-F10**, **Ctrl-F10** | Both kinds: the command macros of 6.x and the keystroke macros of 5.1. Which kind Ctrl-F10 records is set in **Shift-F1**, **O**, **M** *Macros Recorded as*. See [WordPerfect 6 Macros](WordPerfect-6-Macros). |
| Outline | **Ctrl-F5**; Tools, Outline; **Ctrl-O**; paragraph numbers: **Shift-F5**, **P**, **D** | The Outline box has the choices, numbers and letters of 6.2. Outline Edit (Ctrl-O) and the Outline Bar move and promote families, show levels, hide body text and hide one family (**-** and **+**). The definition screen is that of 5.1. Hide Family also hides the body text under the item, which 6.2 leaves on the screen. Outline styles: **Ctrl-F5**, **3**: Bullets, Headings, Legal, Numbers, Outline, Paragraph and your own; no Legal 2. |
| Merge | **Shift-F9**, **Ctrl-F9**, **1** | Form files and data files (text or table), `FIELD(name)`, the Run Merge box with its options. Shift-F9 asks "Form or Data" once. To see the codes as 6.2 writes them, set **Shift-F1**, **O**, **G** *Merge Codes Written as* to 6.2. See [Merge and Sort](Merge-and-Sort). |
| Sort | **Ctrl-F9**, **2** | The 6.2 boxes, with an order for each key and **5** Case. Parallel columns are sorted row by row when the cursor is in them. There is no Allow Undo: a sort can always be undone. |
| Date | **Shift-F5**, **1**, **2**, **3** | |
| Index, Table of Contents, List, Table of Authorities, Cross-Reference, Generate | **Alt-F5**, **1**, **2**, **4** | 6.2 numbers; the definition screens are those of 5.1. A reference can be tied to a page, secondary page, chapter or volume number, a paragraph, a note or a box; not to a counter. |
| Math | **Alt-F7**, **3** | The math columns of 5.1. |
| Spreadsheet Import and Link | **Alt-F7**, **5** | Reads Lotus 1-2-3, Quattro Pro, Excel (`.xls` and `.xlsx`), DIF and CSV. Not PlanPerfect. See [Spreadsheets](Spreadsheets). |
| Hypertext | **Alt-F5**, **6** | The 6.2 box: Create, Edit, Delete, Jump/Run, Return from Jump, Next and Previous Link, Hypertext is Active. A link goes to a bookmark, another document, a macro or a web or e-mail address, and looks like highlighted text or a button. No Edit Hypertext Style. |
| Sound Clip | — | Not here. |

### Font

| In 6.2 | Here | Differences |
|---|---|---|
| Font box | **Ctrl-F8** | As in 6.2: **1** Font and **2** Size as drop-down lists (type a name or a size), **3** Appearance, **4** Relative Size, **5** Position, **6** Underline (Spaces, Tabs), the Resulting Font, and the buttons Setup, Normal, Color... (Print Color), OK and Cancel; the focus starts on OK, and the letters work as in 6.2 (**F** Font, **S** Size, **A**, **R**, **P**, **U** the groups, then the letters of the items). |
| Fonts | | The fonts are those installed on your computer. There are no printer fonts, cartridges or soft fonts to set up. |
| Font Setup | **Shift-F1** in the Font box; 5.1 interface: **Ctrl-F8**, **6**, **4** | **1** Select Initial Font (for the current document or for all new documents), **2** Select Graphics Fonts (which of your fonts the font lists show), **R** Size Ratios, **C** Color Printing Palette. The other choices of 6.2 are about printer fonts and have no meaning here. |
| Color Printing Palette | **Shift-F1**, **6**; or **C** in Font Setup | Named palettes with Select, Create, Edit, Delete, Rename, Copy and Name Search; colours in RGB or HLS. No CMYK. Print Color then offers the colours of the palette in use. See [Formatting](Formatting#color-printing-palettes). |
| WP Characters (Ctrl+W) | **Ctrl-V** or **Ctrl-2** (Font, Characters); **Ctrl-W** with the Ctrl-letter keys of 6.2 | The box of 6.2 with 1 Number, 2 Set, 3 Characters, and also the Unicode number (**U**) and the Unicode blocks. The sets 13 Arabic and 14 Arabic Script are not there (use the Unicode block Arabic). Two characters typed in Number compose, as in 5.1. |

### Table

| In 6.2 | Here | Differences |
|---|---|---|
| Create, Edit | **Alt-F7**, **2** (in a table the focus is on Edit); **Alt-F11** | Table Edit has the 6.2 frame, the letters and the row numbers, with the table alone at the top of the screen. |
| Cell, Column, Row, Table Format | **1** to **4** in Table Edit | Appearance and size of the text of a cell or column, justification with decimal align and its position, vertical alignment, number type, lock, ignore when calculating, column width and fixed width, row height, single-line rows and row margins, header rows, position. The boxes are laid out as in 6.2. Column Margins of one column are dim; Table Format sets them for the whole table. |
| Lines/Fill | **6** in Table Edit | Seven line styles and a grey shading at once; every line style and a colour under **8** More, **F** Fill opens Fill Style and Color (the Fill Styles box, and the Color Selection box for the foreground and background colour). **1** Default Line and **2** Border/Fill for the whole table. |
| Formulas, Functions, Names, Calculate | **5**, **N**, **A** in Table Edit | 109 functions. In the 6.2 way of calculating, multiplication comes before addition, and a result is shown as it is (5, not 5.00). The Work Like preset sets both; alone they are **Shift-F1**, **O**, **F** and **D**. |
| Data Fill | **U** AutoFill in Table Edit | |
| Floating Cell | **Alt-F7**, **4** | |
| Join, Split | **7**, **8** in Table Edit | Cells. Whole tables: **Alt-F7**, **2** Tables, **3** Join or **4** Split, as in 6.2; also **4** Table, **J** Join with Next Table and **H** Split Table Here in Table Edit. After these two you are back in the document. |
| Insert, Delete, Move/Copy | **Ins**, **Del**, **Ctrl-F4** in Table Edit | Insert asks how many, and before or after the cursor. Formulas follow their cells. |
| Column widths | **Ctrl-Left**, **Ctrl-Right** in Table Edit; **2** Column, **8** Width | A wider column takes its room from the columns to its right. |

See [Tables, Columns and Math](Tables-Columns-and-Math).

### Graphics

| In 6.2 | Here | Differences |
|---|---|---|
| Retrieve Image | **Graphics**, **Retrieve Image** | Opens the box Create Graphics Box and asks for the file name at once. Pictures can be PNG, JPEG, BMP, GIF or WPG, and also PCX, TIFF, TGA, CGM, WMF, HPGL, DXF and EPS (of an EPS file the preview is shown and printed). See [Graphics](Graphics). **F5** at the Filename prompt lists some thirty simple built-in pictures of the program's own; the pictures that came with 6.2 are not here, but your own WPG files work. |
| Graphics Boxes | **Alt-F9**, **1**: 1 Create, 2 Edit, 3 Numbering, 4 Styles | Create and Edit open the box Create Graphics Box or Edit Graphics Box with the numbers of 6.2: filename, contents, caption, content and caption options, border and fill of the box, Attach To, position, size, text flow and contour, box style. A new box is a Figure Box; **Y** makes it another kind or style (Button, Watermark Image, Inline Equation, styles of your own). Numbering opens the box Counters, as in 6.2. **5** Options holds the box options of 5.1. See [Graphics](Graphics#the-box-editor-of-the-62-interface). |
| Image Editor | Box editor, **3** Image Editor | Move, scale, rotate, mirror, invert, black and white, brightness, contrast and fill. |
| Graphics Lines | **Alt-F9**, **2** | Horizontal and vertical; position, length, width, grey shading, **6** Line Style, **7** Color, **8** Spacing, and line styles of your own. |
| Borders | **Alt-F9**, **3**: 1 Paragraph, 2 Page, 3 Column | Border styles, fill styles (shades, patterns, gradients) and Customize: each side its own line, spacing, round corners, shadow. A column border has one line style and a grey fill, without Customize. |
| Line Draw | **Ctrl-F3**, **5** | |

### Window and Help

| In 6.2 | Here | Differences |
|---|---|---|
| Switch, Switch to | **Shift-F3**; **F3** (**Home**, **Shift-F3** with the original keyboard) | Nine documents. |
| Minimize, Frame, Maximize, Tile, Cascade | **Ctrl-F3**, **1**; **Window** menu | As in 6.2. The places of the frames are not kept between sessions. |
| Next, Previous | **Ctrl-F3**, **1**, **6**, **7**; **Window** menu | |
| Move, Size | **Ctrl-F3**, **1**, **9**, **S**; **Window** menu; or the mouse | Arrow keys, then Enter. |
| Help: Contents, Index | **F1** | The Help box of 6.2. Contents has Index, What's New, How Do I, Glossary, Keyboard Template, Keystrokes, Error Messages, Macros and System Information. The Index gives the 6.2 keystrokes. In a menu or box, F1 opens the help for it. See *What works differently*. |
| How Do I | **Help**, **How Do I** | The program's own list of 67 tasks. Choosing one presses the keys of the interface you use. |
| Coaches | **Help**, **Coaches** | Fifteen coaches of the program's own. |
| Tutorial | **Help**, **Tutorial** | Nine of the program's coaches as a course; the lessons done are marked. |
| WP Info | **Help**, **System Information** | The version, the system, the settings folder, the screen, the keyboard, the printer and the dictionaries. No memory figures. |
| Macros Help | **Help**, **Macros** | One page: what the macro language understands here, made from the program's table of commands. The full macro manual of 6.2 is not here; see [WordPerfect 6 Macros](WordPerfect-6-Macros). |

## The Ctrl-letter keys of 6.2

WordPerfect 6.2 gave many Ctrl-letter keys a meaning. 5.1 gave some of the same keys another meaning, so this is a row of Work Like. The preset sets it; alone it is **Shift-F1**, **O** Work Like, **C** Ctrl-Letter Keys, **2**. It does not depend on the interface.

| Key | What it does |
|---|---|
| **Ctrl-B**, **Ctrl-I**, **Ctrl-U** | Bold, Italics, Underline: on and off, or for the Block |
| **Ctrl-N** | Normal: the attributes end at the cursor |
| **Ctrl-X**, **Ctrl-C** | Cut, Copy the Block. Nothing waits for Enter. |
| **Ctrl-V** | Paste what was cut or copied last, here or in another program |
| **Ctrl-W**, **Ctrl-A** | Compose a special character (Ctrl-2 works too) |
| **Ctrl-R** | Repeat: the Repeat Value, then the key to repeat |
| **Ctrl-T** | An outline item becomes body text. Any other paragraph gets a paragraph number. |
| **Ctrl-P** | Insert the page number at the cursor |
| **Ctrl-Y** | The next document that is in use (6.2: the next window) |

Ctrl-Z (Undo), Ctrl-Q and Ctrl-F (QuickMark) and Ctrl-O (Outline Edit) work as in 6.2 with either choice. The menus show these keys beside their items only while they are on. While a coach runs, Ctrl-S, Ctrl-N, Ctrl-E and Ctrl-W belong to the coach.

With the 6.2 keys on, Redo has no key: choose **Edit**, **Redo** on the menu bar.

Not here: Ctrl-D and Ctrl-S (sound), Ctrl-E and Ctrl-K. Ctrl-R is Repeat in the 6.2 interface with either choice.

## Macros

Your macros of WordPerfect 6.0 to 6.2 for DOS work here: the program has the macro language of 6.x.

| You want to | Do this |
|---|---|
| Play a macro | **Alt-F10**, the name. Or **Tools**, **Macro**, **Play**. A macro of 6.x is recognised by its file, whatever Work Like says. |
| Record a macro as commands | With the Work Like preset, **Ctrl-F10** records commands. Alone: **Shift-F1**, **O**, **M**, **2**. |
| Edit a macro | **Home**, **Ctrl-F10**, the name. A command macro opens as text in the macro editor of 6.x. |
| Use your 6.x macro files | Put them in the macros folder (**Shift-F1**, **5** Location of Files, **2**). The program reads the text of the macro that WordPerfect keeps in the file. A macro that exists in compiled form only is read from that form (see [WordPerfect 6 Macros](WordPerfect-6-Macros)). |
| Turn a 5.1 keystroke macro into commands | **Ctrl-F10**, the name of the macro, **4** Convert to commands. |

What you should know:

- **A command macro does not depend on the interface.** `MarginLeft(1.5")` does the same with the 5.1 menus and the 6.2 boxes. A 5.1 keystroke macro that presses menu numbers works only in the interface it was recorded in.
- **A command for something this program does not have stops the macro** with the message `Macro command … is not available`. That holds for the commands of the features in the *Not here* list below.
- The program carries out 1,180 of the 1,392 commands of 6.2 and knows 199 of its 368 system variables. The debugger (`STEP`) is not here; an error message names the line.
- The **Tools**, **Macro** menu has Play, Record and Control, as in 6.2, and also Stop and Edit.

All of it, with the list of commands the program carries out, is in [WordPerfect 6 Macros](WordPerfect-6-Macros). The keystroke macros of 5.1 are in [Macros and Keyboard Layouts](Macros-and-Keyboard-Layouts).

## Keyboards of 6.2

Your keyboard files of 6.2 (`.WPK`) work here. Copy them into the **WPM** folder (the macro folder; the extension may be written in capitals or not), then **Shift-F1**, **4** Keyboard Layout, highlight the file and **1** Select. The message line says which keyboard is now in use, Setup shows its name beside Keyboard Layout, the list marks it with `*`, and it stays selected when the program starts again. A file that cannot be read as a keyboard is named with the reason, and the keyboard in use stays as it was.

What the keys of such a file do:

- Keys that type a character, and the keys that type a text (as in the Equation keyboard), type it.
- Keys bound to a command of 6.2 do the same command here: the function keys, the cursor keys, Ctrl-letter commands such as Bold or Paste, the Alt-letter macros (`ALTx.WPM`).
- Keys bound to a macro of the keyboard play that macro (the macros of 6.x, see [Macros](#macros)). A macro that the file holds only in compiled form is read from that form; if it uses something the program cannot read from it, the key names it.
- With Shift or Ctrl held, a cursor key, Insert, Delete, Enter, Backspace or Esc that the file gives a macro plays the same macro, and so does Space with any of them, as in 6.2: the macro asks which keys were held (in the CUA keyboard Shift with a cursor key selects, Shift-Delete cuts, Shift-Insert pastes, Ctrl-Space types a hard space). A file that names the shifted key itself keeps its own entry.
- Keys bound to a command of 6.2 that has no key of its own here (Line Draw, Screen Left and Right, and others) carry out that command as a macro command would; Alt with a digit does nothing, as in 6.2.
- Keys the file leaves alone are those of 6.2: F1 Help, Esc Cancel, F3 Switch To (with the original keyboard of Setup: F1 Cancel, F3 Help, Esc Repeat).
- A key's macro plays at once wherever you are, as in 6.2: in a box, a list or a prompt it works there (in the CUA keyboard Enter confirms the box, Esc cancels it, the cursor keys and Delete edit its fields), also in a box that another key's macro opened (CUA's F3, Save As) and while a macro waits in a pause. It never waits until a box is closed. A command of such a macro that would change the text or move its cursor behind an open box does nothing there (or presses the key that does the same in the box); with the pull-down menus open it closes them first, as 6.2 does. Commands that go to, open, make or close a document (`SwitchDoc`, `WindowNext`, `FileNew`, `FileOpen`, `Close`…) do nothing while a box, a list or Table Edit is open. A key's macro that ends well lets a macro waiting in a pause wait on; one that stops on a search that finds nothing (CUA's Shift-F2 with nothing to find) ends the waiting macro too, as in 6.2.
- A macro waiting in a pause is ended by the Cancel key, also when the keyboard puts a macro on Esc. While a 5.1 macro runs, the keys the keyboard gives a macro reach it with their usual meaning.

When the file binds keys to commands this program does not have, Select names those keys with the command's name; pressed on the editing screen (also in a footnote, header or other text edited on a screen of its own), such a key says so on the message line (`ERROR: Alt-Q: the command … of the keyboard is not available in this program`) and does nothing else, except the keys of Exit, Cancel and Help (F7, Esc or F1, F3 or F1, as the Alternate keyboard setting has them): they say so and still do what they usually do, so a footnote or header can always be left; in a box, a list or a menu, and while a macro waits for a key (`PAUSE`, `{PAUSE}`), it keeps its usual action there (F1 still cancels the macro). In Help such a key says that the keyboard gives it no action, and so does the list of the keys in Help. Where the file gives one key in two places (the keypad and the grey cursor keys) and only one of them has an action, the key has that action. A key bound to Alt with a digit says that it does nothing on the editing screen (as in 6.2, where it does nothing), a key whose macro or text is missing from the file says that, and a key whose macro is kept only in compiled form that cannot be read says why when pressed.

The keyboards that come with 6.2 (CUA, Macros, Macro Editor, Equation) were played key by key here and in 6.2 from the same text, with the same result: in the CUA keyboard Ctrl-J, Ctrl-R, Ctrl-L and Ctrl-F (justification), Shift-F7, F7, Ctrl-F7 and Alt-F7 (center, indent, hanging indent, flush right), Enter, Ctrl-Left and Ctrl-Right, End, Ctrl-End, Insert, F8 with the arrows and Del (Del deletes the block); in the Macro Editor keyboard Alt-C (comment on and off), Alt-I (the Variable Incrementor box) and Alt-K (the number of a key); in the Macros keyboard Alt-S (Spaces to Tabs). A key macro that waits for a key with `CHAR` gets the next key itself, even when the keyboard binds that key to a macro or a command too, with the number 6.2 gives it (measured key by key: Ctrl-B -8155, Shift-F8 -8141, Alt-F -543, F3 -7832, Ctrl-Enter -8097; a key the keyboard gives a command, such as CUA's Ctrl-G, the number of that command, -6791), and `PRESSKEY` of that number does what the key does: CUA's Home followed by Ctrl-G opens Go To, by Ctrl-B turns on bold, by Shift-F8 opens Format. Not the same: the CUA keyboard's Home and Ctrl-Home followed by a key that is not Home (6.2 leaves out the following key in some cases this program carries out).

**Edit, Copy, Rename, Delete and Map** work on keyboards of 6.2 too. Edit lists the keys the file changes, with what they do: a character or a text, the name of a command of 6.2 (for example `GoToDlg`), or `MACRO` with the macro's description. In the 6.2 interface Edit Keyboard and its boxes Create Key and Edit Key are those of 6.2: a key types a **Text**, gives a **Command** of 6.2 chosen from the list Keyboard Commands, or plays a **Macro** that **Edit/Create Macro** opens in the macro editor of 6.x macros (F7 puts it back into the key), **Retrieve Macro** takes from a macro file, and **Save Macro** writes to one. A keyboard created in the 6.2 interface is a keyboard of WordPerfect 6. A key that does more than type a text becomes a small macro of 6.x. When you leave Edit with OK, the file is written again **as a keyboard of WordPerfect 6** that WordPerfect 6.2 can read; the macros of the keyboard are kept byte for byte. What the file holds that this program does not show (its other key tables, button bar and other parts, the keys you did not change) stays as it was. The new file is written beside the old one and only then put in its place. The first time a keyboard of 6.2 is saved, the file as it was is kept beside it as `NAME.WPK.original` (rename it to `NAME.WPK` to get it back); the message line says whether a copy was kept. A key whose action cannot be held by a keyboard of 6.x, or a text with characters a keyboard of 6.x cannot hold, is named, and nothing is written.

## Merge

The merge of 6.x is here: form files and data files, data files as text or as a table, named fields, `FIELD(name)`, the merge commands, and the Run Merge box with its options.

| In 6.2 | Here |
|---|---|
| Shift-F9: Form, Data [Text], Data [Table] | **Shift-F9**: the same three choices the first time; after that the merge codes of the kind of file you chose |
| Ctrl-F9, 1 Merge: the Run Merge box | **Ctrl-F9**, **1**: Form File, Data File, Output, Repeat Merge for Each Data Record, Display of Merge Codes, Blank Fields in Data File, Page Break Between Merged Records, Data Record Selection, Envelopes, Default Settings |
| Merge codes shown as `FIELD(1)` | With the Work Like preset. Alone: **Shift-F1**, **O**, **G**, **2**. |
| Your form and data files of 6.x | Open them as they are. The merge codes are read from `.wpd` files and written to them. |

A merge file of 5.1 works as well, and so does a CSV or Excel file as the data file. The few differences from 6.2 are in the Limits lines of [Merge and Sort](Merge-and-Sort): there is no field list on F5 at the Field prompt, at a keyboard stop you type on the bottom line, and there is one Display of Merge Codes setting, not two.

## Not here

So that you do not search for them. This list was made again for version 2.0 by going through the menus, the boxes and the Help index of WordPerfect 6.2 for DOS one by one and trying each in the program. A feature that is not named here and not under [What has no meaning on a modern system](#what-has-no-meaning-on-a-modern-system) is here; the page for it states its limits.

**Not here at all**

- **Grammatik.** In its place there is an optional connection to the free program LanguageTool (**Ctrl-F2**, **G**).
- **Fax**: Fax Services, the phonebook, cover sheets, the fax log.
- **Sound Clips**, with their keys Ctrl-D and Ctrl-S.
- **Mail**: sending the document as a message from the Shell.
- **The clip art, the templates, the keyboards, the coaches and the help texts that came with 6.2.** They belong to their maker. The program has its own pictures, templates, coaches and help.
- **The conversion filters of 6.2** for DisplayWrite and IBM DCA, MultiMate, Navy DIF, OfficeWriter, Professional Write, Sprint, Volkswriter, WordStar 2000 and WordPerfect Works. For the other word processors of that time the program has its own readers; see [Files and Formats](Files-and-Formats).

**Here, but without these parts**

*File*

| Feature | Not here |
|---|---|
| Open | A list of formats to choose from. The format is recognised by itself. |
| Password | The choice between enhanced and original passwords. A `.wpd` file is written without a password. |
| Summary | Choosing which fields a summary has, and their order. |
| Compare Documents | The choice of comparing by word, phrase, sentence or paragraph. |
| File Manager | The speedup file for descriptive names; a list of drives in the Directory Tree (the drive is typed). |
| QuickFinder | The creation and revision dates among the summary fields of the search box (File Date Range instead); Directory Tree and QuickList buttons in the box QuickFinder Index Files, File List and QuickList in the box Create Index Definition, Previous and Next there. Indexes made by WordPerfect cannot be used; the program makes its own. |
| Print | The Print Setup box (**Shift-F1** in Print) and a Print Color choice in the Print box. Rush Job (see below). |
| Print Preview | Editing its Button Bar. An area is marked with two clicks, not by dragging. |
| Save | Fast Save is a check box that is remembered and changes nothing. |
| Go to Shell | The numbered clipboards of the Shell: there is the one clipboard of your system. |

*Edit*

| Feature | Not here |
|---|---|
| Search, Codes (F5) | The list has the codes of this program, named as its Reveal Codes names them (`BOLD`, `bold`), not 6.2's longer list (`Bold On`, `Bold Off`, the merge commands…). |
| QuickMenu | QuickMenus in other places than the text and a Block: in the margins, on graphics boxes and lines, in headers and footers, on the bars. |

*View and Setup*

| Feature | Not here |
|---|---|
| Graphics Mode, Page Mode | Screen types and colour schemes of their own. They show the page black on white. In Page Mode, comments and the spelling underline are not shown. |
| Zoom | The choices Margin Width and Full Page. A percentage, and page width, are there. |
| Button Bar | Pictures on the buttons (text only); a button that opens another bar; Paste Button; button bar files (`.WPB`) of WordPerfect. |
| Ribbon | Drop-down lists (a click opens the menu instead) and the Zoom field. |
| Framed windows | The cursor position inside the frame (it stays on the status line). The places of the frames are not kept for the next start. |
| Environment | Allow Undo (Undo is always on, with many steps), Format Document for Default Printer on Open, WordPerfect 5.1 Cursor Movement. |
| Location of Files | Printer files and graphics files. |
| Color Printing Palette | Colours in CMYK. RGB and HLS are there. |

*Layout*

| Feature | Not here |
|---|---|
| Margins | Paragraph margins for a Block only. |
| Character | The Special Codes box. Hard spaces, hyphens and the like are typed with their keys. |
| Page Numbering | The Number Codes list (the names are typed: `[chpt #]`); a font or a colour for the page number. |
| Labels | Loading other label files. The list of sheets is built in, and you add your own definitions. Name badge and diskette sheets. |
| Paper Location | Choosing the bin from the program: the number is kept, the tray is set in the printer's own dialog. |
| Envelope | Envelope sizes other than those of this program (the printer's own envelope definitions); Undelete from inside an address frame (Esc there does nothing: what is typed stays). |
| Drop Cap | Adjust Paragraph Text Down, Shift Text, the descender and diacritic boxes, a border, fill or colour of its own. |
| Counters | Cross-references to counters. |
| Columns | Line Spacing Between Rows of parallel columns; custom widths marked as fixed. |
| Column borders | A separate line style for each line; Customize. |
| Styles | The (Auto) types. Based On is a choice of Edit Style, not a code in the contents. Style libraries (`.STY`) of WordPerfect were not tried. |
| QuickFormat | Headings that stay linked and update together. |

*Tools*

| Feature | Not here |
|---|---|
| Speller, Thesaurus | The dictionaries and the thesaurus of WordPerfect. The words come from Hunspell dictionaries and LibreOffice thesaurus files. |
| Document Information | Sentences, average word length, words per sentence, the approximate size of the document. Words, characters, lines, pages and more are there. |
| Macros | The debugger (`STEP`); commands for the features on this list; in macros that exist in compiled form only, `FOREACH` and the few instructions the program cannot read from that form (the macro then names what it cannot read). |
| Keyboards | Keys bound to a command this program does not have say so when pressed on the editing screen. A keyboard of 6.2 edited here is written again as one of 6.2; the first original is kept as `NAME.WPK.original` (see [Keyboards of 6.2](#keyboards-of-62)). |
| Outline | The outline style Legal 2; outline styles in libraries. The definition screen is that of 5.1. |
| Cross-Reference | References to counters and to captions. |
| Hypertext | Edit Hypertext Style: the look of a link is fixed. |
| Spreadsheet | Files of PlanPerfect, of Quattro Pro 7 and later, and Excel files protected with a password. |
| Sort | Allow Undo: a sort can always be undone. |

*Font*

| Feature | Not here |
|---|---|
| Font Setup | Everything about printer fonts (see below). |

*Table*

| Feature | Not here |
|---|---|
| Table Edit boxes | Column Margins of a single column (dim in Column Format). Graphics Mode in Fill Style and Color (dim, and not a Tab stop). In the Fill Styles box the Personal and Shared libraries, Copy, Save, Retrieve and Options are dim, and there is no Button Fill. In Color Selection the palette has eight colours; the shade is kept as the colour it makes. |
| Joined cells | Text of a cell joined downwards does not flow into the rows below; the first row grows. |
| Header rows | Repeating inside text columns. |
| Lines and fills | Colours on the text screen. Corners, shadow and spacing of a border style for the whole table. |

*Graphics*

| Feature | Not here |
|---|---|
| Graphics boxes | A box placed between the columns (the setting is kept, the box stands between the margins); a box told to stay clear of other boxes or to overlap them; the offset of a caption in per cent. |
| Image Editor | The full-screen editor of 6.2: here it is the one-line editor, with move, scale, rotate, mirror, invert, black and white, brightness, contrast and fill. No B/W threshold and no colour adjustment. |
| Box styles | Changing the built-in styles; libraries of box styles. |
| Line, border and fill styles | Personal and shared libraries: styles of your own belong to the document. A line style has one stroke. |
| Equation Editor | Its menus (retrieve and save an equation as a file or a picture, font and colour, zoom, its button bar) and the Equation keyboard. |
| Pictures | Macintosh PICT, Lotus PIC and Micrografx Designer files. Of an EPS picture the preview is shown and printed; its PostScript is not run. |
| Mouse | Dragging a page box to another page; a QuickMenu on a box. |

*Window and Help*

| Feature | Not here |
|---|---|
| Help | The macro manual of 6.2 (Help, Macros has one page about the language here). The pages are written around the 5.1 menus; see [What works differently](#what-works-differently). |
| WP Info | Memory figures. |

## What has no meaning on a modern system

Some things of 6.2 served the computers of its time. Your system does that work now, so the program has no setting for them.

- **Mouse type, port, acceleration and left-handed mouse.** The mouse is that of your system and is set there. The Mouse box lists them and says so. The double-click interval is the one mouse setting the program keeps (**Shift-F1**, **1**).
- **DOS screen drivers and screen types.** 6.2 chose a driver and a screen type (80x25, 80x43, a VGA graphics mode). Here the screen is a window of your system: its size and font are set with Zoom and the zoom keys, and Text Screen Type only sets the number of lines. Monochrome display attributes are not needed either.
- **The key repeat rate.** Your system repeats a held key. Cursor Speed here sets how many steps each repeat counts for (**Shift-F1**, **3**).
- **Printer files (`.PRS`, `.ALL`), ports, baud rates, sheet feeders and cartridges; printing to a printer file; network banners and form numbers.** The printers are those of your system, with its drivers. Output bins, trays and the offset jogger are set in the printer's own dialog: **Shift-F7**, **O** Output Options, Printer Properties.
- **Initialize Printer.** It sent soft fonts to the printer. Your system sends the fonts with every print job. The choice is there and says so.
- **Printer fonts, built-in fonts, soft fonts, the font installer, font mapping tables and automatic font changes.** The fonts are those of your system. For bold and italic text the system picks the bold and italic faces of the font family. What stays is in Font Setup: the initial font, the size ratios and which fonts the lists show.
- **Rush Job.** Control Printer shows the print queue of your system, and you can cancel, stop and release jobs there. The order of the queue is the system's.
- **Memory**: expanded memory, virtual files, the speedup file of the File Manager.
- **Startup options** of `WP.EXE`. The program has a few of its own; see [Building from Source](Building-from-Source).

## What works differently

- **Text In/Out of 5.1 has no key in the 6.2 interface** (Ctrl-F5 is Outline there, as in 6.2). Its choices are elsewhere, as in 6.2: Save As and the formats on **F10**, Password on **F8** in the box Save Document (**F10**), Comment on **Ctrl-F7**, Spreadsheet on **Alt-F7**, Document Information on **Alt-F1**, **4**, Revisions on **File**, **Compare Documents**.
- **Documents are Word files** unless you say otherwise. To work in WordPerfect 6 format all the time, set **Shift-F1**, **3**, **X**, **2** Default Save Format to WordPerfect 6 (.wpd). Keep in mind that a `.wpd` file cannot hold everything the program can do, and that only Word documents are saved automatically every few minutes.
- **Undo** is not one step but many. Redo is on the Edit menu.
- **Save** (Ctrl-F12) writes a document that has a name at once; it asks first only when the file was changed by another program, or when its format cannot hold everything. A document without a name gets the box Save Document, as with **F10** (Save As).
- **Revisions** (every saved version of a document, kept by the program) are under **File**, **Compare Documents**.
- **In the Print box, O is Output Options.** Booklet printing is choice **7** of Multiple Pages.
- **Table Edit** is **Alt-F11** (or **Alt-F7**, **2**, **2**); outside a table Alt-F11 asks for the table to edit, as Table, Edit does. **Alt-F7** in a table opens the Columns/Tables box, as in 6.2.
- **A number of screens look as in 5.1** in both interfaces, among them the definition screens of Mark Text and Math and the editor for keystroke macros. They are listed at the end of [The 6.2 Interface](The-6.2-Interface#what-stays-as-in-51).
- **Help is written around 5.1.** The Help box looks like that of 6.2, and the Index gives the 6.2 keystrokes. But the text of the pages describes the 5.1 menus and their numbers, and F1 in a box opens the page of the key or feature of that box, not a page about the box itself. How Do I and the Coaches name and press the keys of the interface you use.
- **The Coaches are the program's own.** They are not the coaches of 6.2, and there are fewer.
- **Formulas read from a `.wpd` file** get parentheses where needed, so that they give the same result with either formula order.
- **Equations** are drawn by the program's own engine. Sizes and spacing differ a little from 6.2, so an equation can come out slightly wider or taller.
- **Printing** goes through the printers of your system, with the fonts of your system. Line and page ends can fall in other places than in WordPerfect with its printer fonts.
- **Extra things** that 6.2 did not have are in both interfaces: revisions of every saved version, crash recovery, track changes exchanged with Word, PDF, spell check as you type. See [Two Interfaces, One Program](Two-Interfaces-One-Program#what-is-neither-51-nor-62).

## Your WordPerfect 6 files

**Opening.** Files of WordPerfect 6.0, 6.1 and 6.2 (and of the later versions for Windows) open with Shift-F10 or from the File Manager.

| | |
|---|---|
| **What comes in** | The text and its line format with paragraph margins, first line indent and paragraph spacing. The page format with the 6.x numbering methods, secondary page, chapter and volume numbers, Center Pages, subdivide, double-sided printing and delay codes. Headers, footers and watermarks; footnotes, endnotes and comments. Text columns with their borders. Paragraph and page borders with the line style and colour of each side. Drop caps with their options. Bookmarks and hypertext. Counters, the file name code, bar codes. Merge codes and the kind of merge file. The summary, the redline method, the initial font and the initial codes. Graphics boxes with position, size, text flow, caption options, the text of equations and their pictures; graphics lines with style and colour. Tables with column widths, row heights, attributes, lines, number types, locked cells, formulas and names; floating cells. Style names and outline numbers. |
| **What does not come in** | The border, fill and user box style of a single graphics box. Border spacing and round corners; fill patterns and gradients. Cell margins of tables, the colours of single cell lines and fills (a fill comes in as grey), names of cells and blocks. Hypertext links that run a macro. Labels, block protect, kerning, word and letter spacing, the underlining of spaces and tabs. The contents of styles: the codes a style gives stand in the text itself, so the document looks as it did. |

Not tested: files of WordPerfect 6 that are protected with a password, and files saved by WordPerfect for Windows beyond a few samples.

**Saving.** F10 keeps a document that came from a `.wpd` file in that format. For any other document, type a name ending in `.wpd`, or use **F10** Save As and choose WordPerfect 6 in the Format list. The files were checked by opening them in WordPerfect 6.2 for DOS itself.

| | |
|---|---|
| **Kept** | Everything in "What comes in" above, including merge codes, counters, bar codes, drop cap options and the redline method. |
| **Written as something else** | Styles and paragraph numbers as the codes and text they stand for. Tracked changes as redline and strikeout. Formulas with parentheses added, so that they give the same result. Colours and styles of single cell lines and fills as the nearest line and a grey shade; fill patterns, gradients and colours of borders as grey. A picture as its box with the file name. A box style of your own as a box of its kind. Labels as the paper size only. A date format as Month Day, Year. A cross-reference as its text. |
| **Not kept** | The password (the file is not protected). Mark Text codes: tables of contents, lists and the index marks. Math columns. Spreadsheet links (the text stays). Names of table cells. Box options, new box numbers, the border and fill of a single box. Brightness, contrast and fill of pictures. Round corners and spacing of borders. Note options and endnote placement. Word and letter spacing, kerning. Print colour. Block protect. Printer commands. Merge commands that 6.x does not have. |

When a file cannot keep something, the Replace question and the status line name it. The exact lists, also for WordPerfect 5.1 files, are in [Files and Formats](Files-and-Formats). Keep a Word copy of anything that uses the program's own features.

**What else you can bring along**

| From WordPerfect 6 | Here |
|---|---|
| Macros (`.WPM`) of 6.0 to 6.2 for DOS | Played, edited and recorded. See [Macros](#macros). |
| Form files and data files | Read and written with their merge codes. See [Merge](#merge). |
| Pictures (`.WPG`) | Used in graphics boxes. |
| Style libraries (`.STY`) | The program keeps style libraries of its own; those of WordPerfect were not tried. |
| Button bars (`.WPB`), printer files (`.PRS`), QuickFinder indexes, label files, the setup file | Cannot be used. (Keyboards, `.WPK` of 6.x, can: see [Keyboards of 6.2](#keyboards-of-62).) |
