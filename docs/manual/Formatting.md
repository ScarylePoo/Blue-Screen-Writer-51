# Formatting

This page covers the look of your text: fonts and attributes (**Ctrl-F8**), all the **Shift-F8** Format menus, and the alignment keys (Center, Flush Right, Indent, Tab Align) and dates.

Every formatting change inserts a code into the text. You can see and delete these codes in [Reveal Codes](Reveal-Codes). A format code works from where it is to the next code of the same kind, so put it where the change should start. Whether the code stays at the cursor or moves to the start of the paragraph or page is set by the Work Like row **A** Auto Code Placement; see [Setup](Setup#o-work-like).

The keys on this page are those of the 5.1 interface. Where the 6.2 interface differs, its keys are given as *6.2 interface: …*; the complete list is in [The 6.2 Interface](The-6.2-Interface).

Some choices on this page are not in WordPerfect 5.1: they come from WordPerfect 6 and are marked *From WordPerfect 6.* In the 5.1 menus they have letters, or stand after 5.1's own choices. You can hide them with **Shift-F1**, **2** Display, **X**; see [Two Interfaces, One Program](Two-Interfaces-One-Program).

## Bold and Underline (F6, F8)

- **F6** switches **bold** on; press it again to switch it off.
- **F8** switches **underline** on and off.
- They may be switched off in any order: **F6** a **F8** b **F6** c gives a bold, b bold and underlined and c only underlined, as in 5.1 and 6.2; the number behind *Pos* on the status line shows what the next letter gets.
- With a **Block** on, F6 or F8 makes the whole Block bold or underlined.

Codes: **[BOLD]**…**[bold]**, **[UND]**…**[und]**.

## Font (Ctrl-F8)

Press **Ctrl-F8**. The menu shows:

```
1 Size; 2 Appearance; 3 Normal; 4 Base Font; 5 Print Color; 6 Other: 0
```

The first five choices are those of 5.1. **6 Other** holds [Hidden Text](#hidden-text), [Drop Cap](#drop-cap) and [Font Setup](#font-setup), which come from WordPerfect 6, and Number Form (below), which is an addition of this program.

With a Block on, only **1 Size**, **2 Appearance** and **3 Hidden Text** are offered, and they apply to the Block (3 Hidden Text is missing when the extras are hidden).

*6.2 interface: **Ctrl-F8** opens the Font box, laid out as 6.2's. It opens with the focus on **OK**: Enter right away closes it and changes nothing. **1** or **F** (or Enter on the Font field) opens the list of the fonts over the box: an edit row on top, where typing the start of a name goes to it, nine names below with the font in use marked `*`, and a scroll bar. The arrows show the font they reach in *Resulting Font* at once; Enter takes it, Esc puts the old one back (both put the focus on OK), Tab takes it and goes on to the size. **2** or **S** opens the Size field for editing, the size selected: type a size (such as `14` or `10.5`) and press Enter (the focus then goes to OK), or press Down for the list of sizes, whose arrows show the size at once. Esc puts the old size back; a size that is not in the list stays as it is when you only open and leave the field or list. A size alone gives a font code with the same font name (`[Font:Courier New 14pt]`; 6.2 has a code for the size alone, this program does not). With the mouse: a click on a name or size takes it, the arrows of the scroll bar move in the list, a click outside the list ends it as Enter does. **3** Appearance, **4** Relative Size, **5** Position (Normal, Superscript, Subscript) and **6** Underline (Spaces, Tabs) are groups in frames; their number or highlighted first letter (**A**, **R**, **P**, **U**) goes into the group. In a group its items show their numbers and highlighted letters: a number or letter marks the item and takes you back out (to OK), as does Enter on the item with the focus; the arrows go from item to item, Space marks and stays, Esc leaves the group as it is. Tab goes from place to place (OK, Cancel, Font, Size, the four groups, Setup, Normal, Color...). *Resulting Font* shows what you have chosen. The buttons are **Normal** (**N**: all attributes off; dim while there are none), **Color...** (**C**: the box Color Selection, see [Print Color](#5-print-color)), **OK** and **Cancel** (Esc). With Block on, OK changes the font, the size and the attributes of the block only; as in 6.2 the cursor stays where it was in the block, so text you type next is in the new font. **Shift-F1** in the box opens [Font Setup](#font-setup); F7 or Esc there takes you back to the Font box with what you marked. The **Font** menu of the menu bar switches each attribute directly; Hidden Text and Drop Cap are there too (**Font**, **Hidden Text...** and **Drop Cap...**), as in 6.2.*

### 1 Size

```
1 Suprscpt; 2 Subscpt; 3 Fine; 4 Small; 5 Large; 6 Vry Large; 7 Ext Large
```

- **Superscript** and **Subscript** raise or lower the text (for example m² or H₂O).
- **Fine**, **Small**, **Large**, **Very Large** and **Extra Large** print the text in a smaller or larger size, relative to the base font: 60, 80, 120, 150 and 200 percent. Superscript and subscript text is 60 percent of its size. You can change these numbers in [Font Setup](#font-setup).

Without a Block, the choice switches the size on at the cursor. Type the text, then press **Ctrl-F8**, **3** Normal (or press the right arrow past the off code) to continue in the normal size.

### 2 Appearance

```
1 Bold; 2 Undln; 3 Dbl Und; 4 Italc; 5 Outln; 6 Shadow; 7 Sm Cap; 8 Redln; 9 Stkout
```

Bold, underline, double underline, italics, outline, shadow, small capitals, **redline** (marks added text) and **strikeout** (marks removed text). Each choice switches the attribute on; choose it again to switch it off. With a Block, it is applied to the Block.

**Number Form.** Many fonts hold more than one set of figures: *lining* figures, all as tall as the capitals, and *old style* figures, some of which reach below the line; *proportional* figures, each as wide as it needs, and *tabular* ones, all of one width for columns of numbers. A font shows one of these sets by itself. Number Form asks for another one: **Ctrl-F8**, **6** Other, **5** Number Form (6.2 interface: **Font**, **Number Form...** on the menu bar), then **1** Default (what the font has by itself), **2** Lining, **3** Old Style, **4** Proportional or **5** Tabular. The form and the width are chosen one after the other and hold together. This is an addition of this program; WordPerfect does not have it. The code **[Num Form:Old Style]** or **[Num Form:Lining,Tabular]** holds from there on, also for other fonts, until the next one; with a Block it holds for the Block. In the Initial Codes it holds for the whole document. Lines break by the width of the figures, and View Document, Page Mode, print and PDF show them; the normal text screen shows the same figures as always. If the font has no other figures of the kind you choose, the status line says so and they stay as they are. A .docx file keeps the choice (Word has it under Font, Advanced); WordPerfect, OpenDocument and RTF files do not.

**Small capitals.** Where the font has small capitals of its own (an OpenType font with the feature `smcp`, such as Times New Roman, Cambria, Calibri, Georgia or EB Garamond), View Document, Page Mode, print and PDF use them. Otherwise the small letters are printed as capitals at 80 % of the size. Capitals and digits stay as they are. Lines break by the width of the letters as they are printed.

On screen, each attribute is shown in its own colour, and with real bold, italic or underlined letters unless you switched that off in Setup (**Shift-F1**, **2** Display, **2** Screen Font Attributes).

### 3 Normal

Ends all attributes and sizes at the cursor: the text you type next is plain.

### 4 Base Font

Shows the list of all TrueType and OpenType fonts installed on the computer (Times New Roman, Arial, Garamond and so on). The font in use has a `*`. Fonts you hid in [Font Setup](#font-setup) are not in the list.

1. Move to a font with the arrow keys or the mouse (or press **N** and type the start of its name; **Enter** or an arrow key ends the name search, as in 5.1; other letters do nothing in this list, as in 5.1 — in the 6.2 interface typing a name searches at once). The list opens with the font in use on its last row, and the cursor stands at the start of the chosen row. As in 5.1, **Home**, **Home**, **Up** / **Down** goes to the first / last font, **Home**, **Up** / **Down** to the first / last font on the screen and, pressed again, a screen further. A double click on a name takes it.
2. Press **1** or **S** (Select), or **Enter**.
3. Type the size in points at `Point size:` and press **Enter** or **F7**. The cursor stands on the first digit of the size in use, and the first character typed replaces the whole size; after **Backspace**, **Del** or an arrow key, what you type is put in at the cursor (as in 5.1: **Backspace** then **4** makes 412 of 12, **Del** makes 2). Something that is not a number, or a size above 999, goes back to the list with nothing changed. The list of fonts stays on the screen while the size is asked, as in 5.1; after **Enter** you are back where you came from (the document, Format: Document or Setup). **Esc** (Cancel) at `Point size:` goes back to the list, and nothing is changed. From Format: Document the list is titled *Document: Initial Font*.

The code **[Font:Name size pt]** is inserted at the cursor. To change the font of the whole document, use **Shift-F8**, **3** Document, **3** Initial Base Font instead.

Old WordPerfect font names in old documents (for example "Helvetica" or "Times Roman") are translated to the matching Windows font automatically.

### 5 Print Color

*6.2 interface: **Ctrl-F8**, **C** (the Color... button of the Font box) opens the box **Color Selection** over the Font box, as in 6.2: on the left the colours of the Color Printing Palette in use (the Standard palette: the colours below, Black, Red, Green, Blue … first; a palette of your own: its colours), on the right **1** Select, **2** Shade (% of Color: the colour mixed with white; ▲▼ or type it), **3** Custom Color... (red, green and blue in percent), **N** Name Search, and the red, green and blue of the colour highlighted. Graphics Mode is dim (not in this program). Tab goes from the list to Close and Cancel. **1**, Enter or Close puts the colour code in at once and takes you back to the Font box, where what you marked is kept; cancelling the Font box afterwards does not take the colour out again (6.2 does the same). Esc takes you back without a colour. With Block on, the colour goes before the block and the colour in force at its end behind it. Which palette is in use is chosen in Font Setup (**Shift-F1** in the Font box, **C**). **Font**, **Print Color** on the menu bar opens the Print Color screen below, with the same numbers and letters.*

Print Color prints text in a colour. **Ctrl-F8**, **5** shows the colours of 5.1 with their mixture of red, green and blue:

```
Print Color

     1 - Black                   0%     0%     0%
     2 - White                 100%   100%   100%
     3 - Red                    67%     0%     0%
     4 - Green                   0%    67%     0%
     5 - Blue                    0%     0%    67%
     6 - Yellow                 67%    67%     0%
     7 - Magenta                67%     0%    67%
     8 - Cyan                    0%    67%    67%
     9 - Orange                 67%    25%     0%
     A - Gray                   50%    50%    50%
     N - Brown                  67%    33%     0%
     O - Other      Red       0%
                     Green    0%
                     Blue     0%
```

1. Put the cursor where the colour should start.
2. Press **Ctrl-F8**, **5** and the number or letter of a colour. You are back in the text, and a code such as **[Color:Red]** stands at the cursor.
3. Type the text. At its end, press **Ctrl-F8**, **5**, **1** Black to return to black.

The text is printed in the colour from the code on, until the next colour code.

**O Other** mixes a colour. Type the percentages of red, green and blue (0 to 100) and press **Enter** after each. The screen stays open; press **F7** to return to the text. The code then reads, for example, **[Color:50%,20%,10%]**. The three values under Other always show the colour in effect at the cursor.

With a [colour palette](#color-printing-palettes) of your own in use, Print Color shows the colours of that palette instead: move to one (or press **N** and type the start of its name) and press **1** or **Enter**. **O** Other opens the screen above.

What you see:

- **On paper, in View Document and in a PDF** the text has exactly that colour (on a colour printer). Underlines and other lines stay black.
- **On the edit screen** the text is shown in the nearest of the screen's 16 colours. Only text without an attribute changes: bold, underlined or italic text keeps the colours of its attribute, because on this screen those colours tell you which attribute it is. A colour that is the screen's own background is shown in the next nearest one, so the text never disappears. Reveal Codes always shows the code.

**In other programs and files:**

- **Word files (.docx)** carry the colour as Word's font colour, in both directions: coloured text from Word arrives with [Color] codes. Text marked Redline keeps its red.
- **WordPerfect 5.1 files (.wp5)**, **RTF** and **OpenDocument (.odt)** keep the colour.
- **WordPerfect 6 files (.wpd)** and **HTML** do not: the text is written without the colour. When you save a .wpd file, the list of what was not kept names it.

### Font Setup

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Ctrl-F8**, **6** Other, **4** Font Setup |
| 6.2 | **Ctrl-F8**, then **Shift-F1** (Setup) in the Font box |

Font Setup chooses the font of new documents, which fonts the font lists show, and how large the relative sizes are. Use it once, when you start working with the program.

In the 6.2 box the choices are **1** Select Initial Font, **2** Select Graphics Fonts, **R** Size Ratios and **C** Color Printing Palette.

| Item (5.1 screen) | What it does |
|---|---|
| **1 Initial Font (all new documents)** | The font and size every new document starts with. Choose from the font list, then type the point size. A document you have already started, and every file you open, keep their own font. The font of one document is set in **Shift-F8**, **3**, **3**. In the 6.2 interface a box asks first: *Current Document Only* or *All New Documents*; **3** there goes back to the program's standard (Courier New 12 pt). |
| **2 Fonts in the Lists** | All fonts of your system. A `*` marks those the font lists show. **\*** or Space marks or unmarks the font at the cursor, **Home**, **\*** marks all (or none, when all are marked), **N** searches by name. **F7** or **Enter** keeps the changes, **Esc** forgets them. A hidden font is only left out of the lists: text that already uses it keeps it. |
| **3 Size Ratios** | The size of Fine, Small, Large, Very Large and Extra Large in percent of the font, and the size of superscript and subscript in percent of the text they stand in. Type each and press **Enter**. The standard is 60, 80, 120, 150, 200 and 60. The ratios count on the screen, in View Document, in print and in a PDF. |
| **4 Color Printing Palette** | See [Color Printing Palettes](#color-printing-palettes). |

The fonts are those of your system. The program uses the bold and italic faces of the font family; your system picks them.

**In other programs and files:** The settings belong to the program, not to the document. Word files (.docx), RTF and OpenDocument files are written with the standard size ratios, whatever you set here.

**A font that is not installed:** A document that names a font this computer does not have, such as a printer font of WordPerfect ("Prestige Elite", "Courier 10cpi", "Helv 10pt"), keeps the name: Reveal Codes shows it, and the document saved again names it. On the screen and in print another font stands in for it: Courier New for a typewriter font, Arial for a sans serif one, Times New Roman for any other. A WordPerfect 5.1 file, an RTF file and a Word file say which of their fonts are typewriter fonts; otherwise the name decides. Once a font has been shown, it keeps its stand-in until the program is closed, whatever a file opened later says of it. A typewriter font of a 5.1 printer is given the size that has its pitch: 12 characters to the inch are 10 points, 10 to the inch 12 points.

**Limits:** There are no printer fonts, cartridges, soft fonts or automatic font changes to set up.

### Color Printing Palettes

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Ctrl-F8**, **6** Other, **4** Font Setup, **4** Color Printing Palette |
| 6.2 | **Shift-F1**, **6** Color Printing Palette, or **C** in Font Setup |

A palette is a list of named colours for [Print Color](#5-print-color). Make one when you use the same few colours again and again and want to pick them by name. The program has one palette of its own, **Standard**, with the eleven colours of 5.1. Palettes you make are files in the settings folder (folder `Palettes`).

| Key | What it does |
|---|---|
| **1** Select | Print Color uses the palette at the cursor. A `*` marks the palette in use. |
| **2** Create | Asks for a name and makes a palette with the standard colours, ready to edit. |
| **3** Edit | Opens the palette's colours (not for Standard). |
| **4** Delete | Deletes the palette (not Standard). If it was in use, Standard is used again. |
| **5** Rename | Gives the palette a new name. |
| **6** Copy | Makes a copy under a new name. To change Standard, copy it and edit the copy. |
| **N** Name Search | Type the start of a name. |
| **U** Display Units | Shows and asks for colours as red, green and blue (RGB) or as hue, lightness and saturation (HLS). |

In the editor of a palette, **1** adds a colour, **2** (or **Enter**) changes the one at the cursor and **3** deletes it. Type the name and press **Enter**. Then type three numbers on one line, with spaces between them, and press **Enter**: red, green and blue from 0 to 100 percent (for example `0 50 50`), or hue from 0 to 360 degrees and lightness and saturation from 0 to 100 percent. The program keeps colours as red, green and blue in whole percents, so a colour typed as HLS may move by a percent or two. Every change is saved at once. **F7** goes back to the list of palettes.

**In other programs and files:** A colour chosen from a palette is put in the text as its mixture, for example **[Color:0%,50%,50%]**, so the document keeps its colours without the palette and on another computer.

**Limits:** Only Print Color uses the palettes.

### Hidden Text

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Ctrl-F8**, **6** Other, **1** Hidden Text. With a Block on: **Ctrl-F8**, **3** Hidden Text |
| 6.2 | **Font**, **Hidden Text** on the menu bar; or **Alt-F5**, **7** |

Hidden text is text you can switch away: notes to yourself, answers under questions, a remark for a colleague. One switch decides for the whole document whether hidden text is shown.

**Ctrl-F8**, **6** shows:

```
1 Hidden Text; 2 Show All Hidden Text: Yes; 3 Drop Cap; 4 Font Setup;
5 Number Form: 0
```

To type hidden text:

1. Press **Ctrl-F8**, **6**, **1**.
2. Type the hidden text.
3. Press **Ctrl-F8**, **6**, **1** again (or press the right arrow past the off code).

To hide text that is already there, block it (**Alt-F4**) and press **Ctrl-F8**, **3** Hidden Text.

To show or hide all hidden text, press **Ctrl-F8**, **6**, **2** Show All Hidden Text. It switches between **Yes** and **No**:

- With **Yes**, hidden text is on the screen and is printed like any other text. It has a colour of its own on the screen.
- With **No**, it takes no room: not on the screen, not in View Document, not on paper. The lines close up and the page numbers change. The bottom line says `Hidden text is not shown and not printed`.

In the 6.2 box, mark **1** Hidden Text or **2** Show All Hidden Text with its number, then choose **OK** (Enter).

Codes: **[HIDDEN]**…**[hidden]**. The text between the codes is always there in [Reveal Codes](Reveal-Codes), also when it is not shown. While hidden text is not shown, the cursor jumps over it, and what you type next to it is ordinary text. To make hidden text ordinary again, delete one of the two codes.

A hard return inside hidden text is hidden too: the paragraph before it and the paragraph after it become one while the text is not shown.

**In other programs and files:** In a .docx file, Word and LibreOffice get real hidden text (they show it only when you ask them to). The same goes for RTF, OpenDocument and WordPerfect 6 files (.wpd). A WordPerfect 5.1 file has no hidden text: there it is written as ordinary text, and the list of what was not kept names it. A file from another program that contains hidden text opens with **Show All Hidden Text** set to **No**.

**Limits:** The switch is one for the whole document. You cannot show one hidden passage and keep another hidden.

### Drop Cap

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Ctrl-F8**, **6** Other, **3** Drop Cap |
| 6.2 | **Font**, **Drop Cap** on the menu bar; or **Shift-F8**, **6** Character, **8** Drop Cap |

A drop cap is a large first letter that reaches down over several lines, with the text of the paragraph beside it. Use it for the first paragraph of a chapter or an article.

1. Put the cursor anywhere in the paragraph.
2. Press **Ctrl-F8**, **6**, **3**. The menu shows:

   ```
   Drop Cap: 1 In Text; 2 In Margin; 3 Height in Lines: 3; 4 Off; 5 Edit; 6 Previous: 0
   ```

3. Choose:

| Choice | What it does |
|---|---|
| **1 In Text** | The first letter of the paragraph is enlarged and the first lines move to the right to make room. |
| **2 In Margin** | The large letter stands in the left margin and the text keeps its place. |
| **3 Height in Lines** | Type how many lines high the letter is, 2 to 9, and press **Enter**. It starts as 3. The paragraph gets a drop cap of that height at once. |
| **4 Off** | Takes the drop cap away. |
| **5 Edit** | Opens the options of the drop cap. See below. |
| **6 Previous** | Gives the paragraph a drop cap like the last one before it in the document, with all its options. |

In an empty paragraph, the first letter you type next becomes the drop cap.

Code: **[Drop Cap:3]**, or **[Drop Cap:3,Margin]**, right before the letter. The edit screen shows the paragraph as usual. View Document (**Shift-F7**, **6**), Page Mode and the printout show the large letter. The lines beside the letter stay on one page.

#### The options of a drop cap

**5 Edit** opens the screen **Edit Drop Cap Definition**. Each choice changes the drop cap of the paragraph at once. If the paragraph has no drop cap yet, it gets one.

| Choice | What it does |
|---|---|
| **1 Number of Characters To Drop** | How many characters are enlarged, 1 to 40. |
| **2 Drop First Word of Paragraph** | Yes: the whole first word is enlarged, however long it is. |
| **3 Height in Lines** | 2 to 9. |
| **4 Move Into Margin (Percent)** | How much of the drop cap stands out in the left margin. 0 is all in the text, 100 all in the margin, 50 half and half. |
| **6 Shift Text Left/Right** | No, Left or Right; with Left or Right type a distance (up to 2"). The lines beside the drop cap move that much further right (Right) or closer to it (Left). Word, RTF and ODT files keep Right (they have no Left); a WordPerfect 6 file keeps neither, and the save line names it among what was not kept. |
| **7 Wrap Text Around Drop Cap** | Yes: the lines beside the drop cap move out of its way. No: the text keeps its place and prints over the drop cap. |
| **F Font** | A font for the drop cap alone. Type its name. Leave it empty for the font of the text. |
| **B**, **U**, **I**, **O**, **S**, **C** | Bold, Underline, Italics, Outline, Shadow, Small Caps for the drop cap alone. |

The numbers are those of the 6.2 box. 6 Shift Text Left/Right is there in the 6.2 interface only.

*6.2 interface: **Shift-F8**, **6** Character, **8** Drop Cap (or **Font**, **Drop Cap...** on the menu bar) opens the box **Drop Cap** over Character Format, as 6.2 draws it: two pictures, **1** In Text (**T**) and **2** In Margin (**M**) under them, and the buttons **Edit...** (**E**), **Use Previous** (**U**), **Off** (**O**) and **Cancel**. In Text and In Margin give the paragraph its drop cap and take you back to Character Format; Off takes it away. Use Previous gives it the drop cap of the paragraph before; with none before, nothing happens. F7 and Esc go back to Character Format and change nothing.*

*Edit... opens the box **Edit Drop Cap Definition** with three frames: Size (**1** Number of Characters To Drop, **2** Drop First Word of Paragraph, **3** Height in Lines), Position (**4** Move Into Margin (Percent), **5** Adjust Paragraph Text Down, **6** Shift Text Left/Right) and Adjustments (**7** Wrap Text Around Drop Cap, **8** Allow for Descender, **9** Allow for Diacritic). A number field opens for typing with its value selected; Enter takes it, a value out of range is refused with a message and stays in its field (also with F7). The arrows ▲▼ (Up and Down in the field, or a click) change a number by one. 6 is a pop-up list; Left or Right opens the distance beside it. While 2 is marked, 1 is dim. **Font...** (**F**) opens the box **Drop Cap Font**: **1** Font (the list of the fonts; the font of the text when none is chosen), **2** Appearance (its number or **A** goes into the group, as in the Font box: Bold, Underline, Dbl Undline, Italics, Outline, Shadow, Small Caps, Redline, Strikeout), *Resulting Font*, **Normal** (all off), OK and Cancel. OK (or F7) of Edit Drop Cap Definition gives the paragraph its drop cap with these options and takes you back to Character Format; Esc changes nothing.*

*Dim, because this program does not have them: 5 Adjust Paragraph Text Down, 8 Allow for Descender, 9 Allow for Diacritic, Border/Fill... and Color... of Drop Cap Font. Height in Lines takes whole lines (6.2 also takes 2.5).*

These options are kept in a second code, **[Drop Cap Def:...]**, right before the [Drop Cap] code. It names what differs from a plain drop cap, for example **[Drop Cap Def:First Word;BOLD;25% in Margin]** or **[Drop Cap Def:2 Chars;Shift Right 0.1"]**. It holds for the drop caps that follow until the next such code. The program puts in the codes that are needed, so a change to one drop cap leaves the others as they are. WordPerfect 6.2 shows one code, [Drop Cap], for both.

**In other programs and files:**

| File | What is kept |
|---|---|
| .docx | A real drop cap of Word, with its characters, font and attributes (a shift to the right as the room between the drop cap and the text). Word knows a drop cap in the text or in the margin and nothing between: half or more in the margin is written as in the margin. A file saved by this program and opened here again comes back exactly. |
| RTF | The characters, the font and the attributes of the drop cap (a shift to the right as the room to the text). Read back: the number of characters. |
| OpenDocument | The height and the number of characters, or the first word. Always in the text, not in the margin. |
| WordPerfect 6 (.wpd) | The number of characters or the first word, the height, the percent in the margin, wrap on or off, and Bold and Italics. The font of the drop cap, its other attributes and the shift of the text beside it are not written; the list of what was not kept names them. |
| WordPerfect 5.1 | An ordinary first letter. The list of what was not kept names the drop cap. |

**Limits:** Not there from the 6.2 box: Adjust Paragraph Text Down, Allow for Descender, Allow for Diacritic, the border and fill of a drop cap, its colour, and a height with a fraction (2.5 lines is read as 3). In the 5.1 interface the font is typed, not picked from a list. The Reveal Codes name stays **[Drop Cap:3]** (6.2: [Drop Cap]), as it shows the height and In Margin.

## Center, Flush Right, Indent

| Key | Effect | Code |
|---|---|---|
| **Shift-F6** | Centres the line between the margins. Type the text, then press Enter. | [Center] |
| **Alt-F6** | Aligns the line at the right margin (for example a date at the top of a letter). | [Flsh Rgt] |
| **Alt-F6**, **Alt-F6** | Flush right with a dot leader (dots fill the gap). Alt-F6 pressed right behind a [Flsh Rgt] code, also later, with text after it, turns it into this; pressed once more, plain flush right again. At the start of the line (**Home**, **←**, or arriving there with the arrow keys) it changes nothing, with Reveal Codes on or off. Each change is one step for Undo. On the 5.1 screen the dots stand on every second column, as in 5.1, so a dot may touch the text. | [Dot Flsh Rgt] |
| **Shift-F6**, **Shift-F6** | Centred with a dot leader: dots from the left margin up to the centred text (as in 5.1 and 6.2; in 6.2 also Layout, Alignment, Center twice). WordPerfect 5.1 and 6.x files keep it; versions of this program before 2.0.10 show such a line centred without the dots. As in 5.1, Shift-F6 right behind a [Center] code (also after text on the line, or with the text already typed after it) makes it dotted, and once more plain again; at the start of a centred line (**Home**, **←**, or arriving there with the arrow keys) it changes nothing, with Reveal Codes on or off. A centred or flush right line that wraps is not stretched by Full justification: its first line prints centred (flush right), as in 5.1. A Full justified line with a right, centre or decimal tab that wraps is stretched to the right margin by the spaces after its last tab only, as in 5.1; one that took in more text than fits is squeezed over all its spaces, as in earlier versions. | [Dot Center] |
| **F4** | Indents the whole paragraph to the next tab stop, up to the next Enter. Press several times to indent further. | [→Indent] |
| **Shift-F4** | Indents the paragraph from both margins by one tab stop each (for quotations), its first line too. Text behind **Alt-F6** (Flush Right) in such a paragraph stands at the right margin itself, as in 5.1. | [→Indent←] |
| **Shift-Tab** | Margin release: moves the first line one tab stop to the left (for hanging indents: F4, then Shift-Tab). | [←Mar Rel] |
| **Ctrl-F6** | Tab Align: the text at the next tab stop is aligned on the decimal point (for columns of figures). The status line shows the align character. | [Dec Tab] |

**With a Block:** Shift-F6 asks `[Just:Center]?` and Alt-F6 asks `[Just:Right]?`. Press **Y** to centre or right-align all the blocked lines.

**Hard tabs** (tabs of a fixed kind, whatever the tab settings say): **Home**, **Tab** (left), **Home**, **Shift-F6** (centre), **Home**, **Alt-F6** (right), **Home**, **Ctrl-F6** (decimal).

## Date (Shift-F5)

Press **Shift-F5** (Date/Outline):

```
1 Date Text; 2 Date Code; 3 Date Format; 4 Outline; 5 Para Num; 6 Define: 0
```

- **1 Date Text** types today's date as ordinary text.
- **2 Date Code** inserts a code **[Date:…]** that always shows the current date (on screen and when printed). In Word (.docx), RTF and OpenDocument files it is a date field with the same format.
- **3 Date Format** chooses how dates look. As in 5.1 a full screen lists the characters with examples, and the pattern is typed on the bottom line (`Date format:`); **Enter** or **F7** takes it and goes back to the Shift-F5 menu. The characters:

| Character | Meaning |
|---|---|
| 1 | Day of the month |
| 2 | Month (number) |
| 3 | Month (word) |
| 4 | Year (all four digits) |
| 5 | Year (last two digits) |
| 6 | Day of the week (word) |
| 7 | Hour (24-hour clock) |
| 8 | Hour (12-hour clock) |
| 9 | Minute |
| 0 | am / pm |
| %, $ | In front of 1 to 9: a number below 10 gets a leading zero (`%`) or space (`$`): `%1` gives 05, `$1` gives " 5"; a month or weekday is shortened to three letters by either one: `%3` and `$3` give Jan |

Other characters are typed as they are (also a `%` or `$` that is not in front of 1 to 9). Examples: `3 1, 4` gives *November 12, 2026* (the standard); `1. 3 4` gives *12. November 2026*; `%1.%2.4` gives *12.11.2026*.

Month and day names are in English, or in German when chosen in **Shift-F1**, **4** Initial Settings, **3** Date Language, or when the text has a German language code (Shift-F8, 4, 4).

Options 4 to 6 (outlines and paragraph numbers) are described in [Styles and Outlines](Styles-and-Outlines).

*6.2 interface: **Shift-F5** opens the Date box. **1** and **2** are the same, and the box shows today's date in the format in use. **3** Date Format opens the box Date Formats: twelve formats (**1** to **9**, **A** to **C**), written with the date and time of now. The number or letter chooses one, **OK** keeps it, **Cancel** goes back to the old one, and **E** (Edit) asks for a pattern as in 5.1. C is the time with seconds; in a pattern of your own **%s** stands for the seconds (5.1 files have no such thing: saved there, the seconds are left out). Outline is **Ctrl-F5**; the letters **O**, **P** (Paragraph Number) and **D** (Define) still work in the Date box, but are not shown.*

## Format (Shift-F8)

Press **Shift-F8**. The Format screen shows four groups:

```
1 - Line        Hyphenation, Line Spacing, Justification, Margins Left/Right,
                Line Height, Tab Set, Line Numbering, Widow/Orphan Protection
2 - Page        Center Page (top to bottom), Page Numbering, Force Odd/Even Page,
                Paper Size/Type, Headers, Suppress, Footers, Margins Top/Bottom
3 - Document    Display Pitch, Redline Method, Initial Codes/Font, Summary
4 - Other       Advance, Overstrike, Conditional End of Page, Printer Functions,
                Decimal Characters, Underline Spaces/Tabs, Language, Border Options
M - Make It Fit                   Q - QuickFormat
```

The last line is not in WordPerfect 5.1: [Make It Fit](#make-it-fit) and [QuickFormat](#quickformat) come from WordPerfect 6 and are described after 4 Other.

In the 6.2 interface **Shift-F8** opens the Format box, which has nine choices and other numbers:

| Choice | 5.1 keys | 6.2 keys |
|---|---|---|
| Line | **Shift-F8**, **1** | **Shift-F8**, **1** |
| Margins (all four in one box, and the [paragraph margins](#paragraph-margins)) | **Shift-F8**, **1**, **7** and **Shift-F8**, **2**, **5**; **Shift-F8**, **1**, **P** | **Shift-F8**, **2** |
| Page | **Shift-F8**, **2** | **Shift-F8**, **3** |
| Document | **Shift-F8**, **3** | **Shift-F8**, **4** |
| Header/Footer/Watermark | **Shift-F8**, **2**, then **3**, **4** or **W** | **Shift-F8**, **5** |
| Character (Decimal/Align Character, Dot Leader Character, Overstrike, Drop Cap) | part of **Shift-F8**, **4** | **Shift-F8**, **6** |
| Other | **Shift-F8**, **4** | **Shift-F8**, **7** |
| Make It Fit | **Shift-F8**, **M** | **Shift-F8**, **8** |
| QuickFormat | **Shift-F8**, **Q** | **Shift-F8**, **9** |

The choices inside the 6.2 boxes have other numbers too. The sections below give the way in; every number is listed in [The 6.2 Interface](The-6.2-Interface). The same boxes are on the **Layout** menu of the menu bar.

Press the number of a group. In each group screen, the current value of every setting is shown on the right. Press the number of a setting to change it.

- For a **Yes/No** setting, press **Y** or **N**. The value it has now is shown first (`Yes (No)` or `No (Yes)`); **Enter** keeps it.
- For a **choice**, the choices appear at the bottom; press the number or first letter.
- For **values**, type the value and press **Enter** (for two values, Enter moves to the second one).
- **F7** (Exit) returns to the document. **Esc**, **Enter** or **0** go back one screen.

The new setting is inserted as a code at the cursor position.

**With a Block on**, Shift-F8 asks `Protect block?` (6.2 interface: it opens the Format box; Block Protect is **7**, **1**). Answer **Y** to keep the blocked text together on one page ([Block Pro:On] … [Block Pro:Off]).

### 1 Line

*6.2 interface: **Shift-F8**, **1** Line. The choices are numbered 1 Tab Set, 2 Justification, 3 Line Spacing, 4 Line Numbering, 5 Paragraph Borders, 6 Hyphenation, 7 Hyphenation Zone, 8 Line Height, M Margins. Widow/Orphan Protect is **Shift-F8**, **7** Other, **3**.*

| Option | What it does |
|---|---|
| **1 Hyphenation** | Yes switches automatic hyphenation on from here. Long words at the end of a line are then divided according to the language's hyphenation rules. See also "Prompt for Hyphenation" in [Setup](Setup). |
| **2 Hyphenation Zone** | Left and right zone in per cent of the line width (standard 10% and 4%). A smaller zone means more hyphenation. The right zone also says how far a fully justified line may run past the right margin before its spaces are squeezed (see 3 Justification); in an indented paragraph it is that part of the indented line, from the first line on. With hyphenation on, the part of a divided word and its hyphen may end within this zone in a fully justified line. |
| **3 Justification** | 1 Left, 2 Center, 3 Right, 4 Full (both margins straight; as in 5.1, a word that begins at the right margin or before it stays on the line when it ends within the right hyphenation zone behind the margin, 4% of the line unless set otherwise, and the spaces of the line shrink for it; the *Word Spacing Justification Limits* do not change where a line ends, they say how it is printed), 5 Full, All Lines (from WordPerfect 6; see [Full, All Lines](#full-all-lines) below). A justification code holds from where it stands to the next one, for every line of its paragraphs, on the screen and on paper. Center and Right place each line by the width of its text on paper, in any font and size, as 5.1 prints it: a centred line has its middle halfway between the margins, a line under Right ends at the right margin (the edit screen shows it by character columns). Set behind text on a line, it ends that line in front of it, as in 5.1 (the line is one that wrapped: under Full it is stretched to the margin). A new document starts with Full, as in 5.1, or with Left, as in 6.2: the Work Like row **N** New Documents Start with decides ([Setup](Setup#o-work-like)). |
| **4 Line Height** | 1 Auto (follows the font size) or 2 Fixed (type a height, for example 0.25"). With Auto a proportional font gets its point size and 2 points of leading (9 point type on 11 point lines, 12 on 14), a typewriter font such as Courier New its point size and no more (12 point Courier: six lines to the inch), as in WordPerfect 5.1 and 6.2. Fixed offers the height Auto gives at the cursor. |
| **5 Line Numbering** | Numbers the lines in the left margin, for legal and translation work. Answer Y, then set: 1 Count Blank Lines, 2 Number Every n Lines, 3 Position of Number from Left Edge, 4 Starting Number, 5 Restart Numbering on Each Page. Press F7 when done. Answer N to switch it off from here. |

**Line numbers on alternating sides** (left on odd pages, right on even ones, as for facing pages): put the Line Numbering code into the headers instead of the text, as in 5.1. Create Header A on **Odd Pages** and, inside it, set Line Numbering with the position at the left (for example 0.4"); create Header B on **Even Pages** with Line Numbering at the right (for example 8.1"). A header may be otherwise empty. The Line Numbering code in the header printed on a page sets the numbers of that page; one in the text itself still counts from where it stands.
| **6 Line Spacing** | 1 for single, 2 for double, 1.5 and so on. The text screen shows it too, as 5.1 and 6.2 do: from 1.5 on a blank row stands below each line, from 2.5 on two, and so on; both kinds can be on one screen, also in notes, headers and footers and with Reveal Codes. To have more room between the lines only while you work, set 1.5 at the top of the text and delete the `[Ln Spacing:1.5]` code before you print. |
| **7 Margins Left/Right** | The distance from the left and right edges of the paper (standard 1"). |
| **8 Tab Set** | Opens the tab ruler (see below). |
| **9 Widow/Orphan Protection** | Yes keeps a paragraph from leaving a single first or last line alone at the bottom or top of a page. |
| **B Paragraph Borders** | A box around paragraphs, with or without a grey fill. From WordPerfect 6. Choose 1 Border Style, 2 Fill (percent of black) or 3 Border Off. See [Graphics](Graphics#borders-alt-f9-7). |
| **P Paragraph Margins** | Left and right margin adjustment, first line indent and paragraph spacing. From WordPerfect 6. See [Paragraph Margins](#paragraph-margins) below. |

#### Setting tabs

*6.2 interface: **Shift-F8**, **1** Line, **1** Tab Set, or **Layout**, **Tab Set**. The Tab Set box has letters of its own; see the second table below.*

**Shift-F8**, **1**, **8** shows the tab ruler with the current tab stops (the standard is a tab every 0.5"). The cursor starts at the left margin. The bottom of the screen names the keys:

| Key | What it does |
|---|---|
| **Left**, **Right** | Move along the ruler. |
| **Up**, **Down** | Move to the tab stop before or after the cursor. |
| **L**, **C**, **R**, **D** | Set a Left, Centre, Right or Decimal tab at the cursor. |
| A **number**, then **Enter** | Sets a left tab at that position, for example `3` or `4.5`, and moves the cursor there. |
| Two numbers with a comma, then **Enter** | Sets tabs at even distances: `1,2` sets a tab at 1" and then every 2". The tabs that stood from the first position on are replaced. |
| **Del** | Clears the tab at the cursor. |
| **Ctrl-End** (Delete EOL) | Clears all tabs from the cursor to the right. |
| **T** | Switches the type between `Absolute` (measured from the left edge of the paper) and `Relative to Margin` (measured from the left margin; these tabs move with the margin). |
| **F7** (Exit) | Saves the tab settings and inserts a **[Tab Set]** code. **Esc** leaves without a change. |

A **dot leader** fills the room before a tab with dots (a dot and a space, see [Dot Leader Character](#dot-leader-character)); this holds for left tabs too, which fill the room up to the tab stop. Put the cursor on a tab of the ruler and press the **period** (`.= Dot Leader`): the tab is shown reversed and has a dot leader; a second period takes it away. A period typed inside a number is its decimal point, so type `0.5`, not `.5`, for a tab at half an inch. For a single line, **Alt-F6**, **Alt-F6** also gives dots.

In the 6.2 interface the Tab Set box shows the ruler, the tabs under it and the text from the line of the cursor on:

| Key in the 6.2 Tab Set box | What it does |
|---|---|
| **L**, **R**, **C**, **D** | Left, Right, Center or Decimal tab at the cursor |
| **T** | Dot Leader, for the tab at the cursor and the next ones you set |
| **B**, **E** | Absolute, Relative |
| **S**, a number, **Enter** | Set Tab at that position |
| **P**, a distance, **Enter** | Repeat Every: tabs at that distance from the cursor on |
| **O** or **Del** | Clear One |
| **A** | Clear All |
| **F7** or **Enter** | OK |

#### Paragraph Margins

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F8**, **1** Line, **P** Paragraph Margins, then **1** to **4** |
| 6.2 | **Shift-F8**, **2** Margins, then **5** to **8**; or **Layout**, **Margins** |

The document margins say where the text stands on the paper. The paragraph margins change single paragraphs without a new margin for the page: a quotation that stands further in, a first line that starts further in than the rest, some room between two paragraphs.

| Choice (5.1 / 6.2) | What it does | Code |
|---|---|---|
| **1** / **5 Left Margin Adjustment** | Added to the left margin. `0.5"` moves the paragraph half an inch in; a value with a minus sign moves it out. | [Lft Mar Adj:0.5"] |
| **2** / **6 Right Margin Adjustment** | Added to the right margin in the same way. | [Rgt Mar Adj:0.5"] |
| **3** / **7 First Line Indent** | How far the first line of every paragraph starts to the right of the other lines. With a minus sign the first line starts to the left of them (a hanging indent). | [First Ln Ind:0.3"] |
| **4** / **8 Paragraph Spacing** | The distance from the last line of a paragraph to the first line of the next, in lines. `1` is the usual line; `1.5` leaves half a line of room, `2` a whole line. | [Para Spacing:1.5] |

1. Put the cursor in the first paragraph that is to change.
2. Press **Shift-F8**, **1**, **P** (6.2 interface: **Shift-F8**, **2**).
3. Press the number of the setting, type the value and press **Enter**.
4. Press **F7**.

The setting holds from that paragraph to the end of the document, or to the next code of its kind. To go back, set the adjustments and the indent to `0"` and the spacing to `1` in the first paragraph that is to be as before. The code always stands at the start of the paragraph, wherever in it the cursor was. Setting a value again in the same paragraph changes its code.

The edit screen shows the margins and the indent. The room between paragraphs shows in Page Mode, in View Document and on paper.

**In other programs and files:** A .docx file gets the indents and the spacing of Word (left, right, first line, space after), and Word and LibreOffice show them. RTF and OpenDocument get them too. A WordPerfect 6 file (.wpd) keeps the four codes as they are, in both directions. In a WordPerfect 5.1 file the two adjustments become part of the left and right margin; the first line indent and the paragraph spacing are left out, and the list of what was not kept names them.

**Limits:** The codes do not change text in table cells. You cannot set them for a Block only: put a second code where the old values are to return. Read from a .docx, RTF or OpenDocument file made by another program, the first line indent and the space after a paragraph come back as these codes; left and right indents come back as margins.

#### Full, All Lines

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F8**, **1** Line, **3** Justification, **5** Full, All Lines |
| 6.2 | **Shift-F8**, **1** Line, **2** Justification, **5** Full, All Lines |

With Full justification the last line of a paragraph ends where its text ends. With Full, All Lines every line reaches the right margin, the last line too and also a line of two words. Use it for a heading or a short line that is to fill the whole width.

1. Put the cursor where the justification is to start.
2. Press **Shift-F8**, **1**, **3**, **5** (6.2 interface: **Shift-F8**, **1**, **2**, **5**).
3. Press **F7**.

Code: **[Just:Full, All Lines]**. Choose another justification where it is to end. The edit screen shows the text unjustified, as with Full; Page Mode, View Document and the printout show it spread out. Only the spaces between words are widened: a line of one word stays as it is.

**In other programs and files:** .docx (Word calls it Distributed), RTF, OpenDocument and WordPerfect 6 files keep it. A WordPerfect 5.1 file gets Full, and the list of what was not kept says so.

The menu bar of the 6.2 interface has it too: **Layout**, **Justification**, **Full, All Lines**.

### 2 Page

*6.2 interface: **Shift-F8**, **3** Page. The choices are numbered 1 Page Numbering, 2 Center Page, 3 Center Pages, 4 Paper Size/Type, 5 Labels, 6 Subdivide Page, 7 Envelope, 8 Double-sided Printing, 9 Suppress, B Page Borders, D Delay Codes, F Force Odd/Even Page, H Headers, M Margins, O Footers, W Watermarks.*

| Option | What it does |
|---|---|
| **1 Center Page (top to bottom)** | Centres the text of this page vertically (for title pages, short letters). Put it at the top of the page. |
| **2 Force Odd/Even Page** | 1 Odd or 2 Even: forces this page to have an odd or even number (for example so that chapters start on a right-hand page). |
| **3 Headers** | Header A and Header B. See [Footnotes, Endnotes, Headers and Footers](Footnotes-Endnotes-Headers-and-Footers). |
| **4 Footers** | Footer A and Footer B. Same page. |
| **5 Margins Top/Bottom** | The top and bottom margins (standard 1"). |
| **6 Page Numbering** | See below. |
| **7 Paper Size/Type** | See below. |
| **8 Suppress (this page only)** | Leaves out page numbers, headers, footers or watermarks on the current page only (for example on the first page of a letter). See [Leaving out headers and footers on one page](Footnotes-Endnotes-Headers-and-Footers#leaving-out-headers-and-footers-on-one-page). |
| **W Watermarks** | Watermark A and Watermark B: text printed in light grey behind the text of the page. From WordPerfect 6. See [Footnotes, Endnotes, Headers and Footers](Footnotes-Endnotes-Headers-and-Footers#watermarks). |
| **E Envelope** | Makes an envelope for the letter on the screen. From WordPerfect 6. See [Envelope](#envelope) below. |
| **B Page Borders** | A box around the text of every page. From WordPerfect 6. See [Graphics](Graphics#borders-alt-f9-7). |
| **V Subdivide Page (Columns x Rows)** | Several small pages on one sheet. From WordPerfect 6. See [Subdivide Page](#subdivide-page) below. |
| **L Double-sided Printing** | None, Long Edge or Short Edge. From WordPerfect 6. See [Double-sided Printing](#double-sided-printing) below. |
| **D Delay Codes** | Codes that start a number of pages later. From WordPerfect 6. See [Delay Codes](#delay-codes) below. |
| **G Center Pages** | Centres every page from here on, top to bottom, until you switch it off. From WordPerfect 6. See [Center Pages](#center-pages) below. |
| **T Header/Footer Distance** | The room between a header and the text, and between the text and a footer. From WordPerfect 6. See [Footnotes, Endnotes, Headers and Footers](Footnotes-Endnotes-Headers-and-Footers#the-room-below-headers-and-above-footers). |

#### Center Pages

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F8**, **2** Page, **G** Center Pages |
| 6.2 | **Shift-F8**, **3** Page, **3** Center Pages |

Center Page centres one page. Center Pages centres that page and every page after it, until you switch it off.

1. Put the cursor on the first page to be centred.
2. Press **Shift-F8**, **2**, **G** and answer **Y**.
3. Go to the first page that should start at the top again, press **Shift-F8**, **2**, **G** and answer **N**.

The codes are **[Cntr Pgs:On]** and **[Cntr Pgs:Off]**.

**In other programs and files:** Kept in this program's own .docx files and in WordPerfect 6 files (.wpd). Word and other programs get the vertical centring when the code stands at the start of the document (.docx and RTF). A WordPerfect 5.1 file cannot hold it; saving as 5.1 lists it as not kept.

**Limits:** In Word the centring holds for the whole document, not from a page in the middle.

#### Page numbering

*6.2 interface: **Shift-F8**, **3** Page, **1** Page Numbering. There the choices are **1** Page Number Position, **2** Page Number, **6** Page Number Format and **7** Insert Formatted Page Number.*

**Shift-F8**, **2**, **6** shows:

| Choice | What it does |
|---|---|
| **1 New Page Number** | The number this page should have. Type a number (for example `5`) or a Roman numeral (for example `iv`) for Roman page numbers. Code: **[Pg Num:5]**. |
| **2 Page Number Style** | The text printed around the number. `^B` stands for the number, for example `Page ^B` or `- ^B -`. |
| **3 Insert Page Number** | Puts the page number (in the current style) into the text at the cursor, for example inside a header. |
| **4 Page Number Position** | Shows a picture of the page. Press **1** to **3** for top left, centre or right on every page, **4** for alternating top corners, **5** to **7** for bottom left, centre or right, **8** for alternating bottom corners, **9** for no page numbers. |

A new document has no page numbers (`No page numbering`).

#### Numbering methods, secondary page, chapter and volume numbers

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F8**, **2** Page, **6** Page Numbering, then **M** Numbering Method and More (method, increase, decrease, display); **E** Secondary Page Number; **C** Chapter Number; **V** Volume Number |
| 6.2 | **Shift-F8**, **3** Page, **1** Page Numbering, then **2** Page Number, **3** Secondary Page Number, **4** Chapter, **5** Volume |

A document has four numbers. The page number and the secondary page number go up by one on every page. The chapter number and the volume number change only when you say so. The secondary page number is for a second count, such as the pages of the whole book beside the pages of the chapter.

Each of the four opens the same small screen:

| Choice | What it does |
|---|---|
| **1 New Number** | The number from here. You may type it as it is written: `4`, `iv`, `IV`, `e` or `E`; the method follows what you typed. The letters i, v, x, l, c, d and m are read as Roman numerals (`d` is 500), so type `4` and choose a letter method for d. |
| **2 Numbering Method** | **1** Numbers, **2** Lower Letters, **3** Upper Letters, **4** Lower Roman or **5** Upper Roman. |
| **3 Increment Number** | Answer **Y**: one more than before. Use it at the start of each chapter. |
| **4 Decrement Number** | Answer **Y**: one less than before. |
| **5 Display in Document** | Answer **Y**: puts the number into the text at the cursor. |

Press **F7** when done. The codes are named after the number: **[Pg Num Meth:Uppercase Roman]**, **[Sec Pg Num Set:3]**, **[Chap Num Inc]**, **[Vol Num Dec]**, **[Chap Num Disp]**. A new page number in numbers or small roman numerals is the code of 5.1, **[Pg Num:5]** or **[Pg Num:iv]**.

To number the pages `2-1`, `2-2` and so on with the chapter:

1. At the start of each chapter set the chapter number (or use Increment) and set the page number to 1.
2. Choose Page Number Style (6.2: **6** Page Number Format) and type `[chpt #]-[page #]`.
3. Choose a Page Number Position.

In the style you write the numbers by name: `[page #]` (or `^B`), `[scndy pg #]`, `[chpt #]` and `[vol #]`, with any text around them. Insert Page Number (6.2: **7** Insert Formatted Page Number) puts the whole style into the text. In a header or footer use Display in Document or Insert Page Number.

The text screen, Page Mode, View Document and the printed page all show the numbers as they are at that place.

**In other programs and files:** All of it is kept in this program's own .docx files and in WordPerfect 6 files (.wpd), read and written. Word, LibreOffice and RTF get the first page number of the document and its method (numbers, letters, roman). Chapter, volume and secondary page numbers have no place in those programs. A WordPerfect 5.1 file keeps the page number in the text (`^B`) and new page numbers in numbers and small roman numerals; saving as 5.1 lists the rest as not kept.

**Limits:** There is no list to pick the number names from (6.2: Number Codes, F5); type them. The page number at the edge of the page takes the font of the document; there is no Font/Attributes/Color for it.

#### Paper size and type

*6.2 interface: **Shift-F8**, **3** Page, **4** Paper Size/Type. The box has **1** Select, **2** Create, **3** Edit, **4** Delete, **Y** Copy and **N** Name Search. Label papers have a list of their own: **Shift-F8**, **3**, **5** Labels.*

**Shift-F8**, **2**, **7** shows the list of paper definitions with their size, type and labels:

```
Paper type and Orientation     Paper Size        Type          Labels
Standard                       8.5" x 11"        Standard
Standard Landscape             11" x 8.5"        Standard
A4                             8.27" x 11.69"    Standard
A4 Landscape                   11.69" x 8.27"    Standard
A5                             5.83" x 8.27"     Standard
Legal                          8.5" x 14"        Standard
Legal Landscape                14" x 8.5"        Standard
Envelope                       9.5" x 4"         Envelope
Envelope DL                    8.66" x 4.33"     Envelope
Envelope C5                    9.02" x 6.38"     Envelope
Half Sheet                     5.5" x 8.5"       Standard
US Government                  8" x 11"          Standard
Letterhead                     8.27" x 11.69"    Letterhead
Bond                           8.27" x 11.69"    Bond
Transparency                   8.27" x 11.69"    Transparency
Cardstock                      8.27" x 11.69"    Cardstock
Labels 3 x 10 (Letter)         8.5" x 11"        Labels        3 x 10
Labels 3 x 8 (A4, 70 x 36 mm)  8.27" x 11.69"    Labels        3 x 8
[ALL OTHERS]                   8.5" x 11"        [ALL OTHERS]
```

| Choice | What it does |
|---|---|
| **1 Select** (or Enter) | Uses the highlighted paper from here. Code: **[Paper Sz/Typ:11" x 8.5",Standard]**. A paper chosen at the very beginning of the document becomes the document's page size. |
| **2 Add** | Creates a new paper definition. You choose the paper type (Standard, Bond, Letterhead, Labels, Envelope, Transparency, Cardstock, [ALL OTHERS] or Other) and then the size (one of nine sizes, or **O** Other to type width and height). |
| **3 Copy** | Copies the highlighted definition so you can change it. |
| **4 Delete** | Removes a definition, after `Delete paper definition? No (Yes)`. |
| **5 Edit** | Changes a definition: **1** Paper Size, **2** Paper Type, **4** Prompt to Load, **5** Location, **8** Labels, **N** Name. |
| **N** | Name search. |

#### Location and Prompt to Load

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F8**, **2**, **7**, **5** Edit, then **4** Prompt to Load or **5** Location |
| 6.2 | **Shift-F8**, **3**, **4**, **3** Edit, then **4** Paper Location or **5** Prompt to Load; for labels: **Shift-F8**, **3**, **5**, **3** Edit, **I** Printer Info |

Each paper definition says where its paper comes from and whether the program waits for you to load it.

- **Location**: **1** Continuous (the paper is always in the printer), **2** Bin Number (then type the number of the tray) or **3** Manual (you feed each sheet by hand).
- **Prompt to Load**: **Yes** means the program asks you to load this paper before it prints.

Leave the Edit screen with **Enter** or **F7** to keep the change; **Esc** forgets it.

When you print the full document or a page from the Print screen (**Shift-F7**, **1** or **2**), the program looks at the paper codes in the document. If one of them is set to Prompt to Load **Yes** or to Location **Manual**, a question names the paper: `Load the paper "Standard" into the printer; G Go, Esc Stop:`. Load it and press **G** or **Enter** to print; press **Esc** to stop without printing. The question comes once for all such papers.

The details of the 6.2 lists show the Location and Prompt to Load of the highlighted definition.

**Where it is kept:** in the file `paperfeed.txt` in the settings folder, beside the paper definitions (`papers.txt`). A renamed definition keeps its settings; a deleted one loses them.

**Limits:** The bin number is kept and shown only. The printer's own settings choose the tray. Printing a document from disk, a block or several pages does not ask.

#### Labels

A paper definition of type *Labels* has a label form. Two come with the program: `Labels 3 x 10 (Letter)` and `Labels 3 x 8 (A4, 70 x 36 mm)`.

1. Press **Shift-F8**, **2**, **7**, move to a label paper and press **1** Select.
2. Type the text of the first label.
3. Press **Ctrl-Enter** to end the label and start the next one.

Each page of text is printed on one label.

To make a label form of your own, add or edit a paper (**2** Add or **5** Edit), press **8** Labels and answer **Y**. The screen *Format: Labels* asks for **1** Label Size (width, height), **2** Number of Labels (columns, rows), **3** Top Left Corner, **4** Distance Between Labels and **5** Label Margins.

*6.2 interface: **Shift-F8**, **3** Page, **5** Labels shows the label definitions alone, with **1** Select, **2** Create, **3** Edit, **4** Delete, **F** Labels Off and **N** Name Search. **3** Edit has all of a label definition in one box: **1** Label Description (its name), **2** Label Paper Size (the sheet), **3** Label Size, **4** Number of Labels, **5** Top Left Corner, **6** Distance Between Labels, **7** Label Margins and **I** Printer Info (Location and Prompt to Load).*

#### Built-in label sheets

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | not there (the Paper Size/Type list shows only your own definitions) |
| 6.2 | **Shift-F8**, **3** Page, **5** Labels |

The Labels list has 37 common label sheets besides your own definitions. Your definitions come first. The built-in sheets follow and are marked *built-in* at the right; the details below the list say *Labels (built-in)*.

- Letter sheets (8.5" x 11"), by their usual product numbers: 5160, 5260 (address, 3 x 10), 5161, 5261 (2 x 10), 5162, 5262 (2 x 7), 5163, 5263 (shipping, 2 x 5), 5164 (2 x 3), 5168 (2 x 2), 5126 (half sheets), 5165 (full sheet), 5167, 5267 (return address, 4 x 20), 5195 (4 x 15), 5266 and 5366 (file folder, 2 x 15). Where two numbers share a layout, both are in the name, such as `5160 / 8160 Address 3 x 10`.
- A4 sheets: L7159, L7160, L7161, L7162, L7163, L7165, L7166, L7167, L7168, L7169 and L7173, and the common sheets without gaps named by their layout, such as `A4 3 x 8 (70 x 36 mm)` or `A4 2 x 4 (105 x 74 mm)`.

To use one:

1. Press **Shift-F8**, **3**, **5**.
2. Move to the sheet and press **1** Select. Or press **N**, type the start of its name (`5160`, `L7160`) and press **Enter**: that selects the sheet found.

The code is the same as for your own label papers.

**Edit** on a built-in sheet makes a copy of it among your definitions and edits the copy; the built-in sheet stays as it is. **Delete** on a built-in sheet is refused.

**Where it is kept:** the built-in sheets are part of the program. Copies you make are kept with your other paper definitions (`papers.txt`).

**Limits:** Check the measurements against your sheets before printing many labels: makers change their sheets now and then. Name badge and diskette sheets are not in the list; make them yourself with **2** Create.

#### Envelope

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F8**, **2** Page, **E** Envelope |
| 6.2 | **Shift-F8**, **3** Page, **7** Envelope, or **Layout**, **Envelope** |

Envelope makes an envelope for the letter on the screen and adds it to the document as its last page. Use it when you have written a letter and want the envelope to go with it.

1. Press **Shift-F8**, **2**, **E**.
2. Choose the envelope size: **1** #10 (9.5" x 4.13"), **2** #9 (8.88" x 3.88"), **3** 6 3/4 (6.5" x 3.63"), **4** DL (220 x 110 mm) or **5** C5 (229 x 162 mm). (**6** Options opens the Envelope box; see below.)
3. The **return address** appears, as you used it last time. Change it or leave it empty, then press **F7**.
4. The **mailing address** appears. The program looks for it in the letter: the first three to six short lines that follow each other. If you had the address blocked (**Alt-F4**) before you started, the blocked text is taken. Correct it if needed, then press **F7**.

The envelope is now the last page of the document, after a hard page break, with its own paper size and margins. Headers, footers, watermarks and the page number that the letter has are turned off for it (with **[Pg Num Pos:None]** and **[Header A:Discontinue]** and the like among its codes, as WordPerfect 6.2 does), so that nothing of the letter prints on the envelope; the same when the envelope is printed by itself. Print it with **Shift-F7**, **2** Page while the cursor is on that page. To remove it, delete from its **[HPg]** code to the end in Reveal Codes.

You can also make an envelope by hand, as in 5.1: select one of the *Envelope* papers (**Shift-F8**, **2**, **7**) at the start of a separate document, type the address, and print.

**The Envelope box.** In the 6.2 interface, Envelope (also **Alt-F12**) opens the box of 6.2 with all the choices at once; it is described after the table. In the 5.1 interface **6** Options on the size line opens a screen with these choices and letters:

| Choice | What it does |
|---|---|
| **E Envelope Size** | The sizes above, the sizes of your own, and **Create**: type a name, the width and the height. Your sizes are kept in the settings for next time. |
| **O Omit Return Address** | **Y**: the envelope has no return address (for envelopes with one printed on them). |
| **S Save Return Address as Default** | **Y**: the return address is kept and offered the next time. |
| **R Return Address**, **M Mailing Address** | Opens the address for editing. Press **F7** to come back to the box. |
| **B POSTNET Bar Code** | The ZIP code for a bar code above the mailing address (5, 9 or 11 digits). Leave it empty for none. |
| **U Setup** | **B** Bar Code: made *From the Mailing Address* (the field is filled in with the ZIP code found in the last line of the address that has one), *Typed* (the standard: the field starts empty) or *None* (the field is not in the box). **A** Address Positions: where the return address and the mailing address start, across from the left edge and down from the top edge of the envelope. **C** Create Envelope Size, as above. |
| **I Insert** | Adds the envelope to the end of the document. |

1. Press **Shift-F8**, **2**, **E**, **6** Options (6.2 interface: **Shift-F8**, **3**, **7**).
2. Check the size, the addresses and the bar code; change what you need.
3. Press **I** Insert.

**The Envelope box of the 6.2 interface** is laid out and works as 6.2's:

| Choice | What it does |
|---|---|
| **1 Envelope Size** | A drop-down list over its field: an edit line on top (type the start of a name to find it), the sizes with their measurements (`*` before the one chosen) and a scroll bar. Up/Down and Enter choose. The sizes are named as in 6.2, *Envelope (COM 10)* and so on; sizes of your own are made in Setup. The size chosen stays for the next envelope. |
| **2 Omit Return Address**, **3 Save Return Address as Default** | Check boxes: the number, the highlighted letter, Space or a click turns them on and off; the focus stays where it was. With **3** on, the return address is the default from then on (it is there each time the box opens); **3** is off again the next time. |
| **4 Return Address**, **5 Mailing Address** | Two frames side by side. The number (or **R**, **M**, a click, or **Tab** into the frame) starts typing there: the numbers of the box disappear and the frame's bottom line says *Press F7 when done.* **Enter** starts a new line (more lines than the frame shows scroll), **Tab** types a tab, **Shift-Tab** goes back to the tab before, the arrow keys, Home, End, Backspace and Del work as usual. Only **F7** ends it; the focus is then on Insert. **Esc** does nothing there: what you typed stays and you go on typing (6.2 opens the Undelete box of the document here, whose Discard Changes would throw the typing away). When the box opens, the return address is the default one and the mailing address is the block, or else the first lines of the document down to the first empty line. |
| **6 Last Return Addresses**, **7 Last Mailing Addresses** | The closed field shows the address used last, on one line. The number opens a drop-down list as with **1**: the addresses used before (up to ten of each, the last one first), each on one line. Enter puts the one with the bar into its frame, with its lines. They are kept in the file `envelope_addresses.txt` in the settings folder, read when the box opens; an address of more than 20 lines or 2,000 characters is used for the envelope but not kept in the lists. When the file cannot be read (no permission, a network folder away) it is left alone and the status line says that the addresses are not kept; a damaged file is kept beside it as `envelope_addresses.txt.bad` before a new one is written. |
| **8 POSTNET Bar Code** | Opens a frame for the ZIP code (5, 9 or 11 digits); Enter or F7 ends it, empty for none. The code stands two blanks after the colon. Not in the box when Setup says *Remove Bar Code Option*. With *Automatically Create Bar Code* it follows a ZIP code at the end of the mailing address. |
| **Setup... Shft+F1** | Envelope Setup (below). **F7** or OK there comes back to the box. |
| **Print** (**P**) | Prints the envelope by itself, on the printer chosen in Print, and closes the box; the document is not changed. The page is printed as Insert would make it at the end of the document, with the document's Initial Codes and the font in force there. |
| **Insert** (**I**, **Enter**) | Adds the envelope to the end of the document and closes the box (below). |
| **Close** (**F7**) | When a mailing address is typed it asks *Close the Envelope dialog and clear the address fields?* (**No** is the default: Enter, N or Esc go back to the box). Yes, or no mailing address, closes the box. Nothing of it is kept; only a return address saved with **3**. |
| **Cancel** (**Esc**) | Closes the box without asking and without keeping anything. |

**Tab** goes from Insert to Close, Cancel, 1, 2, 3 and into the return address frame; **Shift-Tab** from Insert to Print, Setup, into the bar code, then 7 and 6, as in 6.2. The arrow keys move the focus without starting to type. Print and Insert put the two addresses at the top of the lists 6 and 7; the next time the box opens empty again.

**Envelope Setup** (**Shift-F1** in the box) is laid out as 6.2's: **1 Envelope Size**, the list of sizes with the buttons **Select** (the size with the bar is the envelope's), **Create...** (a size of your own: a name, the width and the height, kept in the settings), **Address Positions...** (where the return address and the mailing address start, across from the left edge and down from the top of the envelope; it shows 6.2's places until you change them) and **Name Search** (type the start of a name); **2 Bar Code Creation**: *Automatically Create Bar Code*, *Manually Enter Bar Code* (the standard) or *Remove Bar Code Option*; **3 Bar Code Position**: *Above Address* (the standard) or *Below Address*. **2** and **3** open their group in place: a number, the letter or Up/Down and Enter choose. OK (**F7**) keeps what was chosen, Cancel (**Esc**) puts it back (a size made with Create... stays).

**What Insert writes** (as 6.2 writes it, in this program's codes): at the end of a document with text a hard page break first (none in an empty document, none more when the document ends with one; text columns still on are turned off before it, as **[Col Off]**), then **[L/R Mar:0.3",0.3"][T/B Mar:0.3",0.3"][Ln Num:Off][Paper Sz/Typ:9.5" x 4.13",Envelope (COM 10)]**, the return address (an empty line when there is none or it is omitted), **[L/R Mar:4.5",0.3"][AdvToLn:2.06"]**, the bar code on a line of its own (above or below the address, as Setup says) and the mailing address. On a COM 10 envelope the mailing address starts 4.5" from the left and 2.06" from the top, as in 6.2; on the other sizes at half the width less a quarter inch and half the height. A document that holds nothing but codes that format (no text, no tab, note, box or table) counts as empty. With Track Changes on, the envelope is marked as inserted. A mailing address longer than the envelope has room for goes on on the next page, as in 6.2 (on a COM 10 envelope ten lines fit). No message is shown. Envelope does nothing while a footnote, header or other text of its own is being edited, as in 6.2 (in the 5.1 interface the status line says why).

With Bar Code set to *From the Mailing Address*, the 5.1 steps without the box also put a bar code on the envelope when the address has a ZIP code.

In the 5.1 steps and the 5.1 Envelope screen the bar code is a **[Bar Code]** code on a line of its own right above the mailing address (see [POSTNET Bar Code](#postnet-bar-code)). The return address position becomes the margins of the envelope page; the mailing address gets its own left margin and, when you changed its position, an **[AdvToLn]** code that moves it to its line. Text columns still on at the end of the document are turned off before the envelope; with Track Changes on, the envelope is marked as inserted. The text screen shows the addresses one below the other; the printed page, the PDF, Page Mode and View Document show them in their places.

**In other programs and files:** The envelope is an ordinary page with ordinary codes (paper size, margins, advance, text), so other programs get it as the last page of the document. The bar code is kept as described in [POSTNET Bar Code](#postnet-bar-code). The sizes of your own, the bar code setting and the saved return address are kept in the settings of the program, not in the document. A return address with a `|` or `\` of its own is kept under a second key beside the one version 2.0.9 reads; 2.0.9 shows it without any odd character, only a `|` there starts a new line. If 2.0.9 changes the address afterwards, its address is the one used.

**Limits:** In the 5.1 interface the bar code always stands above the address, the lists of the last addresses used are not there, and the box has no Print button: insert the envelope and print its page. The address positions are set for each envelope; they are not kept with a size (choosing the same size again keeps them, another size drops them).

#### Subdivide Page

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F8**, **2** Page, **V** Subdivide Page |
| 6.2 | **Shift-F8**, **3** Page, **6** Subdivide Page |

Subdivide Page divides the sheet into columns and rows of small pages, called logical pages. Use it for folded programmes, cards, tickets and booklets.

1. Put the cursor on the first page that should be divided.
2. Press **Shift-F8**, **2**, **V**.
3. Type the columns and rows, for example `2 x 1` (or `2,1`), and press **Enter**.
4. Press **F7**.

The code **[Subdivide Page:2,1]** is put at the top of the page the cursor is on and holds from that page. To turn it off again, type `1 x 1`: the code is then **[Subdivide Page:Off]**.

- The text fills one logical page, then the next: across the sheet first, then down. **Ctrl-Enter** ends a logical page.
- Every logical page has the margins of the document. Two columns on landscape Letter paper give pages 5.5" wide; with 1" margins 3.5" are left for the text. Make the margins smaller if that is too narrow.
- Headers, footers and page numbers are printed on every logical page. `Pg` on the status line counts logical pages.
- **Shift-F7**, **2** Page and **5** Multiple Pages count sheets, not logical pages.

To print the logical pages as a folded booklet see [Printing](Printing-View-Document-and-PDF#booklet).

**In other programs and files:** The division is kept in this program's own .docx files and in WordPerfect 6 files (.wpd). Word has only "2 pages per sheet": a sheet divided in two (2 columns on landscape paper, or 2 rows on portrait paper) opens that way in Word. Any other division opens in Word as full pages, and so does every division in LibreOffice. A WordPerfect 5.1 file cannot hold it; saving as 5.1 lists it as not kept.

**Limits:** A paper of type Labels is not subdivided.

#### Double-sided Printing

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F8**, **2** Page, **L** Double-sided Printing |
| 6.2 | **Shift-F8**, **3** Page, **8** Double-sided Printing |

Double-sided Printing tells the printer to print on both sides of the paper. Use it for long documents and for booklets.

1. Press **Shift-F8**, **2**, **L**.
2. Choose:

| Choice | What it does |
|---|---|
| **1 None** | One side only. |
| **2 Long Edge** | The sheets are turned over their long edge, as the pages of a book. |
| **3 Short Edge** | The sheets are turned over their short edge, as a note pad. Use this for a booklet on landscape paper. |

3. Press **F7**.

The code **[Dbl-Sided Print:Long Edge]** is put at the top of the current page. One setting holds for the whole print job: the last such code in the document.

The setting also says where the bound edge is for the Binding Offset (see [Printing](Printing-View-Document-and-PDF#binding-offset)).

**In other programs and files:** Word keeps this setting with the printer, not in the file, so Word does not see it. A WordPerfect 6 file (.wpd) keeps it. A WordPerfect 5.1 file does not; saving as 5.1 lists it as not kept.

**Limits:** The printer must be able to print on both sides; one that cannot prints single sides. A PDF has no sides, so there the setting does nothing.

#### Delay Codes

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F8**, **2** Page, **D** Delay Codes |
| 6.2 | **Shift-F8**, **3** Page, **D** Delay Codes |

Delay Codes sets up format codes that start some pages later. Example: a letterhead on page 1, and a header with wider margins from page 2 on.

1. Put the cursor on the page to count from.
2. Press **Shift-F8**, **2**, **D**. At `Number of pages to delay:` type the number (`1` = from the next page) and press **Enter**.
3. An empty screen with Reveal Codes opens; its status line says `Delay Codes:  Press Exit when done`. Put the codes in as usual, for example **Shift-F8**, **2**, **3** for a header or **Shift-F8**, **1**, **7** for margins.
4. Press **F7**.

The code **[Delay:1]** now stands at the top of the current page. When the page that many pages later begins, its codes hold as if they stood at the top of that page. With `0` they hold from the top of the current page.

- To change the codes, put the cursor on the same page, press **Shift-F8**, **2**, **D** and type the same number: the codes are shown again.
- To remove them, delete the **[Delay]** code in Reveal Codes.
- If the document is shorter than the delay, nothing happens.

**In other programs and files:** This program's own .docx files and WordPerfect 6 files (.wpd) keep delayed codes. Word, and a WordPerfect 5.1 file, do not get them: there the pages look as if the [Delay] code were not there (saving as 5.1 lists them as not kept). If the document must look the same in Word, put the codes on the page itself instead.

**Limits:** Only format codes wait: headers, footers, watermarks, margins, page numbering, paper size, line spacing, tabs, justification, font and the like. Text typed on that screen is dropped. A document with Delay Codes cannot be shown as a collapsed outline (see [Styles and Outlines](Styles-and-Outlines#outline-edit-and-the-outline-bar)).

### 3 Document

*6.2 interface: **Shift-F8**, **4** Document. The choices are numbered 1 Document Initial Codes, 2 Initial Codes Setup (for all new documents), 3 Initial Font, 4 Summary, 5 Redline Method, 6 Redline Character, 7 Display Pitch, 8 Baseline Placement for Typesetters.*

| Option | What it does |
|---|---|
| **1 Display Pitch** | How wide one screen column is (Automatic Yes/No, and the width). Only affects the screen. |
| **2 Initial Codes** | Opens an editing screen (with Reveal Codes) for codes that apply to the whole document, for example margins, justification, line spacing or the footnote and endnote options (**Ctrl-F7**, **1** or **2**, **4** Options). Put your codes there and press F7: you are back in *Format: Document*, as in 5.1. The status line says `Initial Codes:  Press Exit when done` with only *Ln* and *Pos* at the right, as in 5.1 (Setup's Initial Codes adds *(all new documents)* to the title). These codes cannot be deleted by accident in the text. As in 5.1 these keys do nothing there: Style (**Alt-F8**), Screen (**Ctrl-F3**), Merge/Sort (**Ctrl-F9**), End Field (**F9**), Save (**F10**), Setup (**Shift-F1**), Switch (**Shift-F3**), Print (**Shift-F7**) and Merge Codes (**Shift-F9**); in the 6.2 interface Style and Screen work, as in 6.2. Headers and footers cannot be made there (**Shift-F8**, **2**, **3** and **4** do nothing, as in 5.1), nor in the 5.1 interface a graphics box (Graphics, Figure or another box, **1** Create); Force Odd/Even, Center Page, Page Numbering and Suppress work there. |
| **3 Initial Base Font** | The font and size of the whole document. Choose from the font list, then type the point size. |
| **4 Redline Method** | How redlined text is marked when printed: Printer Dependent, Left, Alternating or Right (a character in the margin). See [Redline Method](#redline-method) below. |
| **5 Summary** | Descriptive Name, Subject/Account, Author, Typist and Comments. These are saved with the document (and appear in Word's document properties). |

To give **all new documents** the same initial codes, use **Shift-F1**, **4** Initial Settings, **5** Initial Codes. See [Setup](Setup).

#### Redline Method

*The Right method and the Redline Character field are from WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F8**, **3** Document, **4** Redline Method; the character is asked for after Left, Alternating or Right |
| 6.2 | **Shift-F8**, **4** Document, **5** Redline Method and **6** Redline Character |

Redlined text (**Ctrl-F8**, **2** Appearance, **8** Redln) marks text that was added. The redline method says how it shows on paper. It is a setting of the whole document.

- **Printer Dependent**: the text itself shows it; this program prints redlined text in red.
- **Left**: a character in the left margin beside every line that holds redlined text.
- **Right**: the same in the right margin.
- **Alternating**: left margin on even pages, right margin on odd pages.

The character is a vertical bar (`|`) unless you change it. It is printed in the document's initial font, on the line of the text.

1. Press **Shift-F8**, **3**, **4** (6.2 interface: **Shift-F8**, **4**, **5**).
2. Choose the method. In the 5.1 interface, `Redline character: ` follows for Left, Alternating and Right: type one character and press **Enter**. In the 6.2 interface, choose **6** and type the character; an empty field means the vertical bar.

The mark shows in print, in a PDF, in View Document and in Page Mode. Redlined text keeps its red with every method.

**In other programs and files:** This program's own .docx files and WordPerfect 6 files (.wpd) keep the method and the character. A WordPerfect 5.1 file, RTF and ODT do not keep them, and Word shows redlined text by its colour only.

**Limits:** Right is not offered in the 5.1 menu when the 6.x extras are hidden. The character is always printed in the initial font, whatever font the line uses.

### 4 Other

*6.2 interface: **Shift-F8**, **7** Other has 2 Conditional End of Page, 3 Widow/Orphan Protect, 4 End Centering/Alignment, 5 Insert Filename, 6 Advance, 7 Language, 8 Bar Code, 9 Printer Functions, O Border Options and U Underline Spaces/Tabs. The Decimal/Align Character, the Thousands Separator, the Dot Leader Character, Counters and Overstrike are in **Shift-F8**, **6** Character.*

| Option | What it does |
|---|---|
| **1 Advance** | Moves the printing position: 1 Up, 2 Down, 3 Line (to a line from the top), 4 Left, 5 Right, 6 Position (to a position from the left edge). Type the distance. Useful for filling in forms. As in 5.1: the page breaks where the advanced text really prints; Line goes to that place on the page, but never above the top margin or below the bottom margin (a line taken to the bottom margin that does not fit there goes to the next page, to the same place, unless it is the first line of its page or the last of the document and still on the paper; no text goes off the paper); the lines after an advance follow it; an advance behind text on the line moves only the text after it; Up (or Line to a place higher up) prints over the text there. In a header an advance makes the header taller, and the text of the page goes below it; a footer's Line is a place on the page, and the page keeps the footer's height free. A header or footer may reach down to the text area less one line: one higher is refused when you leave its editor with `ERROR: Too much text` (measured on the paper and margins in force where its code stands), and you stay in the editor to change it; one you only looked at, unchanged, can always be left, and one read from a file is printed without its advances. Headers and footers with an advance that would leave less than two lines of text on the page, all of a page's headers and footers counted together, keep only the room that leaves (they still print where their advances take them); the refusal, too, counts the other headers and footers in force. In a footnote it is not made. In a table cell an advance moves that cell's text and makes the row higher (the cells beside it stay); a row that would then go below the text area goes to the next page whole, as in 5.1; in text columns Up and Down count from where the column is. |
| **2 Conditional End of Page** | Type a number of lines to keep together on one page (for example a heading with the first lines of the next paragraph). Put the code on the line above them. |
| **3 Decimal/Align Character, Thousands' Separator** | The character Tab Align and math use as the decimal point (for example `,` for German), and the thousands' separator. |
| **4 Language** | A two-letter language code for the following text: DE German, US English (US), UK English (UK), FR French, IT Italian, ES Spanish, RU Russian, AR Arabic, HE Hebrew. The speller, thesaurus, hyphenation, smart quotes and dates follow this code. |
| **5 Overstrike** | Prints several characters on top of each other, each with attributes of its own. 1 Create, 2 Edit. See [Overstrike](#overstrike) below. |
| **6 Printer Functions** | 1 Kerning; 2 Printer Command (a command or a file name sent to the printer); 3 Word Spacing and Letter Spacing (asked one after the other on a menu line, as in 5.1: `1 Normal; 2 Optimal; 3 Percent of Optimal; 4 Set Pitch`, the setting in force offered; a percentage shows as `80% of Optimal`, a pitch is kept as the percentage it comes to. *6.2 interface: two fields that take Normal, Optimal or a percentage.*); 4 Word Spacing Justification Limits (how much the spaces of a fully justified line may shrink, *Compressed to*, and grow, *Expanded to*; what a line needs beyond a limit goes between the letters of its words, as 5.1 prints it. A line of few words that wraps is spread the same way, as 5.1 prints it: its letters stand apart, the space three times as wide as the gap between two letters. For no upper limit type a number from 1000 on, as in 5.1, or the word `Unlimited`: the menu then shows `Unlimited` and Reveal Codes `[Just Lim:60,Unl]`); 5 Baseline Placement for Typesetters; 6 Leading Adjustment (extra space after soft and hard returns). |
| **7 Underline Spaces/Tabs** | Whether underlining continues through spaces and through tabs. |
| **8 Border Options** | The width and shading of the border styles used by graphics boxes and tables: Single, Double, Dashed, Dotted, Thick and Extra Thick. |
| **E End Centering/Alignment** | Ends a centred or right-aligned piece of a line. From WordPerfect 6. See [End Centering/Alignment](#end-centeringalignment) below. |
| **T Dot Leader Character** | The character of dot leaders and the spaces between two of them. From WordPerfect 6. See [Dot Leader Character](#dot-leader-character) below. |
| **R Bar Code** | A POSTNET bar code of a ZIP code at the cursor. From WordPerfect 6. See [POSTNET Bar Code](#postnet-bar-code) below. |
| **N Counters** | Numbers of your own that you set, raise, lower and show in the text, and the numbers of the graphics boxes. From WordPerfect 6. See [Counters](#counters) below. |
| **F Insert Filename** | The name of the document's file in the text. From WordPerfect 6. See [Insert Filename](#insert-filename) below. |

#### Overstrike

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F8**, **4** Other, **5** Overstrike: **1** Create, **2** Edit |
| 6.2 | **Shift-F8**, **6** Character: **5** Create Overstrike, **6** Edit Overstrike |

An overstrike prints two or more characters at the same place. Use it for a letter with a mark that has no character of its own.

**Create.** The prompt `[Ovrstk]` appears (6.2 interface: the box Create Overstrike). Type the characters and press **Enter**. Each character can have attributes of its own. Press the attribute key before the character, and again after it:

| Key | What it gives |
|---|---|
| **F6**, **F8** | Bold, underline |
| **Ctrl-F8**, **1** Size | Superscript, subscript, fine, small, large, very large, extra large |
| **Ctrl-F8**, **2** Appearance | Bold, underline, double underline, italic, outline, shadow, small caps, redline, strikeout |
| **Ctrl-F8**, **3** Normal | Ends every attribute that is on |
| **Ctrl-B**, **Ctrl-I**, **Ctrl-U** | Bold, italic, underline, when Work Like has the Ctrl-letter keys the 6.2 way |
| **Ctrl-V** | Compose: the next two characters make one (`o` and `/` make `ø`) |

The codes show in the prompt as in Reveal Codes: `[BOLD]` turns bold on, `[bold]` turns it off. **Backspace** deletes a code as one piece. *6.2 interface: **Ctrl-F8** opens the box Overstrike Attributes with 1 Position, 2 Size and 3 Appearance; there is no Normal: choose the attribute again to end it.*

**Example: an H with a dot below.** Press **Shift-F8**, **4**, **5**, **1**. Then press **Ctrl-F8**, **1**, **2** (subscript) and **F6** (bold), type a period, press **F6** again and **Ctrl-F8**, **1**, **2** again, type `H`, press **Enter**. Reveal Codes shows `[Ovrstk:[SUBSCPT][BOLD].[bold][subscpt]H]`.

**Edit** changes the next overstrike from the cursor on, or the one before the cursor if none follows. A double click on the code in Reveal Codes edits that one.

**On the screen.** The text screen shows only the last character of an overstrike, in the colours of its attributes, as 5.1 does. Reveal Codes shows the whole code. Page Mode, Graphics Mode, View Document, print and PDF show all the characters on top of each other. Each one starts at the same place and has its own attributes. The widest one sets the room the overstrike takes.

**Convert to a single character** *(not in WordPerfect; hidden with the extras)*. 5.1 interface: **Shift-F8**, **4**, **5**, **3**. 6.2 interface: **Shift-F8**, **6**, **V**. It replaces the overstrike by the one character Unicode has for it, when there is one: the H with the dot below becomes `Ḥ`. It works for one letter with marks: accents such as `´`, `` ` ``, `^`, `~`, `¨`, a superscript or subscript period (dot above, dot below), a subscript comma, and `/` or `-` through some letters (`ø`, `đ`). The marks may be bold or of another size. If there is no such character the overstrike stays and a message says so.

**In other programs and files:** Kept in .docx (our own files), `.bsw`, WordPerfect 5.1 and WordPerfect 6 files, with the attributes inside. For Word, a letter with marks is written as the character Unicode has for it (`Ḥ`), or as the letter with combining marks. Any other overstrike is written as the Word field `EQ \o`, with each character in its attributes; Word shows it, LibreOffice does not. Such a field in a Word file comes in as an overstrike. RTF, OpenDocument, HTML, Markdown and text files have no overstrike: a letter with marks is written as its character, any other overstrike as its last character.

#### End Centering/Alignment

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F8**, **4** Other, **E** End Centering/Alignment |
| 6.2 | **Shift-F8**, **7** Other, **4** End Centering/Alignment |

Text after **Shift-F6** is centred around the middle of the line, and text after **Alt-F6** or an aligning tab ends at its position. This code ends that: what you type after it goes on from where the text before it ended. The most useful case is a line that begins at the middle of the page, such as the date or the closing of a letter:

1. Press **Shift-F6** at the start of the line.
2. Press **Shift-F8**, **4**, **E** (6.2 interface: **Shift-F8**, **7**, **4**). You are back in the text at once.
3. Type the text. It starts at the centre and runs to the right.

Code: **[End Cntr/Align]**.

**In other programs and files:** Kept in .docx and WordPerfect 6 files. RTF, OpenDocument and WordPerfect 5.1 files have nothing like it: the code is left out there and the text is centred or aligned as a whole.

#### Dot Leader Character

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F8**, **4** Other, **T** Dot Leader Character |
| 6.2 | **Shift-F8**, **6** Character, **3** Dot Leader Character |

A dot leader is the row of dots before a tab with a dot leader, before text that is flush right with **Alt-F6**, **Alt-F6**, and before the page numbers of a table of contents. Here you choose another character for it, and how many spaces stand between two of the characters.

1. Put the cursor where the new leader is to start.
2. Press **Shift-F8**, **4**, **T** (6.2 interface: **Shift-F8**, **6**, **3**).
3. Type the character and press **Enter**.
4. Type the number of spaces between two characters (0 to 20) and press **Enter**.

Code: **[Dot Lead Char:-,1]**: the character, then the spaces. It holds for all leaders after it. Without the code the leader is a dot followed by one space (`. . . .`), as in 5.1 and 6.2: Spaces Between Dots shows 1. A document saved by an earlier version with this code keeps its own setting; one without the code now prints with the spaces.

**How the dots are placed** (as the real programs print them): on paper the dots stand on a grid that starts at the left margin (of the page, a table cell or a column; an indent does not move it), one dot plus the spaces between dots apart. With Courier 10 pitch and the usual settings that is a dot every 0.2". The first dot is at least one space behind the text before it, the last leaves one space before the text after it (with 0 spaces between dots, the dots run up to that text in the 6.2 interface, as 6.2 prints them; the 5.1 interface, which has no such setting, keeps a blank on each side of the dots, on the screen and on paper). No dot is printed past the right margin, also on a line too long for it. When the text after the dots does not fit on the line any more, the last word before the dots goes to the next line together with them. On the text screen the 5.1 interface shows the dots in the second column of each pair (counted from the edge of the paper: with 1" margins the odd columns) up to the column before the text after; the 6.2 interface shows them in the first column of each pair (with 1" margins the even columns) and keeps a blank column before the text after, as 6.2 does.

**In other programs and files:** WordPerfect 6 files keep the code. A .docx file keeps it for this program; Word itself draws its own dots. RTF, OpenDocument and WordPerfect 5.1 files do not keep it.

#### POSTNET Bar Code

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F8**, **4** Other, **R** Bar Code |
| 6.2 | **Shift-F8**, **7** Other, **8** Bar Code, or **Layout**, **Other**, **Bar Code** |

The US Postal Service sorts mail by a row of tall and short bars that stands for the ZIP code. This code prints such a row in the text, for example above the address of a letter or on a label. The Envelope can put one on the envelope for you (see [Envelope](#envelope)).

1. Put the cursor where the bars are to be, usually on a line of its own above the address.
2. Press **Shift-F8**, **4**, **R** (6.2 interface: **Shift-F8**, **7**, **8**).
3. Type the ZIP code: 5 digits, 9 digits (ZIP+4, `12345-6789`) or 11 digits (with the delivery point). Press **Enter**.

Code: **[Bar Code:123456789]**. To change the digits, double-click the code in Reveal Codes. On the text screen the code is blank room as wide as the bars (about 1.5" for 5 digits, 2.4" for 9). The printed page, the PDF, Page Mode and View Document show the bars: a tall bar at each end, five bars for each digit and for a check digit the program adds.

**In other programs and files:** A .docx file has it as Word's BARCODE field, with the digits as its text; a BARCODE field of a POSTNET code in a Word file becomes this code. A WordPerfect 6 file (.wpd) keeps it as the bar code of WordPerfect 6, and a bar code in such a file comes in as this code. WordPerfect 5.1 files, RTF and OpenDocument do not keep it; saving a WordPerfect 5.1 file names it among the things that are lost.

**Limits:** POSTNET only (no other kinds of bar code). The bars are drawn at the size the US Postal Service asks for; they do not grow with the font.

#### Counters

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F8**, **4** Other, **N** Counters |
| 6.2 | **Shift-F8**, **6** Character, **4** Counters |

A counter is a number you keep in the document: the number of a rule, an exhibit, a question. You raise it where a new one begins and show it where you want to see it. A counter has a name and one to five levels (for example 3 and 3.2); every level has its own value and its own numbering method (1, a, A, i or I). Every level starts at 1.

The list also has the five system counters, Equation Box, Figure Box, Table Box, Text Box and User Box (**S** List System Counters; they are marked with a dot). They are the numbers of the graphics boxes: each holds the number the next box of its kind gets. A box takes the number and raises the counter. Set, raise or lower a system counter and the next box of that kind, its caption and the lists of boxes follow.

To make a counter:

1. Press **Shift-F8**, **4**, **N** (6.2 interface: **Shift-F8**, **6**, **4**).
2. Press **1** Create. In the form, press **1** Name and type the name, **2** Levels for the number of levels, **3** Numbering Method for the method. Leave the form with **F7**.

To use one, put the cursor where it is to act, open Counters, choose the counter or one of its levels in the list, then:

| Choice | What it puts in the text |
|---|---|
| **4 Set Method** | From here the level shows in numbers, letters or roman numerals. |
| **5 Set Value** | From here the level has this value. |
| **6 Increment**, **7 Decrement** | The level goes one up or down (not below 1). |
| **8 Display in Document** | The value of the level as it is at this place. |
| **F8** Increment & Display | Both at once: the usual choice where a new item begins. |

In the 6.2 interface you tick the choices and press **OK**; in the 5.1 interface 6, 7 and 8 act at once. **2** Edit changes the name, levels or method of a counter (its codes follow a new name), **3** Delete takes it out of the list, **N** Name Search finds it by the first letters of its name.

Codes: **[Count Set:Rule;Start Lev 1;4]**, **[Count Inc:Rule;Lev 1]**, **[Count Dec:Rule;Lev 1]**, **[Count Meth:Rule;Lev 1;Uppercase Roman]**, **[Count Disp:Rule;Lev 1]**. Double-click one in Reveal Codes to open Counters on its counter. A shown counter is text like any other: it wraps and justifies with the line, and it shows the value it has at its place on the text screen, in Page Mode, View Document, the printed page and the PDF, also in headers, footers and footnotes.

**In other programs and files:** A .docx file keeps the counters and their codes for this program; Word gets the numbers as plain text. A WordPerfect 6 file (.wpd) keeps the counters with their levels and methods and all five codes, also those of the box counters, and counters in such a file come in as these codes. WordPerfect 5.1 files, RTF, OpenDocument and plain text get the numbers as text and lose the other codes; saving a WordPerfect 5.1 file names both among the things that are lost.

**Limits:** No cross-references to counters. Raising a level does not set the levels below it back to 1. In the text of a graphics box or its caption a counter counts on its own, in numbers.

#### Insert Filename

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F8**, **4** Other, **F** Insert Filename |
| 6.2 | **Shift-F8**, **7** Other, **5** Insert Filename |

This code shows the name of the document's file, for example in a footer, so that a printout says where the document is kept.

1. Put the cursor where the name is to be.
2. Press **Shift-F8**, **4**, **F** (6.2 interface: **Shift-F8**, **7**, **5**).
3. Press **1** for the name alone (`LETTER.WPD`) or **2** for the folder and the name (`C:\WORK\LETTER.WPD`).

Codes: **[Filename]** and **[Filename;Path]**. The name is the one the document was opened from or last saved to; after **Save As** under another name the code shows the new one. A document that was never saved shows nothing there; the bottom line then says `The name appears when the document has been saved`.

**In other programs and files:** A .docx file has Word's FILENAME field (with `\p` for the folder), the name as its text; a FILENAME field in a Word file becomes this code. RTF has the same field. A WordPerfect 6 file (.wpd) keeps the code, and the code in such a file comes in as this code. WordPerfect 5.1 files, OpenDocument and plain text get the name as text; saving a WordPerfect 5.1 file names the code among the things that are lost.

**Limits:** In the text of a graphics box or its caption the file name stays empty.

### Make It Fit

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F8**, **M** Make It Fit |
| 6.2 | **Shift-F8**, **8** Make It Fit, or **Layout**, **Make It Fit** |

Make It Fit changes the document so that it fills exactly the number of pages you want. Use it when a letter runs three lines onto a second page, or when a paper must be exactly four pages long.

1. Press **Shift-F8**, **M**. The screen shows **Pages Now**, the number of pages the document has.
2. Press **1** Pages Wanted, type the number of pages you want and press **Enter**.
3. Choose what may be changed. Each number switches one item between Yes and No: **2** Left Margin, **3** Right Margin, **4** Top Margin, **5** Bottom Margin, **6** Font Size, **7** Line Spacing. Font Size and Line Spacing start as Yes.
4. Press **8** Make It Fit. (In the 6.2 box, Enter does the same.)

*6.2 interface:* the box has the frames of 6.2, *Pages* (Current Number of Pages, **1** Desired Number of Filled Pages, also **D**) and *Items to Adjust* (the check boxes **2** to **7**), with the buttons Make It Fit and Cancel.

The program tries settings until the text fills the pages, with the last page as full as it gets. The bottom line then says what it chose, for example `1 page: font 11.2pt, lines 0.94` (the new font size and line spacing).

- The new settings are ordinary codes at the very top of the document, one for each kind it changed: **[L/R Mar]**, **[T/B Mar]**, **[Ln Spacing]**, **[Font]**. Fonts and line spacings set further down change in proportion. Using Make It Fit again replaces the codes at the top.
- One **Undo** (Ctrl-Z) takes everything back.
- If the number of pages cannot be reached with the items you allowed, the program says so (for example `Too short for 2 pages; nothing changed`) and changes nothing. Allow more items, or ask for a number nearer to **Pages Now**. With no item set to Yes it says `Mark at least one item to change`.

**In other programs and files:** Other programs see ordinary margins, font sizes and line spacing. Because they break lines a little differently, the page count there can differ at the last line.

**Limits:** Margins stay between 0.5" and 2". Line spacing stays between 0.5 and 3. The font size stays between half and double. Make It Fit also enlarges: a short text asked to fill one page gets a larger font and wider line spacing.

### QuickFormat

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F8**, **Q** QuickFormat |
| 6.2 | **Shift-F8**, **9** QuickFormat, or **Layout**, **QuickFormat** |

QuickFormat copies the look of one piece of text to others. Make one heading the way you want it, then give the other headings the same look.

1. Put the cursor inside the text that has the format you want (between its codes, not after them).
2. Press **Shift-F8**, **Q**. Choose what to copy:

   ```
   QuickFormat: 1 Fonts and Attributes; 2 With Paragraph Format: 0
   ```

   | Choice | What it copies |
   |---|---|
   | **1 Fonts and Attributes** | The font, its size, and attributes such as bold and italics. |
   | **2 With Paragraph Format** | The same, and the paragraph format: justification, line spacing, an indent at the start of the paragraph, and a paired style around the paragraph. |

3. QuickFormat is now on; the bottom line says `QuickFormat on: Block text, press Shift-F8`. Block the text that should get the format (**Alt-F4**) and press **Shift-F8**. The Block gets the format at once.
4. Block the next text and press **Shift-F8** again, as often as you like.
5. When you are done, press **Shift-F8**, **Q**, **3** Off.

While QuickFormat is on, Shift-F8 with a Block on does not ask `Protect block?`. Without a Block, **Shift-F8**, **Q** shows:

```
QuickFormat is on: 1 Format this Paragraph; 2 Copy a New Format; 3 Off: 0
```

| Choice | What it does |
|---|---|
| **1 Format this Paragraph** | Gives the format to the whole paragraph the cursor is in. |
| **2 Copy a New Format** | Copies another format from the text at the cursor. |
| **3 Off** | Switches QuickFormat off. |

The text before and after keeps its own format. Each use is one step for **Undo**. With *With Paragraph Format*, every paragraph the Block touches gets the paragraph format, also when only part of it is blocked.

**In other programs and files:** QuickFormat writes ordinary codes (font, attributes, justification, line spacing), so other programs see ordinary formatting.

**Limits:** It does not make linked styles as WordPerfect 6 does: text formatted this way does not change later when you change the source. Use [Styles](Styles-and-Outlines) for that.

## Hyphenation in practice

1. Switch hyphenation on with **Shift-F8**, **1**, **1**, **Y** (at the beginning of the document or in Initial Codes).
2. Words are divided according to the language of the text (German, English, French, Italian, Spanish and Russian patterns are included).
3. Depending on **Shift-F1**, **3**, **7** Prompt for Hyphenation (Never, When Required, Always), the program may ask where to divide a word. The bottom line shows `Position hyphen; Press ESC` and the word with a hyphen. Move the hyphen with the **Left/Right arrows**, then:
   - **Esc** (or **Enter**) hyphenates at that place;
   - **F1** on the Alternate keyboard (Cancel on the original keyboard), **/** or **F7** does not hyphenate this word (a [/] code is inserted).

You can also put in hyphens yourself: **Ctrl-minus** inserts a soft hyphen (shown and printed only when the word is divided at the end of a line; a line ends there only when the hyphen itself still fits, as in 5.1), and **Home**, **/** prevents the next word from being hyphenated.

*6.2 interface: Hyphenation is **Shift-F8**, **1** Line, **6**; Prompt for Hyphenation is **Shift-F1**, **3**, **7** as in 5.1.*

