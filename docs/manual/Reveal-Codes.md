# Reveal Codes

Reveal Codes is the heart of the program, exactly as in WordPerfect 5.1. It shows you the hidden **codes** that control how your text looks, and lets you change or delete them directly.

The keys on this page are those of the 5.1 interface. Where the 6.2 interface differs, its keys are given as *6.2 interface: …*; the complete list is in [The 6.2 Interface](The-6.2-Interface). Reveal Codes itself looks and works the same in both.

## What codes are

When you press **F6** to start bold, the program does not change the letters. It puts an invisible **code** into the text: **[BOLD]** where bold starts, and **[bold]** where it ends. In the same way, a margin change, a tab, a page break, a footnote or a font change is a code at a certain place in the text. Everything after a code is affected by it, until the next code of the same kind.

On the normal screen you see only the result (for example bold letters). In Reveal Codes you see the codes themselves.

## Opening and closing Reveal Codes

Press **F11** or **Alt-F3**. The screen is split:

- the **upper part** shows the text as usual, with the status line below it;
- a **bar** across the screen separates the two parts. It looks as in 5.1: a solid bar on which every tab stop is a small triangle **▲**, and the left and right margins are **[** and **]**. Where a margin stands on a tab stop, it is shown as **{** or **}** instead. A centre, right or decimal tab stop is shown as **C**, **R** or **D**. The bar always shows the margins and tabs that are in force where the cursor is;
- the **lower part** shows the same text with all codes, for example:

```
Dear [BOLD]Mr Smith[bold],[HRt]
[HRt]
thank you for your letter of [Date:3 1, 4].[SRt]
```

The cursor in the lower part is a highlighted bar. It moves together with the cursor in the upper part.

When the bar is on a character that is not a plain letter, digit or sign of the keyboard (Ā, é, €, an Arabic letter …), Reveal Codes shows its number, as 5.1 does: `[Ā:1,92]` is character 92 of character set 1 of the WordPerfect character set — the number you type at **Ctrl-2** (Compose) to make it. A character the WordPerfect character set does not have shows its Unicode number instead, with a comma like the set and number: `[Ḥ:U,1E24]`. Compose takes it as `U,1E24` or as `U+1E24`. Away from the bar the character is shown as it is.

As long as Reveal Codes is open, the bottom line of the screen says `Press Reveal Codes to restore screen`, and the menus, questions and messages of a key take the place of the status line, right above the bar, as in 5.1. A menu that fills the screen covers it all, and so do Table Edit, the Speller, the Thesaurus and Sort; the split screen is there again when you leave them. *6.2 interface: the menus are boxes, the status line stays at the bottom, and there is no such line.*

Press **F11** or **Alt-F3** again to close Reveal Codes.

The size of the lower part is set in **Shift-F1**, **2** Display, **6** Reveal Codes Window Size (standard: 10 lines on a 25-line screen). For the time being you can also move the bar with **Ctrl-F3**, **1**: type the number of lines the text above it is to have, or press **↑** or **↓** until the bar is where you want it, then **Enter**. This holds until you set the window size in Setup or leave the program.

*6.2 interface: **Shift-F1**, **2** Display, **3** Screen Setup, **5** Reveal Codes Window Size.*

Reveal Codes stays as it is when you leave a document with **F7** and go on in the program: open before, open for the next document. It is closed when the program starts.

It is one switch for all documents, as in 5.1: opened or closed in Doc 1, it is the same in Doc 2. *6.2 interface: each document has its own; a new one starts as the one before it, as in 6.2.* A footnote, header or box text opened from a document has it as the document has; what you change there does not change the document's (*6.2 interface: in a note, header or footer it does, as in 6.2*).

## Working in Reveal Codes

You can type and edit normally while Reveal Codes is open. The arrow keys move over the codes one by one: a code counts as one position. With Reveal Codes closed, the 5.1 interface still needs one press of **←** or **→** for each attribute code (`[BOLD]`, `[bold]` …), as in 5.1: the cursor stays where it is, only the number behind Pos changes. The 6.2 interface passes them together with the character, and rests behind the character, in front of the codes.

### Deleting a code

1. Open Reveal Codes (F11).
2. Move the cursor so that the highlighted bar is **on** the code.
3. Press **Del**. (Or put the cursor just after the code and press **Backspace**.)

The code disappears and the text changes at once. For example, deleting [BOLD] (or [bold]) removes the bold from that passage.

In Reveal Codes the code is deleted without a question, because you can see what you are deleting. On the normal screen the program asks first, for example `Delete [BOLD]? No (Yes)`.

If you deleted a code by mistake, press **Ctrl-Z** (Undo), or **Esc** for Undelete.

### Changing a code

To change a setting, it is usually best to delete the old code and insert a new one. For example, to change the left and right margins of a letter:

1. Open Reveal Codes and find the **[L/R Mar:…]** code.
2. Put the cursor on it and press **Del**.
3. Press **Shift-F8**, **1** Line, **7** Margins, and type the new values.

*6.2 interface: **Shift-F8**, **2** Margins.*

Many codes that contain text, such as footnotes, headers, footers and comments, are edited with their own key (for example **Ctrl-F7**, **1**, **2** Edit for a footnote).

### Double-click a code

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | Double-click the code in the lower part with the mouse |
| 6.2 | The same |

A double-click on a code opens the menu that sets it, so you do not have to remember where the setting is.

1. Open Reveal Codes (**F11**).
2. Double-click the code in the lower part.
3. The menu opens, with the cursor right behind the code, so that the new setting takes the place of the old one. Make the setting and leave the menu with **F7**.

| Double-click on | Opens |
|---|---|
| [L/R Mar], [Ln Spacing], [Just], [Tab Set], [Hyph On], [HZone], [Ln Height], [Ln Num] | Format: Line |
| [W/O On] | Format: Line (6.2 interface: Other Format) |
| [T/B Mar], [Center Pg], [Pg Num], [Pg Numbering], [Pg Num Style], [Suppress], [Force], [Paper Sz/Typ], [Subdivide Page], [Dbl-Sided Print] | Format: Page |
| An attribute code such as [BOLD], or [Font] | The Font menu |
| [Color] | Print Color |
| [Drop Cap], [Drop Cap Def] | The Drop Cap menu |
| [Para Border], [Page Border] | The border screen for the paragraph or the page |
| [Col Border] | The Column Border box |
| [Lft Mar Adj], [Rgt Mar Adj], [First Ln Ind], [Para Spacing] | Format: Paragraph Margins (6.2 interface: Margin Format) |
| [End Cntr/Align], [Dot Lead Char] | Format: Other (6.2 interface: the Dot Leader Character opens Character Format) |
| [Bar Code] | The POSTNET Bar Code prompt, with the digits of the code |
| [Count Set], [Count Inc], [Count Dec], [Count Meth], [Count Disp] | Counters, standing on the counter of the code |
| [Filename] | The Insert Filename choices |
| [Brdr Opt] | Border Options |
| [Adv] | The Advance menu |
| [Kern], [Wrd/Ltr Spacing], [Just Lim], [Leading Adj], [Ptr Cmnd], [Bline] | Format: Printer Functions (6.2 interface: [Bline] opens Document Format) |
| [Cndl EOP], [Decml/Algn Char], [Lang], [Undrln] | Format: Other (6.2 interface: Decimal/Align Character opens Character Format) |
| [Ovrstk] | Edit Overstrike, for this overstrike |
| [Binding Width] | The Print screen (Binding Offset) |
| [Ftn Opt], [End Opt] | Footnote Options, Endnote Options |
| [New Ftn Num], [New End Num] | The New Number prompt |
| [Endnote Placement] | The Endnote Placement question |
| [Tbl Def], [Row], [Cell] and the other table codes (cell format, number type, formula, table name, [Tbl Off]) | Table Edit |
| A floating cell | The `Floating cell formula:` prompt |
| [Header], [Footer], [Watermark], [Footnote], [Endnote], [Comment] | The text of the code, for editing; leave with **F7** |
| A special character (any beyond the plain letters, digits and signs; under the cursor it shows its number, as `[ä:1,31]`) | The table of characters, with this character selected. **Enter** on another one, or a double-click on it, puts that one in its place; **Esc** leaves the text as it was |
| [Delay] | The codes that wait in it, on the Delay Codes screen; leave with **F7** |

A single click only puts the cursor on the code.

For codes without a menu, such as [Bookmark], [Index], a hard tab or [Block Pro], the status line says `This code has no dialog — delete it and insert it again to change it`.

### Following a link

In Reveal Codes, with the cursor on a **[Link:…]** code, press **Enter** to open the link (a web address, an e-mail address, or a bookmark in the document). On the normal screen, use **Ctrl + click**, or **Ctrl-F5**, **8**, **4** (Open Link at Cursor). See [Document Information](Document-Information).

### Arabic and Hebrew

For right-to-left text, Reveal Codes shows the letters in the order they were typed, unjoined, just as it shows all other codes. The upper part shows them right to left and joined.

## Where to put a code

Codes take effect from where they are. Some practical rules, as in 5.1:

- Put format codes for the whole document at the very beginning. **Home**, **Home**, **Home**, **Up** goes to the beginning, before all codes. Even better: put them into the document's **Initial Codes** (**Shift-F8**, **3** Document, **2** Initial Codes; *6.2 interface: **Shift-F8**, **4** Document, **1** Document Initial Codes*), so they cannot be deleted by accident.
- Line formats (margins, spacing, justification, tabs) should be at the start of a paragraph.
- Page formats (top/bottom margins, paper size, headers) should be at the top of the page.

With row **A** Auto Code Placement of [Work Like](Setup#o-work-like) set to 6.2, the program does this for you: it moves a new paragraph code to the start of the paragraph and a new page code to the top of the page, and replaces a code of the same kind that already stands there.

## Codes reference

The tables list every code that Reveal Codes can show, with its name exactly as on the screen. Codes in pairs (on and off) are shown with the "on" code in capitals and the "off" code in lowercase, for example **[BOLD]** … **[bold]**. The values after the colon are examples: they change with your settings. Codes of features that come from WordPerfect 6 are marked *(6)*.

Each group gives the keys of both interfaces in its heading line.

### Text and line endings

*Keys: typing, and the keys named in the table; the same in both interfaces.*

| Code | Meaning | Made by |
|---|---|---|
| [HRt] | Hard return (end of paragraph) | **Enter** |
| [SRt] | Soft return (a line ends by itself) | word wrap |
| [HPg] | Hard page break | **Ctrl-Enter** |
| [SPg] | Soft page break (a page ends by itself) | pagination |
| [HRt-SPg] | A hard return that also ends a page | pagination |
| [ISRt] | Invisible soft return | **Home**, **Enter** |
| [ ] | Hard space | **Home**, **Space** |
| [-] | A hyphen character, as you type it | **-** |
| - | Hard hyphen or soft hyphen: both are shown as a plain hyphen without brackets | **Home**, **-** / **Ctrl-minus** |
| [/] | Cancel hyphenation of the next word | **Home**, **/** |
| [Tab] | Tab | **Tab** |
| [Cntr Tab] [Rgt Tab] [Dec Tab] | A tab that lands on a centre, right or decimal tab stop. [Dec Tab] is also made by Tab Align | **Tab**; **Ctrl-F6** |
| [TAB] [CNTR TAB] [RGT TAB] [DEC TAB] | Hard tabs (left, centre, right, decimal) | **Home**, **Tab** / **Home**, **Shift-F6** / **Home**, **Alt-F6** / **Home**, **Ctrl-F6** |
| [→Indent] | Indent | **F4** |
| [→Indent←] | Indent from both sides | **Shift-F4** |
| [←Mar Rel] | Margin release | **Shift-Tab** |
| [Center] | Centred line | **Shift-F6** |
| [Flsh Rgt] | Flush right | **Alt-F6** |
| [Dot Flsh Rgt] | Flush right with dot leader | **Alt-F6** twice |
| [Dot Center] | Centred with dot leader (5.1 shows it as [Center]) | **Shift-F6** twice |
| [Block] | Where the Block starts, while Block is on. It is not a code in the document. | **Alt-F4** or **F12** |

### Attributes and fonts

*5.1 interface: **Ctrl-F8**, **F6**, **F8**. 6.2 interface: **Ctrl-F8** (the Font box), **F6**, **F8**.*

| Code | Meaning |
|---|---|
| [BOLD] [bold] | Bold |
| [UND] [und] | Underline |
| [DBL UND] [dbl und] | Double underline |
| [ITALC] [italc] | Italics |
| [OUTLN] [outln] | Outline |
| [SHADW] [shadw] | Shadow |
| [SM CAP] [sm cap] | Small capitals |
| [REDLN] [redln] | Redline |
| [STKOUT] [stkout] | Strikeout |
| [SUPRSCPT] [suprscpt] | Superscript |
| [SUBSCPT] [subscpt] | Subscript |
| [FINE] [fine], [SMALL] [small] | Fine, small print |
| [LARGE] [large], [VRY LARGE] [vry large], [EXT LARGE] [ext large] | Large, very large, extra large print |
| [HIDDEN] [hidden] | Hidden Text *(6)* (5.1: **Ctrl-F8**, **6**, **1**; 6.2: **Font**, **Hidden Text** on the menu bar) |
| [Font:Times New Roman 12pt] | Base font change (5.1: **Ctrl-F8**, **4**; 6.2: **Ctrl-F8**, **1**) |
| [Color:Red] | Print Color for the text that follows (5.1: **Ctrl-F8**, **5**; 6.2: **Ctrl-F8**, **C** Color..., or **Font**, **Print Color** on the menu bar) |
| [Num Form:Old Style] [Num Form:Lining,Tabular] [Num Form:Default] | Number Form *(an addition of this program)*: which figures of the font print from here on (5.1: **Ctrl-F8**, **6**, **5**; 6.2: **Font**, **Number Form...** on the menu bar). See [Formatting](Formatting) |
| [Drop Cap:3] [Drop Cap:3,Margin] | Drop Cap *(6)*: the first letter of the paragraph is 3 lines high, in the text or in the margin (5.1: **Ctrl-F8**, **6**, **3**; 6.2: **Shift-F8**, **6**, **8** Drop Cap, or **Font**, **Drop Cap** on the menu bar) |
| [Drop Cap Def:BOLD] [Drop Cap Def:2 Chars;Arial;BOLD;50% in Margin;No Wrap] | Drop Cap options *(6)*: what differs from a plain drop cap (characters or First Word, font, attributes, percent in the margin, no wrap). `Default` when nothing differs. (5.1: **Ctrl-F8**, **6**, **3**, **5**) |

### Line format

*5.1 interface: **Shift-F8**, **1** Line. 6.2 interface: **Shift-F8**, **1** Line; the margins and paragraph margins are in **Shift-F8**, **2** Margins.*

| Code | Meaning |
|---|---|
| [Hyph On] [Hyph Off] | Hyphenation on / off |
| [HZone:10%,4%] | Hyphenation zone |
| [Just:Left] [Just:Center] [Just:Right] [Just:Full] [Just:Full, All Lines] | Justification; Full, All Lines *(6)* stretches the last line of a paragraph too |
| [Ln Height:Auto] [Ln Height:0.2"] | Line height |
| [Ln Num:On] [Ln Num:Off] | Line numbering |
| [Ln Spacing:2] [Ln Spacing:1.5] | Line spacing |
| [L/R Mar:1",1"] | Left and right margins |
| [Lft Mar Adj:0.5"] [Rgt Mar Adj:0.5"] | Paragraph margins *(6)*: added to the left and the right margin (5.1: **Shift-F8**, **1**, **P**) |
| [First Ln Ind:0.3"] | First line indent *(6)* of every paragraph |
| [Para Spacing:1.5] | Paragraph spacing *(6)*: lines from one paragraph to the next |
| [Tab Set:Rel; -1", every 0.5"] [Tab Set:Abs; 1,2.5C,4R.] | Tab stops: relative or absolute, then evenly spaced stops, or a list of up to eight stops in inches (C centre, R right, D decimal, a dot for a dot leader) |
| [W/O On] [W/O Off] | Widow/orphan protection |
| [Para Border:Single] [Para Border:Single;Fill 25%] [Para Border:Off] | Paragraph border *(6)* on, with its line style and fill, and off (5.1: **Shift-F8**, **1**, **B** or **Alt-F9**, **7**, **1**; 6.2: **Shift-F8**, **1**, **5** or **Alt-F9**, **3**, **1**) |
| [Para Border:L Single,R None,T Thick,B Thick;Fill Dots;Round;Shadow] | A customized border *(6)*: the line of each side (left, right, top, bottom), the fill style, round corners, a shadow. A line with a colour shows it after the style: `Dashed,Red` |

### Page format

*5.1 interface: **Shift-F8**, **2** Page. 6.2 interface: **Shift-F8**, **3** Page; headers, footers, watermarks and the header and footer distance are in **Shift-F8**, **5** Header/Footer/Watermark.*

| Code | Meaning |
|---|---|
| [Center Pg] | Centre this page top to bottom |
| [Cntr Pgs:On] [Cntr Pgs:Off] | Center Pages *(6)*: every page from here is centred, until Off |
| [Header Sep:0.5"] [Footer Sep:0.3"] | The room below headers and above footers *(6)* |
| [Force:Odd] [Force:Even] | Force odd / even page number |
| [Header A:Every page;text] [Header B:…] [Footer A:…] [Footer B:…] | Header or footer, with how often it is printed and the start of its text |
| [Header A:Discontinue] | The header or footer ends here |
| [Watermark A:Every page;text] [Watermark B:…] | Watermark *(6)* |
| [T/B Mar:1",1"] | Top and bottom margins |
| [Pg Num:5] [Pg Num:iv] | New page number, in Arabic or Roman numerals |
| [Pg Num Style:Page ^B] | Page number style (`^B` stands for the number) |
| [Insert Pg Num:^B] | The page number inserted in the text (5.1: **Shift-F8**, **2**, **6**, **3**; 6.2: **Shift-F8**, **3**, **1**, **7**) |
| [Pg Num Meth:Uppercase Roman] | How the page number is written *(6)*: Numbers, Lowercase Letters, Uppercase Letters, Lowercase Roman, Uppercase Roman |
| [Pg Num Set:2] | New page number set in the Set Page Number box of 6.2 *(6)* (**Shift-F8**, **3**, **1**, **2**); the 5.1 menu writes [Pg Num:2] |
| [Pg Num Inc] [Pg Num Dec] [Pg Num Disp] | The page number one more, one less, shown in the text *(6)* |
| [Sec Pg Num Set:3] [Sec Pg Num Meth:Uppercase Roman] [Sec Pg Num Inc] [Sec Pg Num Dec] [Sec Pg Num Disp] | The secondary page number *(6)*: new number, how it is written, one more, one less, shown in the text (5.1: **Shift-F8**, **2**, **6**, **E**) |
| [Chap Num Set:2] [Chap Num Meth:Uppercase Roman] [Chap Num Inc] [Chap Num Dec] [Chap Num Disp] | The same for the chapter number *(6)* (5.1: **Shift-F8**, **2**, **6**, **C**) |
| [Vol Num Set:1] [Vol Num Meth:Uppercase Roman] [Vol Num Inc] [Vol Num Dec] [Vol Num Disp] | The same for the volume number *(6)* (5.1: **Shift-F8**, **2**, **6**, **V**) |
| [Pg Numbering:Bottom Center] | Page number position: Top Left, Top Center, Top Right, Alternating Top, Bottom Left, Bottom Center, Bottom Right, Alternating Bottom, or None |
| [Paper Sz/Typ:8.5" x 11",Standard] | Paper size and type (Labels for a label sheet) |
| [Suppress:PgNum,HA,HB,FA,FB] | Suppress on this page: the page number (PgNum), or print it at the bottom centre (Pg BC), headers A and B, footers A and B, and the watermarks WA and WB *(6)* |
| [Page Border:Single] [Page Border:Off] | Page border *(6)* on and off, written like [Para Border] (also **Alt-F9**, **7**, **2**; 6.2: **Alt-F9**, **3**, **2**) |
| [Subdivide Page:2,1] [Subdivide Page:Off] | Subdivide Page *(6)*: the sheet is divided into 2 columns and 1 row of small pages |
| [Dbl-Sided Print:Long Edge] | Double-sided printing *(6)*: None, Long Edge or Short Edge |
| [Binding Width:0.5"] | Binding offset set on the Print menu (**Shift-F7**, **B** in both interfaces) |
| [Delay:1] | Delay Codes *(6)*: the codes held inside take effect 1 page later |

### Other format

*5.1 interface: **Shift-F8**, **4** Other. 6.2 interface: **Shift-F8**, **7** Other; the decimal character, overstrike, dot leader and counters are in **Shift-F8**, **6** Character.*

| Code | Meaning |
|---|---|
| [AdvUp:0.5"] [AdvDn:…] [AdvToLn:…] [AdvLft:…] [AdvRgt:…] [AdvToPos:…] | Advance |
| [Cndl EOP:3] | Conditional end of page (keep 3 lines together) |
| [Block Pro:On] [Block Pro:Off] | Block protect (**Alt-F4**, then **Shift-F8**) |
| [Decml/Algn Char:.,,] | Decimal/align character and thousands' separator |
| [Lang:DE] | Language of the following text |
| [Ovrstk:e´] | Overstrike: the characters printed on top of each other. Attribute codes inside it show as they do in the text: `[Ovrstk:[SUBSCPT][BOLD].[bold][subscpt]H]` is an H with a bold dot below. |
| [Kern:On] [Ptr Cmnd:…] [Wrd/Ltr Spacing:Normal,Normal] [Wrd/Ltr Spacing:80% of Optimal,Optimal] [Just Lim:60,400] [Just Lim:60,Unl] [Bline:On] [Leading Adj:0",0"] | Printer functions |
| [Undrln:Spaces,Tabs] | Whether spaces and tabs are underlined |
| [Brdr Opt] | Border options |
| [End Cntr/Align] | End of centering or alignment *(6)*: the text after it goes on from where the centred or aligned text ended (5.1: **Shift-F8**, **4**, **E**; 6.2: **Shift-F8**, **7**, **4**) |
| [Dot Lead Char:-,1] | Dot leader character *(6)* and the spaces between two (5.1: **Shift-F8**, **4**, **T**; 6.2: **Shift-F8**, **6**, **3**) |
| [Bar Code:12345] | POSTNET bar code *(6)* of the ZIP code, printed as tall and short bars; blank room on the text screen (5.1: **Shift-F8**, **4**, **R**; 6.2: **Shift-F8**, **7**, **8**; also made by Envelope) |
| [Count Set:Rule;Start Lev 1;4] [Count Inc:Rule;Lev 1] [Count Dec:Rule;Lev 1] [Count Meth:Rule;Lev 1;Uppercase Roman] [Count Disp:Rule;Lev 1] | Counter *(6)*: set, raise, lower, numbering method, the number shown in the text. The system counters (Figure Box …) are the box numbers (5.1: **Shift-F8**, **4**, **N**; 6.2: **Shift-F8**, **6**, **4**) |
| [Filename] [Filename;Path] | The name of the document's file *(6)*, alone or with its folder, shown in the text (5.1: **Shift-F8**, **4**, **F**; 6.2: **Shift-F8**, **7**, **5**) |

### Notes, comments, dates

*Keys: **Ctrl-F7** for notes in both interfaces (6.2: **3** is Endnote, **4** Endnote Placement); **Ctrl-F5**, **4** for comments (6.2 also **Ctrl-F7**, **2**); **Shift-F5** for the date.*

| Code | Meaning |
|---|---|
| [Footnote:1;[Note Num]text] | Footnote, with its number and the start of its text |
| [Endnote:1;[Note Num]text] | Endnote |
| [New Ftn Num:5] [New End Num:5] | New footnote or endnote number |
| [Ftn Opt] [End Opt] | Footnote or endnote options |
| [Endnote Placement] | The endnotes so far are printed here |
| [Comment] | Document comment (shown in a box on screen, never printed) |
| [Date:3 1, 4] | Date code (shows the current date in the date format) |

### Tables, columns, math

*Keys: **Alt-F7** in both interfaces (inside a table: 5.1 Table Edit; 6.2 the Columns/Tables box, **Alt-F11** Table Edit); column borders 5.1: **Alt-F9**, **7**, **3**; 6.2: **Alt-F9**, **3**, **3**.*

| Code | Meaning |
|---|---|
| [Tbl Def:I;3,2.17",2.17",2.17"] | Table definition: the number of columns and their widths |
| [Row] [Cell] | Start of a table row / cell |
| [Tbl Off] | End of a table |
| [Join:2x1] | Joined cells (columns x rows) |
| [Tbl Opt:Hdr 1;Pos Center;Gray 20%] | Table options that differ from the standard: header rows, spacing, negative numbers in parentheses, position, shading |
| [Cell Lines:Left Double;Shade On] | Lines and shading of a cell |
| [Cell Opt:Lock;Ignore;Center] | Cell options: Lock, Ignore (when calculating), vertical alignment |
| [Cell Attr:Bold;Dec Align] | Text attributes of a cell *(6)*; its decimal alignment when it differs from its column |
| [Col Fmt:Italic;Dec Align;Fixed Width] | Text attributes, decimal alignment and its position, fixed width of a column *(6)* (in the column's first cell) |
| [Row Fmt:Hgt 0.5";Single Line] | Fixed height, single line and margins of a row *(6)* (in the row's first cell) |
| [Cell Look:Left Dashed FF0000;Fill 10%] | Lines with a colour or a style beyond the seven, and fills with colours, patterns and gradients *(6)* |
| [Tbl Look:Line Dashed FF0000;Border Thick;Fill 10%] | Default line, border and fill of a whole table *(6)*; it stands in the first cell |
| [Num Type:…] [Col Num Type:…] [Tbl Num Type:…] | Number type *(6)* of a cell, a column or the table |
| [Formula:1+1] | A table formula |
| [Value:…] | The calculated value of a cell |
| [Name:Total] [Name:Total;Column] [Name:Total;Row] [Name:Total;Table] [Name:Total;Block 2x3] | A name *(6)* for a table cell, column, row, table or block, for formulas |
| [Flt Cell Begin:2+3] [Flt Cell End] | A floating cell *(6)*: a formula in the text, with its result between the codes (5.1: **Alt-F7**, **3**, **5**; 6.2: **Alt-F7**, **4**) |
| [Col Def:Newspaper;2;1",4";4.5",7.5"] | Text column definition: the type (Newspaper, Balanced Newspaper *(6)*, Parallel, Parallel/Block Pro), the number of columns and their margins |
| [Col On] [Col Off] | Text columns on / off |
| [Col Border:Between;Single] [Col Border:All;Double] [Col Border:Off] | Column border *(6)*: a line Between the columns, Outside them, or All, and off |
| [Math Def] [Math On] [Math Off] | Math columns |
| + = * t T N ! | Math operators in math columns, shown as the sign alone, without brackets |

### Graphics

*Keys: **Alt-F9** in both interfaces. 5.1: **1** to **4** and **6** the boxes, **5** Line, **8** Box Styles. 6.2: **1** Graphics Boxes, **2** Graphics Lines.*

| Code | Meaning |
|---|---|
| [Fig Box:1;file;caption] [Tbl Box:…] [Text Box:…] [Usr Box:…] [Equ Box:…] | Graphics boxes (figure, table box, text box, user box, equation), with the box number, the file and the start of the caption |
| [Fig Box:1;file;caption;Style:name;Fixed Pg 2;Flow:Left,Contour;Offset:…;Border:…;Caption:Above;Content;Bright:n%;Contrast:n%;Fill:…] | The same with what WordPerfect 6 adds to a box *(6)*. Only the parts that are set are shown: the box style (a style of your own or one of 6.2 such as Button), a fixed page position, the text flow, offsets, a border of its own, caption options, content options, brightness, contrast and fill of the picture |
| [Fig Opt] [Tbl Opt] [Txt Opt] [Usr Opt] [Equ Opt] | Box options |
| [New Fig Num:3] [New Tbl Num:…] [New Txt Num:…] [New Usr Num:…] [New Equ Num:…] | New box number |
| [Box Num] | The box number inside a caption |
| [HLine:Full,Baseline,6.5",0.013",100%] [VLine:…] | Horizontal / vertical graphics line: position, length, width, grey; a line style, colour and spacing *(6)* stand at the end: [HLine:Full,Baseline,Auto,0.013",100%,Dashed,Red] |

### Styles, outlines, mark text

*Keys: styles **Alt-F8**, outlines **Shift-F5** and **Ctrl-O**, mark text **Alt-F5**, in both interfaces.*

| Code | Meaning |
|---|---|
| [Style On:Name] [Style Off:Name] | Paired style |
| [Open Style:Name] | Open style |
| [Para Style:Name] [Para Style End:Name] | Paragraph style *(6)* |
| [Char Style On:Name] [Char Style Off:Name] | Character style *(6)* |
| [Outline On] [Outline Off] | Outline mode |
| [Par Num:Auto] [Par Num:2] | Paragraph number (automatic or fixed level) |
| [Par Num Def] | Paragraph numbering definition |
| [Hidden Family] | Marks an outline family hidden in Outline Edit *(6)*; it stands after the [Par Num] of the item (**Ctrl-O**, **-**; **+** shows the family again) |
| [Mark:ToC,1] [End Mark:ToC,1] [Mark:List,1] [End Mark:List,1] | Text marked for a table of contents or a list |
| [Index:Heading;Subheading] | Index entry |
| [ToA:1;short form;full form] [ToA:;short form;] | Table of authorities entry: full form, or short form |
| [Def Mark:ToC,3:1,2,3] [Def Mark:List,1:…] [Def Mark:Index,1] [Def Mark:ToA,1] … [End Def] | Where a table of contents, list, index or ToA is generated |
| [Ref(name):Pg 3] [Target(name)] | Cross-reference (Pg, Par, Ftn, End, Fig, Tbl …) and its target |
| [Subdoc:file] [Subdoc Start:file] [Subdoc End:file] | Master document parts |

### Track changes, links, merge

*5.1 interface: track changes **Alt-F5**, **7**; links and bookmarks **Alt-F5**, **8** or **Ctrl-F5**, **8**; merge **Shift-F9**. 6.2 interface: **Alt-F5**, **C**; **Alt-F5**, **5** Bookmark and **6** Hypertext; **Shift-F9**.*

| Code | Meaning |
|---|---|
| [INS:author date] … [ins] | Tracked insertion |
| [DEL:author date] … [del] | Tracked deletion |
| [Link:address] … [Link End] | Hyperlink to a web or e-mail address |
| [Link:#name] [Link:doc:file#name] [Link:macro:name] | Hypertext *(6)*: a jump to a bookmark, to another document, or a macro to run |
| [Hypertext Button] | Right after [Link:…]: the link is shown as a button *(6)* |
| [Bookmark:name] | Bookmark |
| [Bookmark:QuickMark] | The QuickMark *(6)* (**Ctrl-Q**) |
| [Link:file.xlsx;A1:C5] … [Link End] | Spreadsheet link: the file and the range |
| [Mrg:FIELD] and other [Mrg:…] codes | Merge commands. Reveal Codes always shows them as [Mrg:FIELD]name~. The edit screen shows them as `{FIELD}name~`, or as `FIELD(name)` when row **G** of [Work Like](Setup#o-work-like) is set to 6.2 |

### Codes the program does not know

Documents from other programs can contain things that Blue Screen Writer 51 does not handle itself. These are kept as codes with their original name in brackets, so they are not lost when you save. Leave them alone unless you know you do not need them.
