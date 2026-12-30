# What Is New in Version 2

Version 2.0 is the largest step since the first release. This page lists what was added or changed since version 1.7, ordered by what you do with the program, with a link to the page that explains each thing.

In one paragraph: the last gaps against WordPerfect 5.1 were closed. Nearly everything that WordPerfect 6.2 for DOS had was added. The menus can be shown as the dialog boxes of 6.2 instead of the menus of 5.1. Where 5.1 and 6.2 do the same thing in two ways, one screen, **Work Like**, lets you choose. You can write on the real page (Page Mode). WordPerfect 5.1 and 6 files are read and written, and so are their macros and merge files. PDF files and printing work on Windows, Linux and macOS.

| If you are | Read |
|---|---|
| A WordPerfect 5.1 user who wants the program to stay as it is | The next section. It tells you exactly what looks different, and how to hide it. |
| A WordPerfect 6 user | [For WordPerfect 6 Users](For-WordPerfect-6-Users) |
| Curious how the two fit together | [Two Interfaces, One Program](Two-Interfaces-One-Program) |

Unless a line says otherwise, the keys on this page are those of the 5.1 interface. The 6.2 keys are on the page that is linked, and all together in [The 6.2 Interface](The-6.2-Interface).

## New in 2.0.14

Eight new reports, three follow-ups and the posts on the forum: long documents stay quick while you type, the text screen shows tables, graphics boxes and comments as WordPerfect 5.1 does, Reveal Codes keeps its menus above the bar and stays open across Exit, fully justified text ends its lines where 5.1 ends them, Word files keep their indents, sections and line spacing, and the program has a start screen and, if you say Yes, a notice when a new version is out.

**Things to know before you update**

- **Fully justified text ends its lines as WordPerfect 5.1 does** (measured with three printers). A line takes one more word only when that word begins before the right margin and ends within the hyphenation zone behind it (4 % of the line: two characters at 10 pitch on a 6.5" line). Earlier versions squeezed more words in. Documents that looked crowded gain lines, so page breaks can move; indented paragraphs and entries of a table of contents can break one word earlier. In a proportional font the lines are no longer crowded but still do not break where 5.1 breaks them, because 5.1 sets a wider space between words.
- **A justification code holds for every line of its paragraph on paper** (it held for the first line only), and a justification code placed behind text starts a new line, as in 5.1. A soft hyphen ends a line only if the hyphen itself fits. Hard spaces are no longer stretched.
- **Center and Right justification are placed by the printed width** (measured): every right-justified line ends at the right margin, every centred one has its middle in the middle, in every pitch and font. Before, only 10-pitch text was right; larger type could print past the paper.
- **A paragraph indented from both sides with Shift-F4 is narrow on its first line too,** as 5.1 prints it; up to 2.0.13 the first line ran to the right margin, so such paragraphs may break differently.
- **A short fully justified line** is spread as 5.1 spreads it: more between the words, less between the letters.
- **Footnotes and endnotes stay single spaced** when a line spacing is set in the Initial Codes of a document, as 5.1 prints them. Notes of Word documents keep the spacing they had.
- **Generate again before printing.** Generated tables show roman page numbers as roman, and numbers behind dot leaders stand in three columns, as 5.1 sets them.
- **Tables:** codes that stand alone in front of a table (margins, a font) no longer add an empty line above it; empty lines at the end of a cell are kept; tab stops in a cell count from the cell; a first row of several lines that does not fit at the foot of a page moves to the next page whole. Rows and the text below a table can stand a line higher or lower than before.
- **Graphics boxes of WordPerfect 5.1** (in a 5.1 file, or made in the 5.1 interface) are placed as 5.1 places them: text also runs on the left of a box, a box stands in the column of its code, two boxes of one paragraph stand side by side. Boxes of other documents stay where 2.0.13 put them.
- **Table Edit, Format** (Alt-F7 in a table, 2) has the menus of 5.1 in 5.1's order. Keys learned or recorded for the earlier menus change: right-justifying a cell is 2, 1, 3, 3.
- **In the 5.1 interface ← and → take one key press for each attribute code** such as `[BOLD]`, as in the real 5.1, also with Reveal Codes closed. A macro recorded in 2.0.13 or before that moves through bold or underlined text with the arrow keys can stop a few characters earlier. Other codes are still passed together with their character.
- **Turning off one attribute leaves the others on,** as in 5.1 and 6.2: Bold, a, Underline, b, Bold, c gives an underlined c. Before, the underline ended too.
- **A block takes its attributes along as whole pairs** (measured): a moved, copied or undeleted piece of bold text is bold where it arrives, and the text around it stays as it was; plain text put into bold text becomes bold. Sort and a moved outline family keep the attributes of every letter too (sorting lines with bold running across them could turn the rest of the document bold). Bold on a block that is partly bold makes all of it bold. Pairs of style, column and outline codes are not completed in this way.
- **6.2 interface:** Delete and Backspace beside attribute codes delete the character and ask nothing, as in 6.2; the cursor rests in front of the codes after End, Up and Down as after the arrows.
- **List Files with marked files** asks first (`Copy marked files? No (Yes)`, likewise for Move, Delete and Print), as 5.1 does. A macro made in 2.0.13 or before that copies, moves, deletes or prints marked files needs a Y in front of the destination.
- **Reveal Codes stays open after Exit** (F7) when you go on working, as in 5.1 and 6.2. It is closed when the program starts.
- **Word files open longer.** Line spacing and the space after a paragraph are now read from a Word file and its styles; a standard document of Word 2016 has 1.08 lines and 8 points after each paragraph. Page counts come closer to Word's. Line spacing is read from RTF files too.
- **The first start asks one question:** `Show notices of new versions?` The answer is No unless you choose Yes. It is kept and can be changed in Setup, Environment. With Yes, the program asks the project's releases page on GitHub at most once a day, when it starts, which version is the latest; nothing about you, your computer or your documents is sent, and nothing is downloaded. A newer version is named on the status line of an empty document ([Setup](Setup#checking-for-a-new-version)). A start with a macro on the command line asks nothing, so whoever always starts with a macro sets it in Setup, Environment.
- **Colours:** "Classic blue" now has the factory colours of 5.1 for every attribute. "Standard colours" and "Black & White" are as they were, except that Redline is bold in Black & White, as on a monochrome 5.1.
- **Going back to 2.0.13** with files saved by 2.0.14: a file in the program's own format opens, without bold and underline in comments, Number Form, the settings of 5.1 boxes, the Legal 2 outline and an unlimited justification limit. In a 5.1 file a text box with a fixed height shrinks to the height of its text, a box with automatic width opens 3.25" wide, and a cell that ends with empty lines has one fewer.

**Both interfaces**

- **Long documents.** After a typed character the layout starts again at the edit, not at the top of the document. In a document of 480 pages a typed character takes about 10 to 20 milliseconds, also with Widow/Orphan Protection on (it took about half a second); the first key after an edit, PgUp and PgDn answer at once. Documents of up to about ten pages are laid out whole, as before. Still slow in a very long document: Undo and deleting a block with codes in it (about a quarter of a second at 480 pages), and Page Mode after each edit.
- **Compare Documents** has no size limit.
- **Tables on the text screen as 5.1** (measured): joined cells, the height of rows, the lines of the table; **Enter in a cell** starts a new line in the cell. Rows under a joined cell break across pages; deleting or inserting rows and columns under a joined cell changes its size as 5.1 does. Very large tables are laid out quickly. Still different: 5.1 moves every row that does not fit to the next page whole; this program does so for the first row and splits later ones ([Tables, Columns and Math](Tables-Columns-and-Math)).
- **Graphics boxes on the text screen as 5.1:** the outline with its number, text beside it. 5.1's questions for the pages to skip and for the columns of a box are there ([Graphics](Graphics)).
- **Newspaper columns with Block Protect, Conditional End of Page or Widow/Orphan Protection behind them:** the second column could be set far to the right, off the paper. Put right.
- **Justification:** the limits of Word Spacing Justification Limits count, with Unlimited; Word and Letter Spacing are kept in 5.1 files ([Formatting](Formatting)).
- **Cross-references** to paragraph numbers and to graphics boxes; generated tables carry the codes 5.1 writes, and "last level in wrapped format" is kept in a 5.1 file. Generate is one step for Undo ([Mark Text](Mark-Text)).
- **Number Form** (Font, Ctrl-F8, 6 Other, 5): lining or old style figures, proportional or tabular, where the font has them. *Not in 5.1 or 6.2.*
- **Outline:** the Legal 2 style (1, 1.01, 1.01.01); Hide Family leaves the text that stands directly under the item.
- **Date format** with seconds; date codes go to Word, OpenDocument and RTF files as date fields and come back as codes; 6.x files keep the format.
- **Paste at file prompts:** Ctrl-V and Shift-Ins put the first line of the clipboard into a prompt for a file or directory name (List Files, Save, Retrieve, Location of Files, the file boxes of 6.2); quotes around a path are left out. Compose there is Ctrl-2, as in 5.1.
- **The backslash** shows as a backslash when the screen font chosen has a yen or won sign in its place (some Japanese and Korean fonts): the built-in font's is used.
- **Start screen:** the name of the program, its version and its address, for 2 seconds; Enter, Space, Esc or a click end it at once, and what you type is not lost. Setup, Environment sets the seconds; 0 shows none. Not shown when a macro is started from the command line.
- **Repeat** (Esc) counts as 5.1 does (a count above 65,535 starts again from 0), shows how many are left during a long repetition and stops at Cancel; the mouse waits meanwhile.
- **Redo** after Undo, a cursor movement and typing could spoil the text. Put right.
- **Still different from 5.1 in print:** a hard hyphen at the end of a line, and a line with a decimal or other aligned tab, can stand a little past the right margin; a table row after the first is split at a page break.
- **A damaged file cannot stop the program:** it says `ERROR: File cannot be read` and the document on the screen stays. Word, OpenDocument and RTF files with absurd numbers of columns or cells no longer use up the memory.

**Files**

- **Word (.docx), read:** fonts of the theme, styles, sections, paragraph indents (an indent that ends at a tab stop becomes an Indent code, another one a margin change), hanging indents, line spacing, space after a paragraph, date fields. **Written:** page numbering, forced odd and even pages and headers that change become sections; a first-page header with its own text; bold and other attributes no longer spread to the text behind a table; tables behind changed margins stand where they should; a decimal tab in a cell; Line Height. A margin change that Word would read as an indent is marked with a hidden bookmark, so it comes back as it was. What is new here was checked with LibreOffice, not in Microsoft Word itself.
- **OpenDocument and RTF:** attributes carry through table cells; the page number in a header or footer is a page number field; an RTF header for every page shows on every page. These two formats carry one set of headers and one page numbering: saving says what is left out (headers that change, page numbers set in the text, Force, Suppress, Center Page).
- **WordPerfect 6.x files, read:** a footnote inside text that 6.2 keeps for its Undo no longer takes the rest of the document with it.
- **WordPerfect 5.1 files, written:** when a document has headers, footers, notes or box texts, its initial margins, justification, line spacing and tabs are written as Initial Codes, because 5.1 takes them from there for such texts; before, text in a box, a header or a note could come back fully justified. Initial Codes you set yourself come first. Boxes of 5.1 keep automatic width and height. Saving a document with boxes of 5.1 as a 6.x file says so when a box or the text beside it would move.
- **Word files with tracked changes of formatting:** the old formatting kept in the change is no longer taken for the present one.

**5.1 interface**

- **Comments as 5.1:** the comment screen of 5.1 (`Document Comment`, `Press Exit when done`), the box across the whole width where its code stands, Bold (F6) and Underline (F8) inside a comment, shown in the box, kept in 5.1, 6.x, Word and OpenDocument files and brought back as codes by Convert to Text. Keys that do nothing on 5.1's comment screen do nothing here; Help opens, and a macro runs there. Still different: Center inside a comment is not kept.
- **Reveal Codes** (measured again): menus, questions and messages appear above the bar, in place of the status line, and the bottom line reads `Press Reveal Codes to restore screen`. Screens that need all the room cover it, and it comes back. With two windows (Ctrl-F3, 1) each has its own status line with its menus and questions; the arrows change the size at the prompt ([Reveal Codes](Reveal-Codes)).
- **The status line is bold** where 5.1's is; in a table it shows `Cell A1` in front of `Doc 1`; a header or footer shows only Ln and Pos.
- **At the Search prompt** the keys that give a menu in 5.1 give it here, to choose a code to search for. With the additional features hidden, a name typed in brackets is searched as text.
- **Two blanks behind the colon** of the titles of editing screens (`Footnote:  Press Exit when done`), as 5.1.

**6.2 interface**

- **Parameter Entry** for merge codes, with **List Field Names** (F5) for FIELD, which takes the names from a data file.
- **Reveal Codes** is kept for each document, and what is switched inside a footnote holds for the document after F7.
- **Go To in Table Edit** has the box of 6.2.
- **Macros:** `SubstructureCancel` leaves a new comment, note or header uncreated and an existing one as it was; `BlockOn(DocMode!)` blocks the whole text and `BlockOn(PageMode!)` the page; `AttributeNormal` ends the innermost attribute first. The shipped macro that converts footnotes to endnotes keeps the text of each note. Nothing is saved or printed from inside a comment.

## New in 2.0.13

Ten new reports, two follow-ups and four points from the forum: lines of a proportional font stand as far apart as in WordPerfect, Table Edit works on cells as 5.1 and 6.2 do, tables and page numbering go to Word properly, line spacing shows on the text screen, the 5.1 menus are bold where 5.1 is, small capitals are set by their own width and can be the font's true ones, and the 6.2 interface has its Exit, Outline, Merge Codes and Date Formats boxes.

**Things to know before you update**

- **Page breaks move in documents set in a proportional font.** With Line Height on Auto, WordPerfect 5.1 and 6.2 give a proportional font its point size and 2 points more (9 point type on 11 point lines, 12 on 14); a typewriter font gets its point size only (measured on both programs with two PostScript printers). This program gave every font its point size only, so its pages held more lines than WordPerfect's: a page of 12 point text held 54 lines and now holds 46, as in WordPerfect. Documents in Courier New and lines with a Fixed line height are unchanged. Line Height, Fixed offers the Auto value at the cursor.
- **Text in small capitals is a little wider,** and so is a character that the font does not have and another font supplies: each now has the width of what is printed. A line with them can break at another word.
- **Cells of tables:** centred and right-aligned text is placed by its printed width, and the last column leaves room for the table's right line, as 5.1 does (measured). A long word in the last column can wrap one character earlier.
- **A file that is read-only is not written over.** Saving over one says `ERROR: File creation error — the file is read-only`, as 5.1 and 6.2 refuse; before, answering Yes to Replace wrote over it and took the read-only mark away. The name is asked for again: save under another name. A subdocument that cannot be saved stays expanded when a master document is condensed.
- **Paste takes what was copied last.** Edit, Paste (both interfaces), Ctrl-V (6.2 keys) and the macro command `Paste` take the text of the Windows clipboard when another program copied something after the last block was cut or copied here; otherwise the block, with its codes. Retrieving a block the 5.1 way (Ctrl-F4, 4, 1; Shift-F10, Enter) always takes the block.
- **Macros recorded in the 6.2 interface of this program** that press these keys have to be recorded again: Ctrl-F5 and a number (now the numbers of the Outline box of 6.2: 1 Begin New Outline, 2 Insert Outline Level, 3 Outline Style, 4 Set Paragraph Number, 5 End Outline; Shift-F5, O or 4 and a number still open the old line); Shift-F5, 3 and a typed pattern (the characters now choose one of the twelve formats; press E first to type a pattern); F7 and answers on a changed document that has a name (Yes saves at once); Shift-F9 in a table data file, C (now deletes a column as in 6.2; Create a Table is N).

**Both interfaces**

- **Automatic line height as WordPerfect** (see above). It counts on the screen's `Ln`, in View Document, Page Mode, print and PDF, in notes, headers, tables and columns ([Formatting](Formatting)).
- **A font that is not installed** keeps its name: Reveal Codes and the Base Font list show it (marked `*`), and the file saved again names it. Its stand-in is chosen by the kind of font: Courier New for a typewriter font, Arial for a sans serif one, Times New Roman otherwise. 5.1, RTF and Word files say what kind a font is; otherwise the name decides (Prestige, Elite, Pica, Courier, Letter Gothic, Line Printer, Orator, OCR, a name with cpi or pitch). A typewriter font of a 5.1 printer gets the size that has its pitch (12 to the inch is 10 point). A WordPerfect 6 document typed without choosing a font opens in the font its printer started with; it used to open in Times New Roman 12.
- **Small capitals** (Font, Appearance, Sm Cap) no longer run together: each letter had the width of the small letter and now has the width of the capital that is printed. When the font has true small capitals (Times New Roman, Arial, Cambria, Calibri, Georgia, Palatino Linotype and others), they are used on the screen, in print and in PDF; other fonts get reduced capitals as before.
- **More characters:** Phonetic Extensions and its Supplement, Latin Extended-C, -D and -E and Cyrillic Supplement are in the character tables of both interfaces.
- **Table Edit** (Alt-F7 in a table), measured on 5.1 and 6.2: the cell with the cursor is filled completely; Block marks a rectangle of cells, the cursor's cell included, and stays while a menu is open; Format, Cell and Format, Column reach every marked cell or column; **Join** keeps the text of the cells, a tab between columns and a new line between rows; **Split** asks for Rows or Columns and how many and divides the cell at the cursor only. A click moves to a cell and dragging marks cells; the choices on the screen can be clicked ([Tables, Columns and Math](Tables-Columns-and-Math)).
- **Tables of WordPerfect 5.1 files:** centred and right-aligned cells stand where 5.1 prints them (they could look left-aligned on the screen); no empty line above a table that follows a size code.
- **Saved as Word (.docx):** tables stand between the margins of the document and every cell carries its alignment, font and size; page numbering becomes Word's page number in the header or footer; Suppress on the first page or on a page after a hard page break becomes a different first page; Center Page on such a page a vertically centred section; margins set at the top of the document are the page margins; a header or footer for every page is on even pages too when page numbers alternate ([Footnotes, Endnotes, Headers and Footers](Footnotes-Endnotes-Headers-and-Footers)). Checked against the rules of the format and with LibreOffice, not with Word.
- **Line spacing shows on the text screen** as in 5.1 and 6.2: up to 1.49 the lines stand together, from 1.5 a blank row stands between them, from 2.5 two; also in notes, headers and footers and with Reveal Codes. The print does not change.
- **Subdocuments** show as boxes on the editing screen (`Subdoc:`, and when expanded `Subdoc Start:` and `Subdoc End:`), as in 5.1 and 6.2. Comments Display = No hides them; they are not printed.
- **Table of Authorities from 5.1 files:** the text of an authority was lost when its full form held codes (an indent, underlining), and the options of the definition were not read, so dot leaders always appeared. Both are put right, in reading and writing. **Open the original 5.1 file again:** a copy saved by an earlier version has lost the text. The Index writes pages that follow each other as a range (1-3) and finds marks in notes.
- **A save that fails** (a folder that is gone, a full disk, a read-only file) no longer goes on to the Exit question; the document stays on the screen with the message.
- **No recovery copies of empty documents:** after a change in Setup every empty document counted as changed, recovery copies were written, and the next start asked "Recover ...?" for each. Empty documents are no longer kept, leaving the program normally removes its copies, and several real copies are counted (`Recover 1 of 3`).
- **List Files:** the list comes back as it was left after F5, F5 (in Short Display it could come up empty); **Other Directory** changes to an existing directory and offers to create one that does not exist (`Create ...? No (Yes)`), with its errors shown; in **Move/Rename** the first character typed replaces the suggested name; **Move/Rename and Copy ask `Replace ...? No (Yes)`** before they replace a file that is there, as 5.1 and 6.2 do (before, the file was replaced without a question), and a name without a directory is taken in the directory listed.
- **Screen Size** has a letter for every choice: A, W, C, L, S, T (Smallest), K (Keep proportions; P still works). **Keep proportions on macOS** is meant to hold the shape at every step of a drag now; it has not been tried on a Mac.

**5.1 interface**

- **Bold as 5.1** (measured): the title of a menu, its headings and present values, the name in front of a menu line (`Check:`), the last `0`, questions and prompts with what is typed; in a Yes/No question the letters Y and N. **Menu Letter Display** (Setup, Display, Menu Options) now counts for the letters of every menu, the full-screen ones too; the numbers stay bold.
- **Shift-F10 and Enter with no name** retrieves the block that was moved or copied last, as often as wanted, as in 5.1.
- **At the Search and Replace prompts** (and other one-line prompts) Shift-Ins puts in the first line of the clipboard or of the last block, and Alt-letter macros play, as in 5.1.

**6.2 interface**

- **Exit** (F7): the boxes of 6.2. The first names the document (`Save C:\...?`) with Save As, Yes, No, Cancel; Enter is Yes when the text was changed. A document with a name is saved at once. F7 or Esc in the box goes back to the text.
- **Outline** (Ctrl-F5): the box of 6.2 with its numbers and letters, and Tools, Outline with the choices of 6.2. Enter after an outline item starts the next item on the same level. Still different: Hide Family also hides the body text under the item ([Styles and Outlines](Styles-and-Outlines)).
- **Date Formats** (Shift-F5, 3): the list of twelve formats; E takes a format typed by hand.
- **Merge Codes** (Shift-F9): the first time a box asks for the kind of file (Form, Data [Text], Data [Table]); after that the box of that kind opens, and Shift-F9 in it lists all merge codes ([Merge and Sort](Merge-and-Sort)).
- **The mouse in Table Edit,** and the Split Cell box.

## New in 2.0.12

Eleven new reports and five follow-ups: the numbers and letters of the 5.1 menus are bold as in 5.1, the window can be sized from the menu and can have a font of your choice, footnotes follow a Footnote Options code as 5.1 does, View Document remembers its view, several boxes of the 6.2 interface are laid out as 6.2, and Linux has an installer.

**Three things to know before you update**

- **Ctrl-F1 in the 5.1 interface** has the numbers of 5.1: 1 Go to Shell; Clipboard: 2 Save; 3 Append; 4 Retrieve; 5 DOS Command. Before, 2 was the command and 3, 4, 5 were the clipboard. A keystroke macro recorded in this program that presses these numbers has to be recorded again; a macro from WordPerfect 5.1 now presses the right ones.
- **Letters of the 5.1 menus** were held against the real 5.1, menu by menu, and the ones that differed were put right (the table is below). The numbers are untouched. A keystroke macro recorded in this program that presses one of the old letters has to be recorded again; a macro from WordPerfect 5.1 now presses the right choice.
- **Documents with a `[Ftn Opt]` or `[End Opt]` code in the text** that has a margin code, a font code or an open attribute in front of it can look different: the notes behind the code now take these from the place of the code, as in 5.1 (see below). Every other document is laid out as in 2.0.11.

**Both interfaces**

- **Footnotes behind a Footnote Options code** take the left and right margins, the font and the attributes in force where that code stands, as in 5.1 (measured by printing from the real program): `[SMALL][Ftn Opt][small]` makes every footnote behind it small while the text stays as it is; margins set in front of the code are the footnotes' margins, a margin code behind it changes the text only. With several codes each footnote follows the nearest one in front of it. Line spacing, justification and tabs do not come along (in 5.1 neither), a code in Initial Codes does not do this, and a footnote in front of the first code, or a document without the code, is as before. Endnotes follow `[End Opt]` in the same way, and a style in front of the code counts like codes typed there. Inside a note that starts bold in this way, F6 turns bold off and on again as in 5.1. It shows on the note's editing screen, in View Document, in print and PDF; saved as Word, OpenDocument or RTF each such note carries its margins, font and attributes itself ([Footnotes, Endnotes, Headers and Footers](Footnotes-Endnotes-Headers-and-Footers)).
- **Block operations inside a footnote, endnote, header or footer** show at once: Uppercase and Lowercase (Shift-F3) and the other choices made from a menu there used to show only after the next cursor key.
- **View Document remembers its view:** Shift-F7, 6 opens at 100%, 200%, Full Page or Facing Pages as it was left, also after the program was closed, as in 5.1.
- **Double-click on a special character in Reveal Codes** opens the table of characters with that character selected; choosing another replaces it, Cancel leaves it. A double-click in Reveal Codes now always counts for what its first click was on.
- **Screen Size** (Setup, Display) works in every state: **Larger text** makes the window larger when the letters have no room in it, up to the monitor; **Smaller** and **Smallest** show more text in the same window; with the `/ss` switch the choices size the window and keep its lines and columns. When a choice can change nothing (a maximized window, the edge of the monitor), a note on the screen says why ([Setup](Setup)).
- **Keep proportions** (Screen Size, 7): the window keeps the shape of its text screen while it is resized, so the letters grow and shrink with it. It is No at first.
- **Screen Font** (Setup, Display, 2 Colors/Fonts/Attributes, 3): any monospaced font installed on the computer, or a font file, in place of the built-in one. Characters the font does not have come from the built-in font; a font that is not monospaced is refused.

**5.1 interface**

- **The number and the letter of every choice are bold,** as in 5.1, in the menus on the bottom line, the full-screen menus and the screens the program draws itself. The number was in normal text everywhere, and some menus marked no letter at all. Lists of values on the bottom line have letters too.
- **Letters where only the number worked:** Table of Contents Definition (N, D, P), Table of Authorities (D, U, B), Page Number Position (N for No Page Numbers), Envelope (O Options, C Create), Graphics Line and others. In the Base Font list **S** selects and **N** is Name search, as in 5.1.
- **Letters put right against the real 5.1** (before → now). Format: Line Numbering, Number Every n Lines E → N. Format: Page: Force Odd/Even Page F → O, Footers O → F, Page Numbering P → N. Paper Type list: Letterhead L → H, Labels A → L, [ALL OTHERS] H → A. Edit Paper Definition: Prompt to Load P → R, Location O → L, Labels L → A. Format: Document: Display Pitch P → D, Initial Codes I → C. Document Summary: Descriptive Name D → N, Author A → T (this program's own Typist is I, Comments M, Account C). Font: Base Font B → F; Size: Suprscpt R → P, Subscpt S → B, Small M → S; Appearance: Shadw W → A (and spelled as in 5.1) (the same in Table Edit and in the Font key of the Overstrike and note number prompts). Table Edit: Format, Column O → L; Row Height, Single Auto A → T, Multi-line Auto U → A; Cell, Type N → T; the signs + = * of Math are bold. Move: Tabular Column T → C. Text In/Out: DOS Text D → T; Comment, Convert to Text V → T; Spreadsheet, Type Y → T with Table T → A and Text X → E. Outline Styles: Select S → L. Headers and Footers: Even Pages E → V, Edit T → E. Graphics box Size: Set Width W; box numbering: Off F. Print Color: Orange E. Setup: Menu Letter Display L → M, Menu Bar Remains Visible B → V, Beep on Hyphenation H → Y, Initial Codes I → C. Letters that now choose something else than before, and so matter most for a recorded macro: F and O in Format: Page, L in the paper definition, S in Size, A in Row Height, T on the spreadsheet Type line, T and C in Document Summary, L, A and H in the Paper Type list, E on the header and footer line.
- **Wording as 5.1:** `DOS Text` in Text In/Out, `Cross-References` in Mark Text, Generate.
- **Smart Quotes** in Setup, Typing Aids shows `Yes`, `No`, `Double only` or `Single only`, since the 6.2 QuickCorrect box can turn the two kinds on separately.
- **A `~` in a file name** shows on the menu lines that name a file (`LETTER~1.DOC exists:`).
- **Footnote Options and Endnote Options left without a change** put one `[Ftn Opt]` (`[End Opt]`) code into the text when none stands in front of the cursor, so the code is there to put a size or margins in front of; with one already there, no further code. 5.1 puts a code in every time.
- **Shift-F7 in the Print screen,** or a key that is no choice, returns to the document, as in 5.1; the same in Control Printer (back to Print), Text Column Definition and Document Summary.
- **An enlarged page in View Document** opens at the part of the page that was on the editing screen.
- **Thesaurus** (Alt-F1) on no word: `Word:` appears; Space, Enter, F7 or Cancel brings the line of choices and the same keys return to the document, as in 5.1.
- **`* Not found *`** stays three quarters of a second, as in 5.1 (measured), and a key clears it at once. In the 6.2 interface it stays three seconds.

**6.2 interface**

- **WordPerfect Characters** (Ctrl-W) is laid out as in 6.2: Number, Set under it, the characters in a frame with a scroll bar, Help, Insert and Cancel. The list of sets drops down in a frame, name first and number in parentheses; Enter or Tab takes a set, Esc closes the list only. The Unicode field stands to the right of Number.
- **Date** (Shift-F5) is the box of 6.2: Insert Date Text, Insert Date Code, Date Format, with today's date in the current format. Outline, Para Num and Define are no longer shown there (their letters O, P, D still work; they are on Ctrl-F5 and under Tools, Outline).
- **Location of Files:** Directory Tree (F8) and QuickList (F6) in the box and in the boxes one level down.
- **Edit, Select, Sentence / Paragraph / Page** only selects; the Move box no longer opens.
- **QuickCorrect** (Alt-F1, 6) as in 6.2: single and double quotes are turned on separately, each with an Open and a Close character, and F5 in such a field lists the kinds of quotes. The macro commands `SingleSmartQuote` and `DoubleSmartQuote` switch separately now.
- **Titles of groups in boxes** (Screen Setup, Mark and others) show their number and letter highlighted.

**Linux**

- **An installer in the package:** unpack, `cd "Blue Screen Writer 51"`, `./install.sh`. The program is then in the menu under Office, with an icon on the desktop if wanted and, if wanted, a second entry that starts in the 6.2 interface. No administrator rights are needed; `sudo ./install.sh --system` installs under `/opt/bsw51` for everybody. `uninstall.sh` removes it again and leaves settings, macros and documents ([Installation and Starting](Installation-and-Starting)).

## New in 2.0.11

Sixteen reports, most of them about small keys that 5.1 has and this program did not, each measured on the real program first; notes and headers that take their margins and font as 5.1 gives them; numbered lists to and from other programs; and converting documents without a window.

**Both interfaces**

- **Footnotes and endnotes follow Initial Codes,** as in 5.1: margins, justification, a font, tab settings, hyphenation and line height set in Format: Document, Initial Codes (and so in Setup, Initial Codes for a new document) now apply to the notes, on the note's editing screen, in View Document and in print, and the line above the footnotes starts at that left margin. Footnotes used to take the page's standard margins whatever the Initial Codes said; endnotes used to take the margins, font and justification that the text had at the end of the document. A margin or font code in the text itself does not reach a note, in 5.1 or here: to give the notes margins of their own, set theirs in Initial Codes and the text's at the top of the document ([Footnotes, Endnotes, Headers and Footers](Footnotes-Endnotes-Headers-and-Footers)).
- **Headers and footers start with the margins, font and tab settings in force where their code stands,** and with the justification and line spacing of Initial Codes, as in 5.1, so a header no longer needs margin codes of its own to stand under the text's margins; a change further down the document does not reach it. WordPerfect 6.2 starts a header with the Initial Codes alone: the new Work Like row **H Headers and Footers Start with** chooses, and "Everything like 6.2" sets the 6.2 way (if you had chosen that before, the new row is already the 6.2 way).
- **Documents that look different from 2.0.10 for these two reasons:** those with footnotes, endnotes, headers or footers whose Initial Codes set margins, justification, line spacing, tab settings or a font (with double spacing in Initial Codes a header or footer is now double-spaced; footnotes keep their own spacing); in the 5.1 way those whose header or footer code comes after a margin, font or tab code in the text; and those with endnotes whose text changes margins, font or justification. A header can be higher or lower than before, so page breaks can move. One small thing more: a paragraph number right behind a table no longer takes its level from the tabs in the table's last cell.
- **Lines in headers, footers and footnotes:** a graphics line, the lines of a table and the frame of a box inside a header, footer or footnote are drawn in View Document and printed. They were kept in the document but did not appear. A table in a footnote whose cells have more than one line is placed as it is in a header; its lines used to print over each other. Such a row stays whole when the note goes over two pages, unless it is higher than a page.
- **Switch (Shift-F3) with Block on** offers Uppercase and Lowercase inside a footnote, endnote, header or footer too.
- **A table formula with TIMEVALUE** in a WordPerfect 6 file is read (the formula was dropped and `??` stayed), calculated, and kept in this program's own files and in a WordPerfect 6 file.
- **Numbered lists and outlines from other programs:** lists in an OpenDocument or Word file come in as paragraph numbers with their numbering (number format, text before and after, first number, levels), no longer as typed digits. A paragraph after a centred line is no longer centred with it. In a WordPerfect 5.1 file the first number of a list is read as 5.1 stores it (numbers one too low, or 65535, are gone), and an outline style that holds its own number is indented once. In a WordPerfect 6 file a list that starts at a number of its own (`[Para Num Set]`) starts there. A list that takes up an earlier list again (OpenDocument and Word) goes on counting; in a Word file, lists in footnotes, endnotes and headers and lists that a paragraph style brings (numbered headings, List Bullet) are read too, so such a document can show numbers it did not show before.
- **Numbered lists to other programs:** saved as Word, OpenDocument, RTF or WordPerfect 5.1, paragraph numbers are real lists there (Word and OpenDocument: list styles; RTF: a list table; 5.1: `[Par Num Def]` and `[Par Num]`); they used to be lost or written as digits. A number that cannot be a list item there (behind text, or in a note or header) is written as the text it shows, and a list whose pattern 5.1 cannot hold is written to a 5.1 file as text and named among what was not kept. Checked in LibreOffice and in WordPerfect 5.1: what LibreOffice shows is what this program shows. In a file from another program, a list that skips a level in the middle, or begins two or more levels down, can still be counted differently here ([Files and Formats](Files-and-Formats)).
- **Typing in a field of a menu:** **End**, **Home**, **Left** or **Right** as the first key keeps what is there and puts a cursor into it, so that a long path can be changed without typing it again; a letter as the first key still replaces the value. A folder field takes a path with spaces, a relative path, `~` and a separator at the end. A folder that does not exist: the 6.2 interface asks `Create Directory`, the 5.1 interface says so on the bottom line (it said nothing visible, and nothing typed was kept).
- **Converting without a window:** `bsw51 letter.wp /silent /savetodocx` writes `letter.wp.docx` and ends; fourteen formats, with `/out-PATH`, `/overwrite`, `/timeout-N`, `/log-FILE`, and with `/m-NAME` to play a macro on each document first. In such a run, names are taken from the folder the program was started in. Started with the window, `bsw51 name` opens the file of that name in the folder the program was started in when it is there, and otherwise in the Documents folder as before. A run always ends, with an exit code a batch file can test ([Building from Source](Building-from-Source), "Converting documents without a window").
- **Replace with Block on** replaces inside the block only, as in 5.1 and 6.2, from the start of the block, also with Confirm, in Extended Replace and in the Search and Replace box of 6.2; the block is off afterwards. It used to start at the cursor (the end of a block made forward) and go on to the end of the document.
- **Save as Macro** in the keyboard editors asks before it replaces a macro file that exists.
- **`* Not found *`** stays three seconds.
- **Alt-F4** no longer brings the menu bar with it when "Alt Key Selects Pull-Down Menu" is on.

**5.1 interface**

- **A key that is not a choice leaves a menu,** as in 5.1: the Space bar, the menu's own function key pressed again, a letter that is no choice. This holds for the menus on the bottom line and the full-screen menus (Move, Date/Outline, Mark Text, Text In/Out, Columns/Table, Footnote, Font, Merge Codes, Graphics, Merge/Sort, Thesaurus, Styles and the rest). Where 5.1 does something else with the key, so does this program: Space at `Paragraph Level` is Enter, Shift-F9 in Merge Codes opens the list of all codes, Ctrl-F7 in a note's editing screen puts the note number in, Alt-F9 in a box definition changes the kind of box, Space at `Input file to sort` takes `(Screen)`. Ctrl-F9 twice no longer starts a merge: press **R**. This program's own screens (borders, line and box styles, counters) ignore such a key (the Space bar leaves them, as before), and the mouse wheel closes no menu ([The Screen and Keyboard](The-Screen-and-Keyboard)).
- **Keystroke macros recorded in an earlier version** that counted on a menu ignoring a key, on Date Format or Outline going back to the document, or on one of the letters changed below, may have to be recorded again. Macros from WordPerfect 5.1 itself now find the menus as they expect them.
- **Macros and menus:** an Alt-letter macro pressed while a full-screen menu or a menu on the bottom line is open plays there, its keys going to the menu, as in 5.1; Ctrl-F10 inside a menu ends the recording of a macro.
- **Date Format** (Shift-F5, 3) is the full screen of 5.1 with the list of format characters and examples, and `%` and `$` before a number work as in 5.1 (a leading zero or space; a shortened month or weekday name). A date format of yours that uses `%` or `$` before 3 or 6, or `$` before a number, now shows the short name or the space.
- **Alt alone opens the menu bar** when Setup, Display, Menu Options, 4 "Alt Key Selects Pull-Down Menu" is Yes (it is No at first, as in 5.1), and Alt alone closes it again. **Alt with the key left of Backspace** opens the bar on every keyboard layout (on a US keyboard that key is `=`).
- **Alt with the number pad** types a character by its number (Alt 130 gives é, Alt 21 §), with Num Lock on or off, in documents, prompts and the macro editor.
- **Delete** in List Files deletes the file or the marked files after asking, as choice 2; in the Styles list it is choice 5, in the keyboard list choice 2.
- **Home, Home, Up** and **Home, Home, Down** go to the first and last entry, **Home, Up** and **Home, Down** move a screen, in List Files, the Base Font list, Styles, the keyboard list and the printer list. In List Files the Space bar leaves Tree and Sort/Setup.
- **Letters that two choices of one menu shared** are put right, the choice of 5.1 keeping its letter: Format: Line, H**y**phenation; Suppress, **S**uppress Headers and Footers, **H**eader A, H**e**ader B, **F**ooter A, F**o**oter B; Move, P**a**ge. Of this program's own choices, in Setup: Display Button Bar Setup is **P** and Window Margin **G**, and in Setup **Work Like is O** (it was L, which is Location of Files as in 5.1).
- **Footnote Options, Style for Number** (3 and 4): Shift-F8 opens the code menus of 5.1 on the bottom line. As in 5.1 they put the name of a code into the style and nothing more.

**6.2 interface**

- **Search with specific codes** (F2, Shift-F5) as in 6.2: the Search box turns grey, the list of fourteen codes opens at the right with a name search, and choosing one opens its small box for the value: a list of fonts or styles, a field for a size, a margin or the line spacing, buttons for Justification and Advance. In Search and Replace (Alt-F2) the box asks for both values and has Search and Delete. **F5** opens the list of Search Codes with Add.
- **Screen** (Ctrl-F3) is the box of 6.2: Window, the display modes Text, Graphics and Page, Zoom, Line Draw, Reveal Codes Window Percentage, Setup and Rewrite.
- **Edit Keyboard** fills the screen as in 6.2, with the columns Key, Action and Description and Create, Edit, Delete Mapping and Key Name Search under the list (Move, this program's own, stays). **Create Key** and **Edit Key** are the boxes of 6.2: Description, then Text, Command (the list of the commands of 6.2) or Macro, with Edit/Create Macro (the macro editor on the key's macro), Retrieve Macro and Save Macro. A keyboard created in the 6.2 interface is a keyboard of WordPerfect 6 ([The 6.2 Interface](The-6.2-Interface)).
- **Macros of WordPerfect 6:** a text that begins with a curly quotation mark and has no curly mark to end it may end with a straight one, and an error on a line with curly marks says `Curly quote: type a straight "`.

## New in 2.0.10

The reports of the week: the pull-down menus of 5.1, View Document, the Base Font list, dot leaders, and many boxes of the 6.2 interface, each measured on the real program first.

**Both interfaces**

- **Dot leaders are a dot and a space,** as 5.1 and 6.2 draw and print them (`Name . . . . . 12`, no longer `Name ...... 12`), on the screen, in View Document, in print and in PDF. The dots of all lines stand under each other. **A tab stop with a dot leader set as a Left tab now has its dots;** it had none. Documents with dot leaders, and tables of contents and indexes made with them, look different from before. A document that sets its own Dot Leader Character keeps what it sets ([Formatting](Formatting)).
- **Centre with dot leader:** **Shift-F6** twice centres the line with dots from the margin, as in 5.1; a third time takes the dots away again. Flush Right (Alt-F6) does the same. Files of WordPerfect 5.1 and 6 that have such a line keep it.
- **A centred heading too long for one line** is centred on the screen and on paper alike, and its first line is no longer stretched to the margins under Full justification, as in 5.1.
- **Full justification in print:** a line that ends in a word in another font, or in a hyphen (soft, or set by automatic hyphenation), ends at the right margin; it used to end a little short of it, or a letter past it. A line that wraps and holds a right, centre or decimal tab is stretched by the spaces after its last tab only, so the tabbed text keeps its place, as in 5.1. Every other line prints exactly as in 2.0.9, and where lines break and where pages break is as before.
- **Advance** (to Line, Down, Up): the page breaks now agree with where the text is printed, as in 5.1, and nothing is printed off the paper. Advance works inside a table cell and in columns; a row whose advanced text does not fit goes to the next page. A document with an Advance code may break its pages at other places than before. A header or footer that an Advance makes too high for the page is refused when you leave it after changing it (`ERROR: Too much text`), as in 5.1; the headers and footers of a page are counted together, and at least two lines of the text stay on every page.
- **A table** has at most 32 columns and 32765 rows, as in 5.1 (`ERROR: Too many columns`). A table from a file that has more stays as it is.
- **Print and View Document do nothing inside a footnote, endnote, header, footer or style,** as in 5.1 and 6.2. Leave the note first (F7).
- **A page that begins inside a table:** PgUp, PgDn, Go To and Ctrl-Home with a page number put the cursor in the first cell on that page; it used to land in the last cell of the page before.
- **Faults put right that could stop the program:** a line with a tab or Flush Right whose following text was too long for the line (in 2.0.9: about 37 characters, Flush Right, and 29 or more characters without a space; the last word now goes to the next line); Block on, the text made shorter by Undo, then Bold or Underline; a Hard Page in the last newspaper column in certain places.
- **Faults put right that could hide text:** a word in a line with a dot leader followed by Center or Flush Right could be on neither screen nor paper. With Reveal Codes on, text could be typed among the codes that start a table and was lost in a WordPerfect 5.1 or ODT file; it now goes before the table, and such text in an existing document is kept.
- **More faults that could stop the program:** creating a table right after moving a block in a new document; a rectangle or column block drawn through a table, followed by Table Edit. Such a block is now refused (`ERROR: A table has cells, not rectangles (Table Edit moves them)`).
- **A table put into a table cell,** by Move, Copy or Retrieve, and a table that arrives cut apart, comes as text: a tab between the cells and a hard return after each row. It used to give a table inside a table, which nothing could edit. Creating a table with the cursor inside a table is refused (`ERROR: A table cannot be created inside a table`).
- **Copy and Retrieve between documents** keep the look of lines and borders: a file retrieved into a document, a merge, a sort from a file and a master document bring their line and border styles with them, and Block Save and Append write the styles their text uses. A style that is already there is not added a second time.
- **An envelope page** has no header, footer, watermark or page number of the document.
- **An envelope** asked for from inside a footnote or header is refused (it used to go into the note), and at the end of a text in columns it comes after the columns.
- **Start with a macro:** `/m-NAME` on the command line or in `startup.txt` plays the macro NAME when the program has started ([Installation and Starting](Installation-and-Starting)).

**5.1 interface**

- **The pull-down menus look as in 5.1** (Alt-=): a grey bar and grey menus with a frame, the letters in red, the chosen item in a red bar, lines between the groups, the keys in a column beside the items, `(Press F1 for Help)` at the right. A sub-menu is shown as soon as its item is chosen. Items that cannot be chosen now are in brackets, Up and Down pass over them, and their letters do nothing. Your own colours and Black & White are respected ([The Screen and Keyboard](The-Screen-and-Keyboard)).
- **Edit menu:** Delete can always be chosen (without a Block it is the Del key); Append and Convert Case need a Block, as in 5.1. Of this program's own items, Window Frame is **F**, Redo is **Redo Last Undo** with **L**, and Button Bar, Select is **L**.
- **Base Font** (Ctrl-F8, 4): `Point size:` is asked on the list of fonts, which stays on the screen, as in 5.1. The first digit typed replaces the size; **Enter** or **F7** takes it; Cancel goes back to the list. **N** starts Name Search; other letters do nothing, as in 5.1.
- **View Document:** **Ctrl-+**, **Ctrl-−**, **Ctrl-0** and Ctrl with the mouse wheel zoom the page however View Document was opened (from the Print screen Ctrl-+ changed the letter size of the screen instead). On leaving, the cursor is on the first line of what you were looking at, and that line is on the third row of the screen, as in 5.1 ([Printing](Printing-View-Document-and-PDF)).
- **Format: Document** has its values in the columns of 5.1, and Initial Codes its status line (`Initial Codes:  Press Exit when done`).

**6.2 interface**

- **Setup:** **L** is Location of Files; Work Like is **O**. A few other letters that two items of one box shared are put right (in Location of Files, Settings Folder is **S**).
- **Font box** (Ctrl-F8) as in 6.2: it opens on OK, so Enter changes nothing; **F** opens the list of fonts (type a name to search; the font shows in Resulting Font as you move), **S** the size field (Down opens the list of sizes); **A, R, P, U** go into a group, where the items have numbers and letters; **C** opens Color Selection over the box and comes back to it. Hidden Text and Drop Cap are in the Font pull-down, as in 6.2. **The letters inside the box have changed:** a keystroke macro recorded before 2.0.10 that works the Font box or Setup by letters must be recorded again.
- **Envelope** (Alt-F12) as in 6.2: the addresses are typed in their frames (**F7** when done), Last Return and Last Mailing Addresses remember the ten used last, POSTNET Bar Code, Setup with Address Positions and Bar Code Creation; Print, Insert, Close and Cancel. Insert writes the codes 6.2 writes (margins 0.3", the mailing address at 4.5" and 2.06" on a COM 10 envelope).
- **Character Format** (Shift-F8, 6): **7 Special Codes** (hard tabs, hyphens, hard space), and the box stands where 6.2 has it. **Drop Cap** (8) and Edit Drop Cap Definition are the boxes of 6.2, with Shift Text Left/Right new.
- **Graphics** (Alt-F9) laid out as in 6.2. **Graphics Lines:** Create Graphics Line and Edit Graphics Line are the boxes of 6.2, with the space above and below a line and a vertical line's distance from the margin new. **Borders:** Paragraph, Page and Column Border, Customize and the lists of Border Styles and Line Styles are the boxes of 6.2. A border keeps the name of its style: changing a style changes the borders that use it and no others, and a border style nobody uses is kept in a WordPerfect 6 file. A style in use cannot be deleted; deleting a line style clears what Undo remembers, and the status line says so. Box Options is a box ([Graphics](Graphics)).
- **Status line:** while a document has no name, the font is shown where the name will be, as in 6.2.
- **Macros of WordPerfect 6:** `SHOWPOSITION` with a negative number counts from the right or the bottom of the screen, `INDIRECT` of a number is the variable `VARn`, and a hard return inside a text in quotation marks is dropped, as in 6.2: a macro that paints a box of its own on the screen now shows it whole. `SpecialCodesDlg` and the dialog commands of the boxes above open them.
- **Keyboards of WordPerfect 6:** a key the keyboard gives a command this program does not have says so on the status line when pressed; it used to do nothing. In the keyboard editor of 5.1 a key that a keyboard file cannot hold (Shift with a cursor key) is refused with a message; such a key used to vanish when the keyboard was saved ([Macros and Keyboard Layouts](Macros-and-Keyboard-Layouts)).

## New in 2.0.9

Tables measured against 5.1, the remaining boxes of the 6.2 interface, and keyboards of WordPerfect 6.

**Both interfaces**

- **Tables take the room 5.1 gives them.** Rows, lines and the spacing in cells were measured on 5.1 and follow it now: a row of one line is 0.28" high, the first cell of a new table is at `Ln 1.14" Pos 1.12"`, every line style has its width, the spacing in a cell is 0.083" left and right and 0.1" at the top, a fixed row height is the height of the whole row, and at the top of a page the line and the spacing come again. Pages of a long table break where 5.1 breaks them. **Tables are higher than they were** (a row was 0.217"), so a long table can run on to another page. Documents written by earlier versions are converted when they are opened; spacing you had set is kept ([Tables](Tables-Columns-and-Math)).
- **A footnote or header works with the document's styles and settings.** The Style list in a note is the document's, a style turned on there stays, and what is set in a note for the whole document (summary, dictionary, Format: Document) is the document's. Create and Edit of a style do nothing in a note, as in 5.1 ([Footnotes](Footnotes-Endnotes-Headers-and-Footers)).
- **A table in a header or footer takes its room;** it used to run into the text below it.
- **Track Changes** is not switched or compared from inside a footnote or header; a line says to leave it first.

**6.2 interface**

- **One row of buttons for all boxes,** placed and spaced as in 6.2 (`OK      Cancel`), and a click anywhere on a button presses it.
- **F7 in a box opened from another box returns to that box,** as in 6.2; a box opened from the pull-down menus stands alone. Going through a box with Tab changes nothing.
- **Setup:** Environment, Mouse and Location of Files are the boxes of 6.2, with drop-down lists, check boxes and OK and Cancel. The settings only this program has are under **X Extras of This Program** in Environment ([Setup](Setup)).
- **Format:** Footnote and Endnote Options, Text Columns, Document Format, Other Format, Margin Format, Line Format, QuickFormat, Run Merge and Sort as in 6.2. **Shift-F8** with Block on opens Format; Block Protect is a check box in Other Format.
- **Tables:** Create Table and the Table Edit boxes take Tab into their fields; Fill Styles and Color Selection are the boxes of 6.2; the Table pull-down has Multiple Tables, Floating Cell, Copy Cell, Calculate, AutoFill and Size Column to Fit.
- **Pull-down menus:** File and Tools as in 6.2 (Merge, Index, Table of Contents, List, Cross-Reference, Table of Authorities, Generate directly in Tools); **Home, F7** is Exit All. Password is **F10, F8**.
- **Keyboards of WordPerfect 6:** the macro of a key plays inside boxes too, as in 6.2, and at once; before, keys pressed in a box opened by such a key were kept and played on the text afterwards. Shifted keys run the key's macro (Shift-Home selects with the CUA keyboard), and `CHAR`, `PRESSKEY`, `?KeyPressed` and `?OriginalKey` use the key numbers of 6.2 ([For WordPerfect 6 Users](For-WordPerfect-6-Users)).
- **Macros of WordPerfect 6:** more commands and system variables; the boxes a macro makes are laid out as in 6.2; no command changes the text behind an open box ([WordPerfect 6 Macros](WordPerfect-6-Macros)).

## New in 2.0.8

The points left open after 2.0.7, and what a review of them found.

**Both interfaces**

- **A footnote or header stays open while you look at the other document.** **Shift-F3** (or **Home** and the document's number) from a footnote, endnote, header, footer or watermark goes to the other document, as in 5.1; the note waits in its own document, and switching back puts you in it again. 2.0.7 refused the switch. The program is not left while a note is open or waiting: Exit and the window's close button go back into the note ([Footnotes](Footnotes-Endnotes-Headers-and-Footers)).
- **A fault put right: Style inside a footnote.** Editing a style's codes while a footnote or header was open replaced the document's text by the note's. In the 5.1 interface Create and Edit of the Styles list do nothing there now, as in 5.1; in the 6.2 interface the style's codes open over the note.
- **A fault put right: the timed backup while a note is open** was a copy of the note, not of the document. It is the document now.
- **Save does nothing in a footnote or header** (**F10**, and in 6.2 **Ctrl-F12** and File, Save), as in 5.1; with Block on the block is saved as before.
- **Initial Codes (5.1 interface):** Headers, Footers, Tables and Create of a graphics box do nothing there, as in 5.1.
- **Tables in 5.1 files:** the spacing between text and lines set in Table Edit, Options is kept in a 5.1 file and read from it.

**6.2 interface**

- **Alt-F7 in a table** opens Columns/Tables as outside one; **2** opens Tables with the bar on Edit. **Alt-F11** is Table Edit at once.
- **Table Edit shows the table alone,** with the column letters above it and the row numbers at its left, as 6.2 does. Lines/Fill has Fill Style and Color; Table Format sets the table's margins ([Tables](Tables-Columns-and-Math)).
- **Screen Setup:** Reveal Codes Window Percentage takes a number from 5 to 95; Status Line shows Filename, Font or Nothing. Double-sided Printing and Redline Method are drop-down lists ([Setup](Setup)).
- **Pull-down menus:** the groups and lines of 6.2 in Edit, View, Font, Graphics and Tools; Paste and Convert Case are dim when there is nothing for them. Set and Find QuickMark are **Ctrl-Q** and **Ctrl-F** and in the Bookmark box.
- **Macros of WordPerfect 6:** commands that only set what this program does not have (sound, printer and screen drivers, colours of the screen) no longer stop a macro; those whose absence would leave the macro working wrongly (a fax, a box of its own) still stop it and say so. `?NotFound`, `PRESSKEY` with a key's number and `CHAR` work as in 6.2; the key macros of the keyboards that come with 6.2 were compared with the real program ([WordPerfect 6 Macros](WordPerfect-6-Macros)).

## New in 2.0.7

A round for both interfaces: the reports of a group that works in the 5.1 interface, more boxes of the 6.2 interface, and a review of the code that found a fault of its own.

**Both interfaces**

- **A fault put right: switching documents from a footnote or header.** Switching to the other document while a footnote, endnote, header or other such screen was open put its text into the wrong document. Nothing switches, opens or closes a document from there now: a line says to leave the note first (**F7**).
- **The page number is the document's.** With a New Page Number code the status line shows `Pg 30`, **Ctrl-Home** Go To takes that number, and so does Multiple Pages when printing (Roman numbers as they print, `2:5` for page 5 of the second numbering), as 5.1 does ([Printing](Printing-View-Document-and-PDF)).
- **View Document:** leaving it puts the cursor on the page you were looking at; the bottom line shows the document's page number; **Ctrl-+** and **Ctrl--** (or Ctrl and the mouse wheel) zoom step by step, and Up and Down on the Zoom line do the same; the arrows and the wheel scroll down a page and on to the next ([Printing](Printing-View-Document-and-PDF)).
- **Footnote and endnote options in Initial Codes:** **Ctrl-F7** works in Document Initial Codes and in Setup, Initial Codes. **F7** there goes back to the menu it came from, and the keys 5.1 ignores there are ignored ([Footnotes](Footnotes-Endnotes-Headers-and-Footers)).
- **Headers and footers:** Edit finds the header or footer after the cursor when there is none before it. Format: Page shows which ones are in force (`HA Every page`). A header opened by a double click on its code returns to Format: Page.
- **Unicode numbers with a comma:** Reveal Codes shows `[Ḥ:U,1E24]`, like `[Ā:1,92]`, and Compose takes `U,1E24` as well as `U+1E24` ([Reveal Codes](Reveal-Codes)).
- **Tables:** a row or column inserted in Table Edit, or added with Size, takes the format of the one it is made from (lines, shading, attributes, justification), as in 5.1. A column keeps its own justification, and its attributes no longer clear those a cell was given. Tables, Edit finds the table before the cursor, or the first one after it ([Tables](Tables-Columns-and-Math)).

**6.2 interface**

- **Move (Ctrl-F4)** is the box of 6.2, with Paste Block; the Edit menu has Cut and Paste (**Ctrl-Del**) and Copy and Paste (**Ctrl-Ins**), and Cut and Copy go to the clipboard at once.
- **Switch to Document (F3)** lists the nine documents; **=** at Specify File Manager List opens Change Default Directory.
- **Format boxes:** on and off settings are check boxes, the entries of a group are chosen one by one, OK keeps and Cancel takes back what was changed in the box. Header/Footer/Watermark is one box; Screen Setup has its six groups; Line Spacing has its arrows.
- **Table Edit:** Create Table, Cell, Column and Table Format, Delete, Move/Copy, Table Lines and Table Formula are the boxes of 6.2; the status line names the table and cell (`Table_A.B2`); **Ctrl-Del** deletes and **Ctrl-Ins** inserts a row.
- **Every box has the Tab focus** now, the small ones too (Directory Tree, Open, Control Printer, the Speller's boxes and others), and no box fails on a very small window.
- **Keyboards of WordPerfect 6 can be edited** and are written back as keyboards of 6.x; the file as it was is kept beside it as `NAME.WPK.original` ([For WordPerfect 6 Users](For-WordPerfect-6-Users)).
- **Macros of WordPerfect 6:** macros that exist only in compiled form play; more commands are carried out; the boxes a macro shows look as in 6.2; a macro that cannot go on says which command and which line ([WordPerfect 6 Macros](WordPerfect-6-Macros)).
- **QuickFinder:** Personal and Shared lists of indexes with their Location of Files, all of Search Setup, and the index defaults of 6.2 ([QuickFinder](QuickFinder-QuickList-and-Templates)).

## New in 2.0.6

Most of this round is in the 6.2 interface. Two things reach the 5.1 interface too: bold on the screen, and **F5** at a file name.

- **Bold on the screen shows by its colour only**, with letters of the normal weight, as on a DOS text screen. **Shift-F1**, **2**, **D** Bold on Screen brings the heavy letters back ([Setup](Setup)). Page Mode, View Document and print are as before.
- **F5 at any file name prompt is List Files** in the 5.1 interface: Retrieve, Save, the macro prompts, Document on Disk and the others ([Files and Formats](Files-and-Formats)).
- **Tables grow by themselves (6.2 interface):** Tab in the last cell adds a row and goes to its first cell, as in 6.2. Table Format has the choice **R** Auto Row Insert to switch it off ([Tables](Tables-Columns-and-Math)).
- **Tab and the arrow keys move in the boxes:** every box of the 6.2 interface has a focus, shown in reverse. Tab, Down and Right go on, Shift-Tab, Up and Left go back, Enter or Space acts on the item; the numbers and letters act at once as before. A Yes/No box only takes its answer from Y, N or Enter. A box that has another box on top of it is drawn inactive, with a single frame and dim text ([The 6.2 Interface](The-6.2-Interface)).
- **Keyboards of WordPerfect 6 can be selected:** a `.WPK` file of 6.x is read with its keys, texts and macros, is in use at once and after a restart, and a file that cannot be read says why. Such a keyboard cannot be edited here ([For WordPerfect 6 Users](For-WordPerfect-6-Users)).
- **The function keys of 6.2:** in the 6.2 interface **Ctrl-F11** is Tab Set, **Alt-F11** Table Edit, **Shift-F11** WP Characters, **Ctrl-F12** Save, **Alt-F12** Envelope, **Shift-F12** Bookmark, **F10** Save As, **F3** Switch To, **Ctrl-F5** Outline and **Ctrl-R** Repeat. The Keyboard Template of Help lists them with the names of 6.2 ([Keyboard Reference](Keyboard-Reference)).
- **Setup as in 6.2:** Mouse is numbered 1 to 5; Display is numbered 1 to 6 (3 Screen Setup, 4 Zoom, 5 Interface, 6 Window at Start); Screen Setup has the numbers of 6.2 and is also in the Screen box (**Ctrl-F3**, **S**); Zoom has Smallest Text ([Setup](Setup)).
- **Writing Tools** has **5** Disable Speller/Grammar, for a block or from the cursor on (a code in Reveal Codes; it is kept in Word files), and **6** QuickCorrect with its options and a list of replacements you can add to ([Spelling](Spelling-Thesaurus-and-Languages)).
- **Font box:** 1 Font and 2 Size open lists to choose from, the groups stand in frames with 6 Underline (Spaces, Tabs), a Resulting Font line, and the buttons Setup, Normal, Color, OK and Cancel. Hidden Text is **H**, Drop Cap **P** ([The 6.2 Interface](The-6.2-Interface)).
- **Print box:** frames as in 6.2; the numbers 1 to 5 mark what to print and **Print** prints it; Close keeps the settings, Cancel drops them; Print Color can be Black. Binding Offset is in Format, Other, Printer Functions (**Shift-F8**, **7**, **9**, **2**) as in 6.2 ([Printing](Printing-View-Document-and-PDF)).
- **Frames around the groups** of Line, Margin and Page Format, Screen Setup, Columns/Tables, Notes, Mark, Graphics and Window, side by side where 6.2 has them so, with radio buttons for Justification, Line Height and Force Page.
- **File Manager:** Enter on a directory or on `..` lists it at once; the choices at the right are those of 6.2 (**E** or **F2** searches for a file name); a choice that cannot be used on the item under the bar is dim; Specify File Manager List keeps the directories listed before under ↓ and has Redo **F5** ([Files and Formats](Files-and-Formats)).
- **File List and QuickList at file names:** every box that asks for a file has File List **F5**, QuickList **F6** and, under ↓, the names typed there before; Use as Pattern puts a name back for editing.
- **Look at Document** has Next, Previous, Open, Delete, Mark, Scroll, Search (**F2**), Block and Clipboard.
- **Edit, Append:** To File and To Clipboard work with a block or, without one, for the whole document, and say what they did ([Editing Basics](Editing-Basics)).
- **QuickFinder:** an index has a level (Line, Sentence, Paragraph, Page, Hard Page, Document), the parts it reads (text, summary, both), files to leave out, and the choices Documents Only and Include Numbers; a search takes the operators of 6.2 (`&` `|` `!` `..` `( )` `?` `*`, a "phrase", `/Sentence`, `/Summary`, `/Case` and the others) from the Operators box (**F2**); the File Indexer creates, edits, updates and regenerates. An index of an older version is read and made anew at the next Generate ([QuickFinder](QuickFinder-QuickList-and-Templates)).
- **Search box:** its buttons stand in parentheses in Black & White with the key names bright; Codes is dim while no text field has the focus.
- **Dim choices** also in the Speller, in Look and in the pull-down menus of the 6.2 interface, in place of the [brackets].

## New in 2.0.5

- **Setup: Environment and Setup: Display are in order:** the numbers in their order (they are those of 5.1), then the letters by the alphabet, and an empty line below every choice when the screen has room, as at 43 lines ([Setup](Setup)).
- **Black & White, the rest:** the buttons of the macro dialogs, the equation editor and Sort stand in parentheses like the others ([Setup](Setup)).
- **Choices that do nothing now are dim** in the 6.2 boxes of Sort, Bookmark, Counters, Hypertext, Style List, Button Bar and Keyboard Layout: Rename and Delete with no bookmark, Edit Link with no link at the cursor, and so on. In Black & White such a choice has no bold letter ([The 6.2 Interface](The-6.2-Interface)).

## New in 2.0.4

- **The 6.2 boxes are spaced as in 6.2:** a blank line under the top and above the bottom of a box, and a blank line between the items where the screen has room; the Format boxes keep their items in the groups of 6.2 ([The 6.2 Interface](The-6.2-Interface)).
- **Black & White** is black and white only: no grey, no underlines; the letter of a choice is bold, and the buttons of the 6.2 boxes stand in parentheses, the chosen one reversed ([Setup](Setup)).
- **Move and Copy across screens:** after **Ctrl-F4**, Move or Copy, `Move cursor; press Enter to retrieve.` stays while every key does its work: Switch to the other document, Exit from a header, open a footnote or the Initial Codes, and press **Enter** there. Cancel ends the waiting; the text stays for Retrieve ([Editing Basics](Editing-Basics)).
- **Save document?** says `(Text was not modified)` when nothing changed; the 6.2 box says `Document has been modified.` when something did.
- **Undelete** brings back a code deleted on its own (a `[Note Num]`, a `[Tab]`), and works in notes, headers and footers with the same three deletions as the document.
- **Reveal Codes shows the number of a character:** with the cursor on a letter with an accent or any other special character it reads `[Ā:1,92]`, set and number in the WordPerfect character sets, or `[Ḥ:U+1E24]` for a character outside them ([Reveal Codes](Reveal-Codes)).
- **Space and Exit on the Print screen** and the screens under it (Select Printer, Control Printer), and on Colors, Keyboard Layout, Paper Size/Type and the Mark Text definitions: Space goes back one screen, **F7** to the document, as in 5.1.
- **Messages go away:** a message such as `* Not found *` leaves at the next key, whichever it is, or by itself after a few seconds ([The Screen and Keyboard](The-Screen-and-Keyboard)).
- **List Files:** Cancel at the `Dir` prompt of a directory, and at the Delete question, goes back to the list.
- **Window at Start:** Normal, Maximized or Full Screen (**Shift-F1**, **2**, **A**); a Classic 80 columns screen keeps the shape of its letters in a wider window and stands in the middle ([Setup](Setup)).
- **More dictionaries of one language:** Canadian French beside French, or beside Catalan, gets a code of its own ([Spelling](Spelling-Thesaurus-and-Languages)).

## New in 2.0.3

- **Footnotes as in 5.1:** the number of the note stands on the note screen (a `[Note Num]` code); Edit asks for the number as it is printed, also when the numbers start again on each page, and opens with the cursor at the start of the note; the two number styles of the Footnote and Endnote Options take attribute codes (**Ctrl-F8**, **F6**, **F8**) ([Footnotes](Footnotes-Endnotes-Headers-and-Footers)).
- **List Files:** the two lines at the top have the colour of the bars (red in the standard colours); a prompt such as `Dir`, `New name:` or `Copy this file to:` takes the place of the menu and the list stays on the screen.
- **Two windows:** the triangles of the bar between them point down when the cursor is in the lower window.
- **Black & White** covers everything: menus, boxes and bars of both interfaces are monochrome, the chosen item is reversed ([Setup](Setup)).
- **Macro names used before:** `Macro:` and `Define macro:` offer the last nine names; **Up** and **Down** in the 5.1 prompt, a list under the field in the 6.2 box ([Macros](Macros-and-Keyboard-Layouts)).
- **6.x macros that paint the screen:** `SHOWTEXT`, `SHOWPOSITION`, `SHOWCODE` and `SHOWATTRON` write at their places on the screen (menus made by a macro, a blank screen); a loop of `LOOK` waits for its key; typographic quotation marks around a text are accepted ([WordPerfect 6 Macros](WordPerfect-6-Macros)).

## New in 2.0.2

- **WordPerfect's printer test prints as in 5.1:** footnotes at the foot of the page when the margins are set by a code in the text, date codes on the screen and on paper, symbols the font lacks (the hand ☜) from another font, user boxes and margin lines, double table lines, decimal numbers kept inside their cells, Shadow and Small Caps, graphics lines stacked into one bar.
- **Full justification** squeezes the spaces of a line down to the compression limit (60%) to take in one more word, as 5.1 does: some lines hold a word more than before.
- **Compose in Search and Replace:** **Ctrl-V** works at the prompts and in the 6.2 Search box ([Editing Basics](Editing-Basics)).
- **View Document:** **Home**, **Home**, **Up**/**Down** for the first and last page, **Home**, **Up**/**Down** for the top and bottom of the page.
- **Mouse:** three clicks select a sentence, four a paragraph, as in 6.2; clicks in the margin left of the text count from the start of the line.
- **Line numbers on alternating sides:** a Line Numbering code in Header A (odd pages) and another in Header B (even pages) put the numbers left and right, as in 5.1 ([Formatting](Formatting)).
- **Advance codes** no longer hide characters on the edit screen.
- **An icon with 62** for a second copy or shortcut that starts like 6.2 ([Two icons](Two-Interfaces-One-Program#two-icons-one-for-51-one-for-62)); the Mac first start is explained with `xattr -rc`.

## For WordPerfect 5.1 users: what changed on your screens

No 5.1 key and no 5.1 menu number was changed. The program still starts with the 5.1 menus, and every row of Work Like starts at the 5.1 way. These are the differences you can see:

| What you see | Details |
|---|---|
| **Extra choices on letters** in the full-screen menus | Format has `M - Make It Fit` and `Q - QuickFormat`. Format: Line has `B` and `P`. Format: Page has `W`, `G`, `T`, `E`, `B`, `V`, `L`, `D` below choice 8. Format: Other has `E`, `T`, `R`, `N`, `F`. Page Numbering has `M`, `E`, `C`, `V`. Setup has `O - Work Like`; Display and Environment have new letters. Print has `O`, `J`, `L`, `R`. |
| **One more number** at the end of some one-line menus | Font: `6 Other`. Graphics: `7 Borders; 8 Box Styles`. Screen: `4 Page Mode; 5 Graphics Mode`. Mark Text: `8 Bookmark/Link`. Merge Codes: `7 Field Names; 8 Data Table; 9 Display of Codes`. Merge/Sort: `R Run Merge`. Justification: `5 Full, All Lines`. Column type: `4 Balanced`. The Speller line names `G Grammar; S Setup; E Edit Sup.` |
| **One more line in List Files** | Above the two menu lines: `Tree F8; Sort/Setup Shft-F1; Print List Shft-F7;`. The menu itself names `QuickList` and `QuickFinder` at its end. |
| **A hint at the Search prompt** | `-> Srch:` is followed by `(Shift-F1 Options; F5 Codes; Shift-F5 Specific)`. Searching works as before if you ignore it. |
| **A setting that hides all of these** | **Shift-F1**, **2** Display, **X** WordPerfect 6 Extras, **2** Hidden. The menus then show what 5.1 showed. See [Two Interfaces, One Program](Two-Interfaces-One-Program#what-hidden-does-exactly). |
| **Shift with a cursor key starts a Block** | Before, Shift with an arrow key did the same as the arrow key alone. Now it turns Block on and extends it; a cursor key without Shift ends that Block. Alt-F4 and F12 work as before. See [Editing Basics](Editing-Basics). |
| **Three Ctrl keys that were free now do something** | **Ctrl-Q** sets a QuickMark, **Ctrl-F** goes to it, **Ctrl-O** starts Outline Edit. |
| **More entries on the menu bar** (Alt-=) | File: New, Open as Copy, Revisions, Template, Summary, Exit All Docs. Edit: Tile Windows, Cascade Windows, Window Frame. Tools: Grammar and the outline tools. Font: Hidden Text, Drop Cap. Graphics: Borders. Help: Index, How Do I, Coaches, Tutorial, Macros, Template, System Information. |
| **Help has six topics** on its first screen | `1 What's New  2 Glossary  3 Keystrokes  4 Error Messages  5 Macros  6 System Information`. And **F1** inside a menu now opens the help for that menu. See [Help, How Do I and Coaches](Help-How-Do-I-and-Coaches). |
| **A double click on a code** in Reveal Codes opens the menu that changes it | Reveal Codes itself looks as before. See [Reveal Codes](Reveal-Codes). |

### Things that behave differently from version 1

You will notice these even if you use nothing new:

- **Widening a table column takes the room from the columns to its right**, as in WordPerfect: the last column gives first, each down to 0.2". Only when they have nothing left to give, or when you widen the last column, does the table itself get wider. See [Tables, Columns and Math](Tables-Columns-and-Math#column-widths).
- **In Tab Set, a period is the dot leader**, as in 5.1. To set a tab at half an inch, type `0.5`, not `.5`. See [Formatting](Formatting#setting-tabs).
- **Long footnotes are split** between pages, as in 5.1. Before, they were not split.
- **Equations look slightly different.** They are drawn by a new equation engine with the palettes of the 6.2 Equation Editor. The text of your equations is unchanged. See [Graphics](Graphics#equations).
- **F10 keeps a WordPerfect 6 file a WordPerfect 6 file**, as it already did for `.wp5` files.
- **Merge codes entered from the keyboard** work as before. The menu on Shift-F9 has three more choices, and old merges run unchanged.
- **Formulas in tables that change place keep pointing at their cells.** When you insert or delete a row or column, or move cells, the references in the formulas follow.

### 5.1 functions that were missing and are now there

| Function | Keys | Page |
|---|---|---|
| Footnote and endnote **New Number** and **Options** | **Ctrl-F7**, **1** or **2**, then **3** or **4** | [Footnotes, Endnotes, Headers and Footers](Footnotes-Endnotes-Headers-and-Footers) |
| **Endnote Placement** | **Ctrl-F7**, **3** | same page |
| Move, copy, delete or append a **Tabular Column** or a **Rectangle**; **Append** a Block to a file | **Ctrl-F4** with Block on | [Editing Basics](Editing-Basics) |
| **Move/Copy in Table Edit** (block, row, column) | **Ctrl-F4** in Table Edit | [Tables, Columns and Math](Tables-Columns-and-Math) |
| **Extended search** and replace through headers, footers and notes | **Home**, **F2**; **Home**, **Alt-F2** | [Editing Basics](Editing-Basics) |
| **Look**: next and previous document without leaving Look | **1** and **2** in Look | [Files and Formats](Files-and-Formats) |
| DOS Text **Retrieve (CR/LF to [SRt] in HZone)** | **Ctrl-F5**, **1**, **3** | [Files and Formats](Files-and-Formats) |
| **Print Color** | **Ctrl-F8**, **5** | [Formatting](Formatting) |
| Print options **Multiple Copies Generated by**, **Graphics Quality**, **Text Quality** | **Shift-F7**, **U**, **G**, **T** | same page |

## Work Like: 5.1 or 6.2, difference by difference

*New in 2.0.1:* the program can be started like 5.1 or like 6.2 for one session with the switch `--like 51` or `--like 62`, so that you can keep two icons. See [Two icons: one for 5.1, one for 6.2](Two-Interfaces-One-Program#two-icons-one-for-51-one-for-62).

WordPerfect 5.1 and 6.2 do ten things in two different ways. **Shift-F1**, **O** Work Like (it was **L** before 2.0.11) has one row for each, and two presets:

| Key | What it sets |
|---|---|
| **1** Everything like WordPerfect 5.1 | All rows the 5.1 way. This is how the program starts. |
| **2** Everything like WordPerfect 6.2 | All rows the 6.2 way: the dialog boxes, the Ctrl-letter keys, and the rest. |
| **I** Interface | 5.1 menus, or 6.2 dialog boxes |
| **C** Ctrl-Letter Keys | The few of 5.1, or Ctrl-B, Ctrl-I, Ctrl-X, Ctrl-C, Ctrl-V and the others of 6.2 |
| **M** Macros Recorded as | 5.1 keystrokes, or 6.2 commands |
| **G** Merge Codes Written as | `{FIELD}1~`, or `FIELD(1)` |
| **F** Formula Order | Left to right, or multiplication and division first |
| **D** Formula Results Displayed as | Two decimals (5.00), or as they are (5) |
| **R** Right Mouse Button | The menu bar, or the QuickMenu |
| **A** Auto Code Placement | Codes at the cursor, or at the start of the paragraph or page |
| **N** New Documents Start with | Full justification, or Left |
| **H** Headers and Footers Start with | The margins and font where their code stands, or the Initial Codes only |

Every row is explained in [Setup](Setup#o-work-like). How the pieces fit together is in [Two Interfaces, One Program](Two-Interfaces-One-Program).

## The 6.2 interface

**Shift-F1**, **2** Display, **I** Interface, **2** (or Work Like, **I**) shows every menu as a dialog box over the document, laid out and numbered as in WordPerfect 6.2, with the 6.2 menu bar always on top: File, Edit, View, Layout, Tools, Font, Table, Graphics, Window, Help.

Besides the menus, these are arranged as in 6.2:

- The boxes **Open Document** and **Save Document**, **Search** and **Search and Replace**, **Bookmark**, **Hypertext**, **Counters**, **Text Columns**, **Print Multiple Pages**, **Control Printer**, **Run Merge**, the **Create/Edit Graphics Box** editor, **Graphics Box Styles**, **Speller Setup**, **Edit Supplemental Dictionary**, **Font Setup**, **Color Printing Palette**, **Color Schemes**, **Button Bar Setup**, **Document Summary**, the File Manager's **Sort/Setup** and **Directory Tree**.
- The **Window** box and menu: Minimize, Frame, Maximize, Tile, Cascade, Next, Previous, Move, Size.
- **Print Preview** with its own menus, thumbnails and zoom.
- In the **File** menu, **Revisions** is under **Compare Documents**. In the **Print** box, **O** is Output Options; Booklet is choice **7** of Multiple Pages.

Start at [For WordPerfect 6 Users](For-WordPerfect-6-Users). Every key that differs from 5.1 is in [The 6.2 Interface](The-6.2-Interface).

## Everything from WordPerfect 6

Each of these works in both interfaces. The keys are those of the 5.1 interface.

### Writing and editing

| Feature | Keys (5.1 interface) | Page |
|---|---|---|
| Block with Shift and the cursor keys | **Shift** + cursor key | [Editing Basics](Editing-Basics) |
| Drag a Block to another place with the mouse | drag the Block | [Editing Basics](Editing-Basics) |
| QuickMark: one bookmark set and found with one key | **Ctrl-Q**, **Ctrl-F** | [Editing Basics](Editing-Basics) |
| Search options: backward, case sensitive, whole words, extended, a limit; codes with a value | **F2**, then **Shift-F1**, **F5**, **Shift-F5** | [Editing Basics](Editing-Basics) |
| QuickMenu on the right mouse button | **Shift-F1**, **O**, **R**, **2** | [Editing Basics](Editing-Basics) |
| The table of characters | **Ctrl-V**, **Ctrl-V** | [Editing Basics](Editing-Basics) |
| Any Unicode character: by its number at `Key =` (`U+1E62` is Ṣ), or from the Unicode blocks of the table of characters (not in 6.2) | **Ctrl-V**, `U+1E62`, **Enter** | [Editing Basics](Editing-Basics#special-characters-compose) |
| The Ctrl-letter keys of 6.2 (Ctrl-B, Ctrl-I, Ctrl-U, Ctrl-N, Ctrl-X, Ctrl-C, Ctrl-V, Ctrl-W, Ctrl-A, Ctrl-R, Ctrl-T, Ctrl-P, Ctrl-Y) | **Shift-F1**, **O**, **C**, **2** | [Keyboard Reference](Keyboard-Reference#the-ctrl-letter-keys-of-62) |
| Typing Replaces Blocked Text; Leave Block On After Formatting | **Shift-F1**, **3**, **R** and **L** | [Setup](Setup) |
| Bookmarks with a list: find, find and block, rename, move | **Alt-F5**, **8**, **5** | [Document Information](Document-Information) |
| Hypertext: links to bookmarks, documents, macros and web addresses | **Alt-F5**, **8**, **6** | [Document Information](Document-Information) |
| Hidden Text | **Ctrl-F8**, **6**, **1** | [Formatting](Formatting#hidden-text) |
| Grammar check through a LanguageTool server on your computer (in place of Grammatik) | **Ctrl-F2**, **G** | [Spelling, Thesaurus and Languages](Spelling-Thesaurus-and-Languages) |
| Speller Setup with dictionary chains; a supplemental dictionary with Skip, Replacement and Alternates words | **Ctrl-F2**, **S** and **E** | same page |
| Thesaurus with three columns and a history | **Alt-F1** | same page |
| Outline Edit: move, promote and demote whole families; show levels; hide body text or one family | **Ctrl-O** | [Styles and Outlines](Styles-and-Outlines) |
| Outline styles: Bullets, Headings, Legal, Numbers, Outline, Paragraph | **Shift-F5**, **6**, **9** | same page |

### Formatting

| Feature | Keys (5.1 interface) | Page |
|---|---|---|
| Paragraph margins, first line indent, paragraph spacing | **Shift-F8**, **1**, **P** | [Formatting](Formatting#paragraph-margins) |
| Paragraph and page borders with fills; border, line and fill styles of your own | **Alt-F9**, **7**; **Shift-F8**, **1**, **B** | [Graphics](Graphics) |
| Justification Full, All Lines | **Shift-F8**, **1**, **3**, **5** | [Formatting](Formatting#full-all-lines) |
| Dot Leader Character; End Centering/Alignment | **Shift-F8**, **4**, **T** and **E** | [Formatting](Formatting) |
| Page numbering of 6.2: numbering methods, secondary page, chapter and volume numbers, a page number format | **Shift-F8**, **2**, **6**, **M**, **E**, **C**, **V** | [Formatting](Formatting#page-numbering) |
| Center Pages; the room below headers and above footers | **Shift-F8**, **2**, **G** and **T** | [Formatting](Formatting), [Footnotes, Endnotes, Headers and Footers](Footnotes-Endnotes-Headers-and-Footers) |
| Watermarks A and B | **Shift-F8**, **2**, **W** | [Footnotes, Endnotes, Headers and Footers](Footnotes-Endnotes-Headers-and-Footers#watermarks) |
| Envelope for the letter on the screen, with sizes of your own and a bar code | **Shift-F8**, **2**, **E** | [Formatting](Formatting#envelope) |
| Labels: 37 built-in sheets beside your own definitions | **Shift-F8**, **2**, **7** | [Formatting](Formatting#built-in-label-sheets) |
| Paper Location and Prompt to Load | in Paper Size/Type, Edit | [Formatting](Formatting#location-and-prompt-to-load) |
| Subdivide Page, Double-sided Printing, Delay Codes | **Shift-F8**, **2**, **V**, **L**, **D** | [Formatting](Formatting) |
| Redline Method: Right, and a Redline Character of your choice | **Shift-F8**, **3**, **4** | [Formatting](Formatting#redline-method) |
| Counters | **Shift-F8**, **4**, **N** | [Formatting](Formatting#counters) |
| Insert Filename | **Shift-F8**, **4**, **F** | [Formatting](Formatting#insert-filename) |
| POSTNET Bar Code | **Shift-F8**, **4**, **R** | [Formatting](Formatting#postnet-bar-code) |
| Drop Cap, with its options | **Ctrl-F8**, **6**, **3** | [Formatting](Formatting#drop-cap) |
| Font Setup: initial font, which fonts the lists show, size ratios | **Ctrl-F8**, **6**, **4** | [Formatting](Formatting#font-setup) |
| Color Printing Palettes | **Ctrl-F8**, **6**, **4**, **4** | [Formatting](Formatting#color-printing-palettes) |
| Make It Fit: squeeze or stretch a document to a number of pages | **Shift-F8**, **M** | [Formatting](Formatting#make-it-fit) |
| QuickFormat: copy the format of one piece of text to others | **Shift-F8**, **Q** | [Formatting](Formatting#quickformat) |
| Styles of 6.2: Paragraph, Character, Open and Outline types, Based On, a personal and a shared library | **Alt-F8** | [Styles and Outlines](Styles-and-Outlines) |
| Auto Code Placement | **Shift-F1**, **O**, **A** | [Setup](Setup#o-work-like) |

### Columns and tables

| Feature | Keys (5.1 interface) | Page |
|---|---|---|
| Balanced newspaper columns | **Alt-F7**, **1**, **3**, **1**, **4** | [Tables, Columns and Math](Tables-Columns-and-Math#balanced-newspaper-columns) |
| Column borders | **Alt-F9**, **7**, **3** | [Tables, Columns and Math](Tables-Columns-and-Math#column-borders) |
| More than a hundred functions in formulas (SUM, AVE, IF, PMT, DATE, LOOKUP …) | Table Edit, **5** Math, **7** Functions | [Tables, Columns and Math](Tables-Columns-and-Math) |
| Names for cells, columns, rows and tables; references to other tables | Table Edit, **5**, **8** Names | same page |
| Data Fill: continue a series | Table Edit, **5**, **9** Fill | same page |
| Point Mode: build a formula by pointing at cells | in Table Edit, while typing a formula | same page |
| Floating cells: a formula in ordinary text | **Alt-F7**, **3**, **5** (outside a table) | same page |
| Number types (currency, percent, date and others) for a cell, a column or the table | Table Edit, **2** Format | same page |
| Text attributes of cells and columns, lock a cell, ignore a cell when calculating, vertical alignment, decimal alignment, fixed column width, row height and row margins | Table Edit, **2** Format | same page |
| Join two tables, split a table, make a table from text | see the page | same page |
| Line colours, fill styles, a default line and a border for the whole table | Table Edit, **3** Lines | same page |
| Formula recognition while typing in a cell | Table Edit, **6** Options | same page |
| Formula order and how results are shown | **Shift-F1**, **O**, **F** and **D** | [Setup](Setup#o-work-like) |
| Spreadsheet files of Lotus 1-2-3, Quattro Pro and old Excel, and DIF files | **Ctrl-F5**, **5**; **Shift-F10** | [Spreadsheets](Spreadsheets) |

### Graphics

| Feature | Keys (5.1 interface) | Page |
|---|---|---|
| What 6.2 adds to a box: text flow and contour, Attach To, border and fill of one box, caption and content options | in the Definition screen of a box | [Graphics](Graphics) |
| Box styles: Button, Watermark Image, Inline Equation and styles of your own | **Alt-F9**, **8** | [Graphics](Graphics) |
| Move and size a box with the mouse | click the box, drag it or a handle | [Graphics](Graphics) |
| Image editor: brightness, contrast, fill | in the Definition screen, Edit | [Graphics](Graphics) |
| Graphics lines with line styles, colours and spacing | **Alt-F9**, **5** | [Graphics](Graphics) |
| The Equation Editor with its palettes | **Alt-F9**, **6** | [Graphics](Graphics#equations) |
| Some thirty built-in pictures | **F5** at the Filename prompt of a box | [Graphics](Graphics#built-in-pictures) |
| Old picture formats: PCX, TIFF, TGA, CGM, WMF, HPGL, DXF, EPS (its preview) | as any picture | [Graphics](Graphics#older-picture-formats) |

### Merge and macros

| Feature | Keys (5.1 interface) | Page |
|---|---|---|
| The merge of WordPerfect 6: form files and data files, data in a table, named fields, the Run Merge box with record selection, envelopes and blank-field handling | **Shift-F9**; **Ctrl-F9**, **R** | [Merge and Sort](Merge-and-Sort) |
| The merge commands of 6.x beside those of 5.1 | **Shift-F9**, **6** More | same page |
| The macro language of WordPerfect 6: macros are played, recorded, edited and compiled; a converter for 5.1 macros | **Alt-F10**, **Ctrl-F10** | [WordPerfect 6 Macros](WordPerfect-6-Macros) |
| Sort: an order for each key (6.2 interface) | **Ctrl-F9**, **2** | [Merge and Sort](Merge-and-Sort) |

### The screen

| Feature | Keys (5.1 interface) | Page |
|---|---|---|
| Page Mode: write on the page as it prints | **Ctrl-F3**, **4** | [Screen Views and Bars](Screen-Views-and-Bars) |
| Graphics Mode: the real fonts without the paper | **Ctrl-F3**, **5** | same page |
| Zoom in both modes | in those modes, **Ctrl-F3** | same page |
| Button Bar, with Button Bar Setup: bars of your own, on any side | **Shift-F1**, **2**, **B** and **P** | same page |
| Ribbon, Outline Bar, Ruler, vertical and horizontal scroll bars | **Shift-F1**, **2**, **N**, **O**, **U**, **V**, **H** | same page |
| Framed windows; Tile and Cascade | **Shift-F1**, **2**, **W**; **Alt-=**, Edit | same page |
| Color schemes with names | **Shift-F1**, **2**, **1**, **5** | [Setup](Setup) |
| Window Margin: room between the text and the edge of the window (not in 6.2) | **Shift-F1**, **2**, **G** | [Setup](Setup) |

### Files

| Feature | Keys (5.1 interface) | Page |
|---|---|---|
| QuickFinder: find documents by their words, with an index or without one, by date and by part of the document | **F5**, Enter, **F4** | [QuickFinder, QuickList and Templates](QuickFinder-QuickList-and-Templates) |
| QuickList: names for your folders | **F5**, Enter, **F6** | same page |
| Templates: Letter, Memo and Fax Cover Sheet, filled in with your personal information; your own | **Alt-=**, File, Template | same page |
| List Files: sort and setup, descriptive names, the directory tree, Print List | **Shift-F1**, **F8**, **Shift-F7** in List Files | [Files and Formats](Files-and-Formats) |
| New, Open as Copy, Exit All Docs | **Alt-=**, File | [Files and Formats](Files-and-Formats) |
| Document summary with descriptive name and type, Extract, and a summary asked for on Save | **Shift-F8**, **3**, **5** | [Document Information](Document-Information) |

### Printing

| Feature | Keys (5.1 interface) | Page |
|---|---|---|
| Booklet printing; the binding offset follows the bound edge | **Shift-F7**, **O** and **B** | [Printing, View Document and PDF](Printing-View-Document-and-PDF) |
| Print Job Graphically; Collate Copies | **Shift-F7**, **J** and **L** | same page |
| Printer Properties: the printer's own dialog for trays and bins | **Shift-F7**, **R** | same page |
| Control Printer shows the print queue of your system: cancel, stop and release jobs | **Shift-F7**, **4** | same page |
| Multiple Pages: odd or even pages, the summary, last page first; by chapter, volume or secondary page number (6.2 interface) | **Shift-F7**, **5** | same page |
| View Document with thumbnails, zoom on an area, select an area | **Shift-F7**, **6** | same page |

### Help

| Feature | Keys (5.1 interface) | Page |
|---|---|---|
| Help inside a menu or box | **F1** in the menu | [Help, How Do I and Coaches](Help-How-Do-I-and-Coaches) |
| What's New, Glossary, Keystrokes, Error Messages, Macros, System Information | **F1**, then **1** to **6** | same page |
| How Do I: a list of tasks that presses the keys | **Alt-=**, Help, How Do I | same page |
| Coaches: lessons, step by step, in your own document; the Tutorial | **Alt-=**, Help, Coaches or Tutorial | same page |

## Files

| What | Details | Page |
|---|---|---|
| **WordPerfect 6 files are written** | Ctrl-F5, 3, 9 More, 3; or a name ending in `.wpd`. The files were opened and checked in WordPerfect 6.2 for DOS. When a file cannot keep something, the Replace question and the status line say what. | [Files and Formats](Files-and-Formats) |
| **WordPerfect 6 files are read far more completely** | Tab settings, hidden text, watermarks, notes, comments, page numbering with chapters and volumes, counters, columns, borders, drop caps, bar codes, bookmarks, hypertext, merge codes, tables with formulas and number types, graphics boxes with their pictures, graphics lines, styles, outline numbers, the document summary. | [Files and Formats](Files-and-Formats) |
| **Merge files and macros of WordPerfect 6** | Form and data files of 6.x are read and written with their merge codes. Macros of 6.x for DOS are played from their own files. | [Merge and Sort](Merge-and-Sort), [WordPerfect 6 Macros](WordPerfect-6-Macros) |
| **WordPerfect 5.1 files checked in WordPerfect** | Files written here were opened in WordPerfect 6.2 for DOS (which reads 5.1 files) and corrected: hard tabs, notes, word and letter spacing, printer commands, tables of authorities. Print colour, note options, new note numbers and endnote placement are now kept in `.wp5` files. | [Files and Formats](Files-and-Formats) |
| **Old spreadsheets, pictures and word processors** | Lotus 1-2-3, Quattro Pro, Excel 2 to 2003, DIF and SYLK files open as tables. PCX, TIFF, TGA, CGM, WMF, HPGL, DXF and EPS pictures. Microsoft Works, Windows Write, Ami Pro, XyWrite, old Word for DOS. | [Files and Formats](Files-and-Formats) |
| **Default Save Format** can be WordPerfect 6 | Shift-F1, 3, F. | [Setup](Setup) |
| **OpenDocument and RTF** keep more | Print colour, note numbering, paragraph and page borders, drop caps. Checked with LibreOffice. | [Files and Formats](Files-and-Formats) |
| **Built-in PDF writer** | Fonts are stored in the file, cut down to the characters used. Always used on Linux; on Windows when "Microsoft Print to PDF" is missing or when you ask for it. | [Printing, View Document and PDF](Printing-View-Document-and-PDF) |
| **Printing on Linux** | Through CUPS (`lp`). Never run against a real print queue. | same page |

## Corrections to earlier versions

- **Passwords in 5.1 files.** Version 1.7.0 protected `.wp5` files in a way WordPerfect did not accept. Version 2 writes them correctly. Files protected by 1.7.0 still open here with their password; save them again to make them right. A WordPerfect 6 file is written without a password. See [Files and Formats](Files-and-Formats).
- **Overstrike works as in 5.1.** View Document, print and PDF showed only one character of an overstrike. Now all characters print on top of each other. The Overstrike prompt takes attributes (F6, F8, Ctrl-F8), so a character can be a subscript or bold on its own: `[Ovrstk:[SUBSCPT][BOLD].[bold][subscpt]H]` is an H with a dot below. WordPerfect 5.1 and 6 files keep the code with its attributes in both directions; before, an overstrike of a 5.1 file came in as loose characters. Search finds a certain overstrike (Shift-F5 at the search prompt). New: Convert to a single character (`Ḥ`), and Word gets that character or an `EQ \o` field. See [Formatting](Formatting#overstrike).
- A larger font in a line no longer prints into the line above.
- A header, footer or note you were editing is no longer lost when you leave a Format menu inside it with F7.
- **List Files remembers Short or Long Display.** **5** Short/Long Display holds for the next list and is the default at the next start, as in 5.1. See [Files and Formats](Files-and-Formats).

## Not tested on the real thing

So that you know what to check yourself:

- Nothing was tried in Microsoft Word. Word files were checked with LibreOffice and by reading the files.
- WordPerfect 5.1 itself was not run. The 5.1 and 6 files, the merge files and the macros were checked in WordPerfect 6.2 for DOS. WordPerfect for Windows was not tried.
- Grammar checking was never run against a real LanguageTool server.
- Printing on Linux was never run on a Linux print queue. On Windows only "Microsoft Print to PDF" was used, not a physical printer. Trays, bins, duplex units and label sheets were never fed.
- The macOS code for the new print features was not compiled or run by the authors of this version.
- Files of WordPerfect 6 that are protected with a password were not tried.
- The old spreadsheet, picture and word-processor formats were tested with files made for the tests and with the few real files at hand, not with a large collection.

What WordPerfect 6.2 has and this program does not is listed in [For WordPerfect 6 Users](For-WordPerfect-6-Users#not-here). The list of open items is in the project's `docs/TODO.md`.
