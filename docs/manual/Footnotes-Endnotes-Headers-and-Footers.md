# Footnotes, Endnotes, Headers and Footers

Footnotes, endnotes, headers, footers and watermarks all contain text of their own. You write that text on a separate editing screen, exactly as in WordPerfect 5.1: the normal editor, with a title such as *Footnote:  Press Exit when done* on the status line (6.2 interface: *Press F7 when done.*). You can use all the usual keys there (bold, fonts, Reveal Codes…). Press **F7** (Exit) to finish and return to the document.

**Upper and lower case.** With Block on, **Shift-F3** in a note, header or footer gives `1 Uppercase; 2 Lowercase`, as in the text of the document.

**Switching documents from a note or header.** As in 5.1 and 6.2 you can go to another document from a footnote, endnote, header, footer or watermark: **Shift-F3**, **Home** and a number, the list of documents (**Home**, **Shift-F3**), and in the 6.2 interface also **F3** and Window, Switch to, Next, Previous or Switch. The note stays open in its document: the other document shows its plain status line, and when you switch back you are in the note again, with its text and the menus it came from (a header made from *Format: Page* goes back there with **F7**). The note's text only ever goes into its own document. **F7** (Exit) of the other document brings you back into the note, and so do Exit All and the window's close button: finish the note with **F7** first (the status line says `Exit the footnote or header first (F7)`); nothing is thrown away. A footnote can be made in the second document too. In the 5.1 interface you cannot switch from that one into a document whose own note is still open (`ERROR: Unable to switch documents while in edit mode`, as in 5.1); the 6.2 interface allows it, as 6.2 does.

Other documents still cannot be opened, made or closed from a note or header (Open, Open as Copy, New, a template, a merge into a new document, a file dropped on the window, Ctrl-Y, the macro commands; the macro commands also not while a note waits in another document): the status line says `Exit the footnote or header first (F7)`. From the other editing screens (a comment, a box's text or caption, an envelope address) no other document can be switched to either (the status line says `Exit this screen first (F7)` there, and in Initial Codes and a style's codes); in Initial Codes and in a style's codes **Shift-F3** does nothing, as in 5.1. **F10** (Save) does nothing in a note or header, as in 5.1 and 6.2 (with a block on it saves the block); the same for every other way to save: **Ctrl-F12** and File, Save or Save As of the 6.2 menu bar, and the macro commands Save and FileSave. While a note or header is open or waits in a document, the window's close button never ends the program at once: it goes back into the note first. The timed backup, the crash-recovery copy and Autosave keep the document's own text while you work in a note, never the note's, with its styles, initial codes, summary and password, also while Setup's Initial Codes, an envelope, the macro editor or a style's codes are open over the note. Style (**Alt-F8**) in a note or header lists the document's styles and turns them on and off (the style code stays in the note); Create and Edit do nothing there, in both interfaces, as in 5.1 and 6.2. Delete there takes the style out of the document's list; the style codes in the note go as you choose, those in the text of the document stay as they are, as in 5.1. What belongs to the whole document is the document's while you are in a note or header: styles retrieved or deleted, graphics box, line, border and fill styles, the document summary, words added to the document dictionary, a password, the Format: Document settings; they stay when you leave the note (before 2.0.9 such changes made in a note were lost with it). **Ctrl-F5** Save As (and DOS Text, Save) in a note writes the note's own text, as 5.1 does. A hypertext jump (or Return from Jump) into a document whose note waits is refused with the same message. Retrieving a file is allowed: its text goes into the note or header at the cursor.

The keys on this page are those of the 5.1 interface. Where the 6.2 interface differs, its keys are given as *6.2 interface: …*; the complete list is in [The 6.2 Interface](The-6.2-Interface).

## Footnotes and endnotes (Ctrl-F7)

Press **Ctrl-F7** (Footnote):

```
1 Footnote; 2 Endnote; 3 Endnote Placement: 0
```

Choose **1** (Footnote) or **2** (Endnote). The next menu is:

```
1 Create; 2 Edit; 3 New Number; 4 Options: 0
```

In the 6.2 interface **Ctrl-F7** opens the Notes box, which also holds the comments:

| Choice | 5.1 keys | 6.2 keys |
|---|---|---|
| Footnote | **Ctrl-F7**, **1** | **Ctrl-F7**, **1** |
| Comment (see [Track Changes and Comments](Track-Changes-and-Comments)) | **Ctrl-F5**, **4** | **Ctrl-F7**, **2** |
| Endnote | **Ctrl-F7**, **2** | **Ctrl-F7**, **3** |
| Endnote Placement | **Ctrl-F7**, **3** | **Ctrl-F7**, **4** |

Below Footnote and Endnote the choices are the same in both interfaces: **1** Create, **2** Edit, **3** New Number, **4** Options. Footnote, Endnote and Comment are also on the **Layout** menu of the menu bar. On this page, where the keys say **Ctrl-F7**, **2** for an endnote, press **Ctrl-F7**, **3** in the 6.2 interface.

### Creating a note

1. Put the cursor right after the word the note belongs to.
2. Press **Ctrl-F7**, **1** (Footnote) or **2** (Endnote), then **1** (Create).
3. The editing screen starts with the note's number, in the *Style for Number in Note* of the options. Type the text of the note after it.
4. Press **F7** (Exit).

The note number appears in the text, and a code such as **[Footnote:#;[Note Num]text…]** or **[Endnote:#;[Note Num]text…]** is placed there. Notes are numbered automatically: when you add or delete a note, all the others are renumbered.

### The number in the note

As in 5.1 and 6.2, Print (**Shift-F7**) does nothing on the editing screen of a footnote, endnote, header, footer or watermark (nor in a style's codes or a box's text); exit first to print or to see the page.

On the editing screen the number is a code, **[Note Num]**, as in 5.1. Reveal Codes shows it, with the codes of the style around it. You can type text before it, or delete it: a note without [Note Num] prints no number. To put the number back, put the cursor where it belongs and press **Ctrl-F7**: as in 5.1 the number goes in at once (in the 6.2 interface Ctrl-F7 asks Footnote or Endnote first).

A note that still starts with the style of the options follows the options: change *Style for Number in Note* later and the note changes with it. A note whose number part you changed keeps it as you typed it.

**Footnotes** are printed at the bottom of the same page, below a short separator line. **Endnotes** are collected at the end of the document.

### Long footnotes

When a footnote has not enough room below the line it belongs to, it is split, as in 5.1. As much of it as fits is printed on that page. The rest continues at the bottom of the next page, above that page's own footnotes; the text of that page ends earlier to make room. A very long note goes on over as many pages as it needs. Each of them has the separator line and at least one line of text. If the document ends first, the rest of the note gets pages of its own.

- At least the *Amount of Note to Keep Together* (Options, choice 2; 0.5") must fit below the line with the note number. If it does not, that line moves to the next page together with its note. A note shorter than this amount is never split.
- With *Print Continued Message* set to Yes (Options, choice 8), the part on the first page ends with a line `(continued...)` at the right margin, and the continuation starts with a line `(...continued)`.
- After a split note nothing more is printed on that page: the text goes on at the top of the next one. The page breaks on the editing screen and the `Pg` and `Ln` of the status line show this.
- With several footnotes on one line, the notes are placed in order. The first one that does not fit is split and the ones after it go to the next page.

**Limits:** Inside text columns a footnote is not split: the line with the note moves on to the next page instead.

### Editing a note

1. Press **Ctrl-F7**, **1** or **2**, then **2** (Edit).
2. At `Footnote number?` the number of the next note after the cursor is offered, as it prints. Press **Enter**, or type another number. With letters or characters as numbering method you can also type the mark (`c`, `***`).
3. The cursor is at the start of the text, right after the number. Change the text and press **F7**.

The number you type is the printed number. With *Start Footnote Numbers each Page*, several footnotes have the same number. Then the first footnote with that number at or after the cursor is edited, as in 5.1. On page 5, put the cursor at the top of the page and type 3 to edit the third footnote of that page. If no note after the cursor has the number, the first one in the document is taken. A number that no note has gives `* Not found *`.

### Deleting a note

Delete its code like any other code: in Reveal Codes, put the cursor on **[Footnote:…]** and press **Del**. The remaining notes are renumbered.

### 3 New Number

New Number gives the next note a number you choose. Use it for a chapter that is a file of its own, or to start again at 1.

1. Put the cursor before the note that should get the number.
2. Press **Ctrl-F7**, **1** (or **2** for endnotes), **3**.
3. At `Footnote number?` (or `Endnote number?`) type the number and press **Enter**.

The next footnote (endnote) after the cursor gets that number, and the following ones count on from it. Code: **[New Ftn Num:5]** or **[New End Num:5]**. With letters or characters as numbering method, still type a number: 3 stands for `c` or `***`.

### 4 Options

**Ctrl-F7**, **1**, **4** shows the *Footnote Options*:

```
Footnote Options

     1 - Spacing Within Footnotes           1
                 Between Footnotes          0.05"
     2 - Amount of Note to Keep Together    0.5"
     3 - Style for Number in Text           [SUPRSCPT][Note Num][suprscpt]
     4 - Style for Number in Note           [Tab][SUPRSCPT][Note Num][suprscpt]
     5 - Footnote Numbering Method          Numbers
     6 - Start Footnote Numbers each Page   No
     7 - Line Separating Text and Footnotes 2-inch Line
     8 - Print Continued Message            No
     9 - Footnotes at Bottom of Page        Yes
```

| Choice | What it does |
|---|---|
| **1 Spacing** | *Within*: the line spacing inside a note (1 = single, 1.5, 2 …). *Between*: the room below each note. |
| **2 Amount of Note to Keep Together** | How much of a footnote must stay on the page of its number when the note is split between two pages (see *Long footnotes*). If less than this fits, the line with the number moves to the next page. |
| **3 Style for Number in Text** | How the number stands in the text. `[Note Num]` stands for the number. For example `([Note Num])` gives (1), `[BOLD][Note Num][bold]` a bold number on the line. |
| **4 Style for Number in Note** | The same for the number in front of the note text, with everything that should stand before the text (a tab, spaces, a period). |
| **5 Footnote Numbering Method** | **1 Numbers** (1, 2, 3), **2 Letters** (a, b, c … z, aa, bb) or **3 Characters**: type up to five characters. With `*` the notes are marked \*, \*\*, \*\*\*; with `*+` they are \*, +, \*\*, ++. |
| **6 Start Footnote Numbers each Page** | Yes: the first footnote of every page is number 1 (or \*). |
| **7 Line Separating Text and Footnotes** | **1 No Line**, **2 2-inch Line**, **3 Margin to Margin**. |
| **8 Print Continued Message** | Yes: a footnote split between two pages gets `(continued...)` below its first part and `(...continued)` above the rest. |
| **9 Footnotes at Bottom of Page** | Yes: at the bottom margin. No: right below the last line of text of the page. |

**Editing a style (3 and 4).** The style is edited on the prompt line (in the 6.2 interface in a small box), like an overstrike. Type text as usual. Codes go in with their keys:

- **Ctrl-F8** (Font): **1** Size (Superscript, Subscript, Fine … Extra Large), **2** Appearance (Bold, Underline, Italic …), **3** Normal. *6.2 interface: **Ctrl-F8** opens a box with 1 Position, 2 Size, 3 Appearance.*
- **F6** Bold, **F8** Underline.
- **Ctrl-F7**: [Note Num].
- **Tab**, **F4** Indent, **Shift-F4** Indent both sides, **Shift-Tab** Margin Release, **Shift-F6** Center, **Alt-F6** Flush Right.

- **Shift-F8** (5.1 interface): not the Format screens but, as in 5.1, a line of choices at the bottom of the screen, `1 Line; 2 Page; 3 Other: 0`, and after a choice the next line, for example `1 Hyphen; 2 HZone; 3 /; 4 Justification; 5 Line; 6 Margins; 7 Tab Set; 8 W/O: 0`. The last choice puts the name of its code into the style: **Shift-F8**, **1**, **6** gives `[L/R Mar]`. These are the code menus of Search, and the codes hold no values, exactly as in 5.1: a `[L/R Mar]` in a style names the code and sets no margins, and a note prints the same with it and without it. To give the notes margins of their own, see *What a note starts with* below.

The first press of an attribute key puts the code that turns it on, the second the code that turns it off. Press **Enter** to keep the style, **F1** or **Esc** to leave it as it was. A style must hold [Note Num]. The style is used for the number in the text and in the note, on screen, in View Document, in print and in a PDF. Line spacing and margins with values cannot go into a style.

Press **F7** when done. One code **[Ftn Opt]** is placed at the cursor if you changed something, and, in the 5.1 interface, also without a change when no **[Ftn Opt]** stands in the text in front of the cursor yet (5.1 itself puts a code in every time the screen is left; here the first one, and then only for a change, so that the text does not fill with them; with Block on, and in the Initial Codes screens, a code goes in only for a change). **F1** leaves the screen without a code, **Esc** or a key that is no choice without a code for nothing. The code holds all nine settings and applies to the footnotes from there on; in the text it also gives the footnotes behind it their margins, font and size, see *What a note starts with* below. Put it at the top of the document (or in Initial Codes) for the whole document: in the Initial Codes screen (**Shift-F8**, **3**, **2**, or for all new documents **Shift-F1**, **4**, **5**) press **Ctrl-F7**, **1** Footnote (or **2** Endnote), **4** Options, as in 5.1. New Number and Endnote Placement work there too; Create and Edit do nothing there. The separator line and choice 9 are taken from the options in effect at the first footnote of a page. To change the options later, put the cursor behind the code and open the screen again, or delete the code to return to the standard settings.

**Ctrl-F7**, **2**, **4** shows the *Endnote Options* with the first five choices (code **[End Opt]**). Endnotes start with `1.` in front of the text and no extra room between them.

The settings this program starts with (footnote number behind a tab, 0.05" between footnotes) are not 5.1's five spaces and 0.167". Type 5.1's values in if you want its look.

*6.2 interface: **Ctrl-F7**, **1**, **4** (footnotes) or **Ctrl-F7**, **3**, **4** (endnotes) shows the options as a box laid out as in 6.2: **1** Spacing Between Footnotes, **2** Amount of Footnote to Keep Together, **3** Footnote Separator Line (a list), and the check boxes **4** Restart Footnote Numbers each Page, **5** Footnotes at Bottom of Page, **6** Print Continued Message. Endnote Options has only **1** Spacing Between Endnotes and **2** Minimum Amount of Endnote to Keep Together. The styles of the numbers are edited from the Notes box (5 and 6), the numbering method from New Number. **Cancel** leaves the options as they were.*

### What a note starts with

As in 5.1, a footnote or endnote does not follow the format codes in the text of the document where it is called. It starts with:

| | A footnote or endnote takes it from |
|---|---|
| Left and right margins | Initial Codes of the document (**Shift-F8**, **3**, **2**), else the margins the document starts with. A `[L/R Mar]` in the text changes the text, not the notes. |
| Font | Initial Base Font (**Shift-F8**, **3**, **3**) or a font code in Initial Codes. A `[Font]` in the text does not reach the notes. |
| Justification | Initial Codes. |
| Line spacing | *Spacing Within Footnotes* of the options. |
| Tab settings | Initial Codes. (5.1 takes the tab settings in force where the note is called; here the notes keep those of Initial Codes, because the number of a note stands behind a tab.) |

Initial Codes of Setup (**Shift-F1**, **4**, **5**) are copied into every new document's Initial Codes, so they reach its notes too. The line above the footnotes starts at the same left margin as the notes.

**Behind a [Ftn Opt] in the text.** As measured on 5.1, a footnote that stands behind a **[Ftn Opt]** code in the text of the document takes three things from the place of that code instead: the **left and right margins**, the **font** and the **attributes** (size and appearance) in force there. The code of Initial Codes does not do this, and neither does one behind the note. So:

- `[SMALL][Ftn Opt][small]` makes all footnotes behind it small and leaves the text as it is: put the code in (**Ctrl-F7**, **1**, **4**, **F7**), turn on Reveal Codes (**Alt-F3**), press **Left** so that the cursor stands on the code, then **Alt-F4**, **Right** and **Ctrl-F8**, **1**, **4**. The same works with Fine, Large, Bold, Italic, Underline and the others.
- `[L/R Mar:2",2"][Ftn Opt]` gives the footnotes 2" margins; a margin code behind the **[Ftn Opt]** changes the text only. The line above the footnotes starts at the left margin of the first footnote of the page.
- `[Font:…][Ftn Opt][Font:…]` gives the footnotes the first font and the text the second.
- With several **[Ftn Opt]** codes each footnote follows the nearest one in front of it; a footnote in front of the first one starts as the table above says.
- Justification and line spacing in front of the code do not reach the notes (as in 5.1); the tab settings stay those of Initial Codes.
- In a note that starts bold in this way **F6** turns bold off for what you type next and a second **F6** turns it on again (the note then holds `[bold]…[BOLD]`), as in 5.1; the same for underline and the Ctrl-F8 attributes.
- Endnotes follow **[End Opt]** in the same way; a **[Ftn Opt]** does nothing to endnotes and an **[End Opt]** nothing to footnotes.
- What a style brings counts like codes in the text (measured on 5.1): with an open style that holds `[L/R Mar:2",2"]` turned on in front of the **[Ftn Opt]**, the footnotes behind it have 2" margins; a paired style around the code gives them its attributes. The number of pages on the screen, the note's editing screen, View Document, print and the files of other programs agree on this.

The editing screen of the note, View Document, print and PDF all show it. A Word, OpenDocument, RTF or WordPerfect 6.x file has no such code at a place of the text: there each note is written with its margins, font and attributes itself. (A note that starts with a margin code, as such a file read again gives it, has its number behind that code: its first line is indented like the rest.) With *Work Like*, **H** Headers and Footers Start with set to 6.2, notes start with the Initial Codes only and the place of the code means nothing.

So a document whose text and notes should have different margins gets the margins of the notes in Initial Codes and the margins of the text as a code at the top of the document, or the notes' margins in front of a **[Ftn Opt]** and the text's behind it. One note can have its own: press **Shift-F8**, **1**, **7** on its editing screen, behind the number.

The editing screen of a note shows it between the margins and in the font it prints with.

Documents made with version 2.0.10 or earlier: there the notes ignored Initial Codes and always used the margins, justification and font the document was created with. A document that has margins, a font, justification, line spacing or tab settings in its Initial Codes now prints its footnotes, endnotes, headers and footers with them. Endnotes in a document whose text changes margins, font or justification now print with the initial ones, as in 5.1.

### Endnote Placement (Ctrl-F7, 3)

*6.2 interface: **Ctrl-F7**, **4** Endnote Placement, or **Layout**, **Endnote**, **Placement**.*

Normally all endnotes print at the end of the document, after a blank line. Endnote Placement makes the endnotes up to the cursor print at that place instead, for example at the end of each chapter.

1. Put the cursor where the endnotes should print (usually on a line of its own, perhaps below a heading "Notes").
2. Press **Ctrl-F7**, **3**.
3. Answer `Restart endnote numbering? Yes (No)`: **Y** starts the endnotes after this place at 1 again, **N** lets them count on.

The codes **[Endnote Placement]**, with Yes **[New End Num:1]**, and a hard page break **[HPg]** are placed there, as in 5.1. Delete the [HPg] if the text should continue on the same page.

On the edit screen nothing is shown at that place. View Document (**Shift-F7**, **6**), the printer and a PDF show the endnotes there. Endnotes that come after the last placement code still print at the end of the document.

**Limits:** In Page Mode all endnotes are shown at the end of the document, also those with a placement code.

### Notes in other programs and files

- **This program's own .docx files** keep every one of these codes exactly.
- **Word** has document-wide footnote and endnote properties. For Word, a .docx carries: the numbering method (numbers, letters; Characters become Word's symbols \*, †, ‡), the first number, *restart on each page*, and footnotes *below text*. They are taken from the first [Ftn Opt] / [End Opt] code and from the [New Ftn Num] before the first note. The number styles, spacing, the separator line, options that change in the middle of a document and Endnote Placement have no counterpart there: Word shows its own look.
- Opening a .docx from Word gives a **[Ftn Opt]** / **[End Opt]** and new-number codes at the top when its properties differ from the standard.
- **WordPerfect 5.1 files (.wp5)** keep the footnote and endnote options, new note numbers and endnote placement, and a [Note Num] that you moved or deleted in a note.
- **Word** gets a [Note Num] that you moved as its note mark at that place. A note whose number you deleted comes back from Word with its number.
- **WordPerfect 6 files (.wpd)** keep the notes themselves, but not the options, new note numbers and endnote placement. The list of what was not kept names them.
- **OpenDocument (.odt) and RTF** carry the numbering method, the first number and *restart on each page*. **HTML** carries none of these codes.

## Headers and footers (Shift-F8, 2, 3 and 4)

A **header** is printed at the top of every page (or of odd or even pages), a **footer** at the bottom. You can have two of each: **Header A** and **Header B**, **Footer A** and **Footer B** — for example Header A on odd pages and Header B on even pages.

In the 6.2 interface headers, footers and watermarks have a box of their own, **Shift-F8**, **5** Header/Footer/Watermark (also on the **Layout** menu):

| Choice | 5.1 keys | 6.2 keys |
|---|---|---|
| Headers | **Shift-F8**, **2**, **3** | **Shift-F8**, **5**, **1** |
| Footers | **Shift-F8**, **2**, **4** | **Shift-F8**, **5**, **2** |
| Watermarks | **Shift-F8**, **2**, **W** | **Shift-F8**, **5**, **3** |
| A or B | **1** or **2** (or **A**, **B**) | **1** or **2** (or **A**, **B**) |
| Every Page | **2** | **1** All Pages |
| Odd Pages | **3** | **3** |
| Even Pages | **4** | **2** |
| Discontinue | **1** | **F** Off |
| Edit | **5** | **E** |

In the 6.2 interface they are in the Header/Footer/Watermark box (**Shift-F8**, **5**).

### Creating a header or footer

1. Go to the **top of the first page** where it should appear (for the whole document: **Home**, **Home**, **Up**).
2. Press **Shift-F8** (Format), **2** (Page), then **3** (Headers) or **4** (Footers).
3. Choose **1** Header A (Footer A) or **2** Header B (Footer B).
4. Choose when it is printed:

```
1 Discontinue; 2 Every Page; 3 Odd Pages; 4 Even Pages; 5 Edit: 0
```

5. Type the text of the header or footer. Use the normal keys: **Shift-F6** to centre, **Alt-F6** for flush right, **F6** for bold, and so on.
6. Press **F7** (Exit) twice: once to finish the header, once more to leave the Format menu.

As in 5.1, the first **F7** brings you back to *Format: Page*, so you can go on with another header, a footer or the margins at once (also when you opened the header by double-clicking its code in Reveal Codes); **Esc** (Cancel) there goes back one menu, to *Format*. *6.2 interface: **F7** in the header returns to the text, as in WordPerfect 6.2.*

**What a header or footer starts with.** As measured on 5.1, a header or footer has the left and right margins, the font and the tab settings that are in force **where its code stands**: a `[L/R Mar]`, `[Font]` or `[Tab Set]` in front of the header code (or in Initial Codes) counts for it, one behind the code does not, on any page. Line spacing and justification come from Initial Codes only. Margin, font and other codes inside the header itself come last, as before. The editing screen shows the header between these margins and in this font, however it was opened (the 5.1 menus, the boxes of the 6.2 interface, a macro, a double-click on its code in Reveal Codes). A watermark is not a header in this: it starts with the margins and font the document was created with, as before.

WordPerfect 6.2 does this differently: there a header starts with the Initial Codes alone, whatever stands in front of it. The Work Like row **H** Headers and Footers Start with (**Shift-F1**, **O**, **H**) chooses; "Everything like WordPerfect 6.2" sets the 6.2 way; who had chosen that preset before version 2.0.11 keeps the 6.2 way for this row too.

**Lines and boxes.** A graphics line (**Alt-F9**, **5**) in a header, footer or footnote is drawn in View Document and printed, between the margins of the header; so are the lines of a table and the frame and picture of a graphics box. A vertical line set to *Full Page* is left out in a header or footer: give it a length.

A header or footer cannot be made inside Initial Codes, a footnote or endnote, or another header or footer: there **3** Headers and **4** Footers (and **W** Watermarks) of *Format: Page* do nothing, as in 5.1.

*Format: Page* shows beside **3 - Headers** and **4 - Footers** which ones are in force at the cursor, as 5.1 does, for example `HA Every page, HB Even pages` or `FA Odd pages`; a discontinued one is no longer named.

A code such as **[Header A:Every page;text…]** is inserted (at the cursor, or at the start of the paragraph when the Work Like row **A** Auto Code Placement is set the 6.2 way; see [Setup](Setup#o-work-like)). The header or footer is printed from this page on, until it is discontinued or replaced. It is not shown on the editing screen; use **View Document** (Shift-F7, 6) to see it.

### Page numbers in a header or footer

While typing the header or footer, press **Shift-F8**, **2** (Page), **6** (Page Numbering), **3** (Insert Page Number). You are back in the header or footer, and the code **[Insert Pg Num:^B]** stands at the cursor. The current page number is printed at that place on every page.

As in WordPerfect 5.1, **Ctrl-B** does the same with one key: it types `^B`, which prints as the page number. (Not when the Ctrl-letter keys are those of 6.2: there Ctrl-B is Bold and **Ctrl-P** inserts the page number.)

For example, a footer "Page 3" at the right margin: in the footer, press **Alt-F6**, type `Page `, then **Shift-F8**, **2**, **6**, **3**, then **F7**.

*6.2 interface: **Shift-F8**, **3** Page, **1** Page Numbering, **7** Insert Formatted Page Number.*

Simple page numbers without a header or footer are set with **Shift-F8**, **2**, **6**, **4** Page Number Position. See [Formatting](Formatting#page-numbering).

### Editing a header or footer

1. Put the cursor after the header code (for example anywhere below it in the document).
2. Press **Shift-F8**, **2**, **3** (or **4**), choose **A** or **B**, then **5** (Edit).
3. Change the text and press **F7**.

The last such header or footer **before the cursor** is edited. When the cursor is before the first one (at the top of the document, say), the first one after the cursor is edited, as in 5.1: so **Home**, **Home**, **Up** and Edit always finds the first header A of the document. Afterwards the cursor stands right behind the code that was edited. If the document has none, the message `ERROR: Header A not found` (or similar) appears at once. In the 5.1 interface the Format menu closes and the message stands on the status line. Watermarks are found the same way.

### Stopping a header or footer

At the page where it should stop, press **Shift-F8**, **2**, **3** (or **4**), choose **A** or **B**, then **1** (Discontinue). A code such as **[Header A:Discontinue]** is inserted.

### Leaving out headers and footers on one page

To leave out the header, footer or page number on a single page, for example the first page of a letter:

1. Go to the top of that page.
2. Press **Shift-F8**, **2** (Page), **8** (Suppress (this page only)).
3. Press the number or letter of what to suppress and answer **Y**: **1** all page numbering, headers and footers; **2** headers and footers; **3** print the page number at bottom centre instead; **4** page numbering; **5** Header A; **6** Header B; **7** Footer A; **8** Footer B; **W** Watermark A; **M** Watermark B.
4. Press **F7**. A code such as **[Suppress:PgNum,HA,HB,FA,FB]** is inserted.

*6.2 interface: **Shift-F8**, **3** Page, **9** Suppress. There the choices are 1 Header A, 2 Header B, 3 Footer A, 4 Footer B, 5 Watermark A, 6 Watermark B, 7 Page Numbering, 8 Print Page Number at Bottom Center, A Suppress All, H Suppress Headers and Footers.*

Leaving out a watermark (**W**, **M**) comes from WordPerfect 6; the code is then for example **[Suppress:HA,WA]**. While the extras are shown, **1** leaves out the two watermarks too (**[Suppress:PgNum,HA,HB,FA,FB,WA,WB]**). A WordPerfect 5.1 file keeps the rest of the code but not the watermarks.

### The room below headers and above footers

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F8**, **2** Page, **T** Header/Footer Distance, then **1** Space Below Header or **2** Space Above Footer |
| 6.2 | **Shift-F8**, **5** Header/Footer/Watermark, **B** Space Below Header or **A** Space Above Footer |

A header ends a little above the text of the page, and a footer starts a little below it. That room is 0.16" unless you change it.

1. Put the cursor on the first page that should have the new distance.
2. Press **Shift-F8**, **2**, **T**, then **1** or **2**.
3. Type the distance, for example `0.5"`, and press **Enter**. Press **F7**.

The codes are **[Header Sep:0.5"]** and **[Footer Sep:0.3"]**. They hold from the page they are on. The text of the page gets shorter by what the room grows.

**In other programs and files:** Kept in this program's own .docx files and in WordPerfect 6 files (.wpd), read and written. LibreOffice gets the distance from an .odt file when the code stands at the start of the document. Word has no such setting. A WordPerfect 5.1 file cannot hold it; saving as 5.1 lists it as not kept.

**Limits:** One distance for Header A and B, one for Footer A and B, as in 6.2.

### Headers, footers, notes and Word

Headers, footers, footnotes and endnotes are saved as their Word equivalents, and those in Word documents you open appear here as these codes. Odd and even page headers become Word's "different odd and even pages" headers.

What belongs to the page is written for Word and LibreOffice like this:

- **Page numbering** (Shift-F8, 2, 6): Word's page number field, in the header for the positions at the top and in the footer for those at the bottom, on the side you chose; alternating positions use Word's odd and even pages. **^B** in a header or footer is the same field.
- **Suppress** on the first page of the document, or on a page that begins after a hard page break (Ctrl-Enter): Word's "different first page" for that part of the document, with what is not suppressed.
- **Center Page** on such a page: that page is a section of its own, centred top to bottom.
- **Margins** set at the top of the document (left/right, top/bottom) are the margins of the page there, so a table from margin to margin stands where it stands here.
- Under a header an empty line is written, for the room 5.1 leaves between a header and the text.

**Limits:** Word has nothing for one page in the middle of flowing text. A Suppress or Center Page on a page that begins without a hard page break is kept in the file for this program, but Word and LibreOffice do not see it; neither do they see a page number position that changes further down in the document, or a watermark on a first page whose header is suppressed. ODT and RTF files get the margins, but no page numbering, Suppress or Center Page. This was checked with LibreOffice and against the rules of the format, not with Word.

## Watermarks

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F8**, **2** Page, **W** Watermarks |
| 6.2 | **Shift-F8**, **5** Header/Footer/Watermark, **3** Watermarks; or **Shift-F8**, **3** Page, **W** |

A **watermark** is text printed **behind** the text of the page, in light grey: for example the word DRAFT across every page. It works like a header. You can have two, **Watermark A** and **Watermark B**, each on every page, on odd pages or on even pages.

1. Go to the top of the first page where it should appear.
2. Press **Shift-F8** (Format), **2** (Page), then **W** (Watermarks).
3. Choose **1** Watermark A or **2** Watermark B.
4. Choose **2** Every Page, **3** Odd Pages or **4** Even Pages. (In the 6.2 interface: **1** All Pages, **3** Odd Pages or **2** Even Pages.)
5. Type the text. It starts at the top margin, between the left and right margins. Press **Enter** a few times to move it down the page, **Shift-F6** to centre it, and **Ctrl-F8**, **1** (Size) for large letters.
6. Press **F7** (Exit) twice.

A code such as **[Watermark A:Every page;text…]** is inserted. The watermark is printed from this page on. It takes no room: the text of the page stays where it is and is printed over it. It is not shown on the editing screen; use **View Document** (**Shift-F7**, **6**) to see it.

- To change the text, choose **5** Edit in step 4 (6.2 interface: **E**).
- To stop the watermark, choose **1** Discontinue at the page where it should stop (6.2 interface: **F** Off). The code is **[Watermark A:Discontinue]**.
- To remove it, delete its code in Reveal Codes.
- To leave it out on one page only, use Suppress (see [Leaving out headers and footers on one page](#leaving-out-headers-and-footers-on-one-page)).

**In other programs and files:**

- **Word documents (.docx)**: the watermark is saved as a text box behind the text, placed in the page header, with grey letters. LibreOffice shows it behind the text on the same pages, and Word should show the same (this was checked with LibreOffice, not with Word). When you open the file here again, the watermark code is back exactly as it was. The program also tries to read the text watermark that Word itself makes (Design, Watermark) as Watermark A; this has not been tried with a real Word file.
- **WordPerfect 6 files (.wpd)** keep watermarks.
- **WordPerfect 5.1 files, ODT, RTF, HTML, Markdown and text**: the watermark is left out. When you save a 5.1 file, the list of what was not kept names it.

## Searching in headers, footers and notes

Search (**F2**) looks only in the main text. *Extended search* (**Home**, **F2**; backward **Home**, **Shift-F2**; replace **Home**, **Alt-F2**) also looks in headers, footers, watermarks, footnotes, endnotes, box captions and text boxes. A match there opens that header or note with the cursor at the match; press **F7** to return, or **Home**, **F2**, **F2** to go on to the next match. See [Editing Basics](Editing-Basics#extended-search-home-f2).
