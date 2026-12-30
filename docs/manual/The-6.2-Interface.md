# The 6.2 Interface

This is the reference page for the **6.2 interface**: every box, and every key that differs from the 5.1 interface, so that a key sequence from the rest of the manual can be translated.

Blue Screen Writer 51 has two interfaces. The first is the one this manual describes everywhere else: the menus of WordPerfect 5.1, full screen or on the bottom line. The second is for people who learned the later DOS version, WordPerfect 6.2: the same menus appear as **dialog boxes** over the document, the menu bar is always on top, and the choices have **the numbers 6.2 gave them**. The function keys, the codes, the files and everything the program can do are the same in both; only where a choice stands and which number it has differ.

- New to this? Start at [For WordPerfect 6 Users](For-WordPerfect-6-Users).
- How the two interfaces fit together: [Two Interfaces, One Program](Two-Interfaces-One-Program).

In the tables, "5.1 keys" are the keys of the 5.1 interface and "6.2 keys" those of the 6.2 interface of this program.

## Switching

1. Press **Shift-F1** Setup, **2** Display, **I** Interface.
2. Choose **2** *6.2 dialog boxes* (or **1** *5.1 menus* to go back).

With the 6.2 interface the way back is the same keys: **Shift-F1**, **2**, **I**, **1**. Row **I** of Work Like (**Shift-F1**, **O** in both interfaces) is the same setting. It is kept in `settings.txt` as `interface=62` or `interface=51`.

## How the boxes work

- A **number** or the **highlighted letter** of a choice selects it, as in the 5.1 menus. The mouse works too.
- The buttons of a box stand at its bottom right as in 6.2: `OK      Cancel`, two blanks between two buttons and before the frame, OK as wide as Cancel; the one Enter presses is white on red (in Black & White reverse between parentheses), and a click anywhere on a button presses it.
- One item of a box has the **focus**, shown in reverse (in Black & White reverse between the parentheses of a button). As in 6.2 it starts on the button Enter presses (Close, OK, or the answer Enter gives in a Yes/No box). **Tab** and **Down** (or Right) move it to the next item and on to the buttons, **Shift-Tab** and **Up** (or Left) back; **Enter** (or Space) acts on the item with the focus: *Shift-F8, Down, Down, Enter* opens Margins. In a Yes/No box the arrows and Tab only go from Yes to No; nothing is chosen until Enter. A box that asks for a text (Date Format and the like) has OK and Cancel buttons, which Tab reaches. In the **Print** box (Shift-F7) the focus starts on Print and Tab goes round Select, the five things to print (Blocked Text only with a block), the output options, 6 to 8, the qualities and Print Color, then Setup, Print, Close and Cancel; Enter or Space does what has it (a click on Print prints what is marked). In the **Font** box Tab goes from OK to Cancel, the Font and Size fields, the groups (the arrows stay in a group), Setup, Normal and Color...; Enter on the Font field opens its list, on the Size field opens the field (Down opens the lists); elsewhere Enter is OK except on a button. In **Keyboard Layout**, Edit Keyboard and Keyboard Map the focus starts on the list (or the map), whose arrows stay its own, and Tab goes on to the choices and the buttons. In **Create Key** and **Edit Key** Tab and the arrows go from Key to Description, Text, Command, Macro (and its three entries while Macro is chosen), OK and Cancel; Enter or Space does what has the focus. The same holds in the file prompt box (the field, File List, QuickList, OK, Cancel), Select List, File List, Specify File Manager List, Look at Document (from the text to its choices and Close), QuickCorrect's Replacement Word List, the QuickFinder search box (it starts on OK), the File Indexer and QuickFinder Operators. The file prompts of Print (Document on Disk), of Keyboard Layout (Create, Copy, Rename) and of Edit Key (Retrieve Macro, Save Macro) are such boxes, with File List F5 and QuickList F6 (in 5.1 F5 at them is List Files).
- In a box with a **list** (Counters, Paper Size/Type, Labels, Outline Style List, Color Schemes, Edit Text Screen Colors, a list to choose from) the focus starts on the list, where Up and Down move the bar as before and Enter does what the default button does; Tab leaves the list for the choices and the buttons, and on them the arrows move the focus too. In **Tab Set** the arrows stay on the ruler and Tab goes on to Absolute, Relative, Dot Leader, the four kinds, Set Tab, Repeat Every, Clear One, Clear All, OK and Cancel, as 6.2 does. In **WordPerfect Characters** Tab goes Set, Number, Characters, Insert, Close; in the **Equation Editor** Tab goes from the text to Set, the list, Keyword and Symbol (the arrows stay the text's and the list's). In **Help** Tab and Shift-Tab go over the buttons (the focus starts on Look) while the arrows move the bar. In **Personal Information** Tab out of the last field reaches OK and Cancel.
- The same holds in the **Directory Tree** (the tree, whose arrows stay its own, then the five choices, Print Tree and Cancel), the lists of **Font Setup** (Select Graphics Fonts, Color Printing Palette and its colours: the list, the choices, Close), **Open Document** (the field, Method, where Up and Down choose, Templates, File Manager, QuickList, OK, Cancel), **Output Options** and **Control Printer** (the job list, the commands, Close), **File Manager Sort/Setup** (it starts on OK; in Sort List by and Display List Mode Up and Down choose), the Thesaurus **History List** (the list, Select, Cancel), the boxes of the Speller under the text and **Overstrike Attributes** (the three groups and Cancel, where it starts; in an open group its choices).
- The same holds in Select Button Bar, Edit Button Bar, Button Bar Options, the Style List's Create Style and Style Options, Sort (both boxes), the merge boxes Field Names, Mark Data Records and Define Conditions, Document Summary, the Speller's dictionary lists, Hypertext and Create/Edit Hypertext Link, Hidden Text, Make It Fit, Bookmark, the Thesaurus, the table boxes Appearance, Size and Row Format, Create Overstrike, Which Box to Edit, the file name of Create Graphics Box and Print Multiple Pages (Shift-F7, 4: the focus starts on OK and goes round the eight choices). Where a box has a list (button bars, bookmarks, marked records, dictionary words, the Thesaurus columns) it is one stop of Tab: Up and Down stay the list's keys. A text field is one stop too: typing goes into it, Tab leaves it, and Enter at the end of the typing takes the focus to the default button (OK, Make It Fit), so a second Enter accepts. In Document Summary Tab goes through the eight fields and then the buttons; in Define Conditions it goes through the three columns, then OK and Cancel.
- A box that has opened another one is shown **inactive** behind it, as in 6.2: a single frame, dim text, no coloured letters (in Black & White plain text, no bright letters, no reverse bar), and a click on it does nothing. The box on top is always drawn whole and active, also where its frame lies on the frame of the box under it. The box under it is active again when the box over it closes.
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
| Margins Left/Right | 7 | Shift-F8, 2, 1 / 2 (Margin Format) |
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
| Paragraph Spacing | 4 | 8, with ▲▼ arrows (a click changes it by 0.1) |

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
| Headers, Footers, Watermarks | 3, 4, W | Shift-F8, 5 (Header/Footer/Watermark) |
| Header/Footer Distance (Space Below Header, Space Above Footer) | T, then 1 / 2 | Shift-F8, 5, 1, 3 / Shift-F8, 5, 2, 3 |
| Margins Top/Bottom | 5 | Shift-F8, 2, 3 / 4 (Margin Format) |

As in 6.2, the box draws titled frames around its groups: *Center Page (Top to Bottom)* around 2 and 3, *Paper Sizes* around 4 to 7. Line Format has the frame *Hyphenation* around 6 and 7, Margin Format the frames *Document Margins* (1 to 4) and *Paragraph Margins* (5 to 8). Where 6.2 sets groups side by side, so does the box: in Page Format the frame *F. Force Page* stands beside *Center Page*; in Line Format *2. Justification* and *8. Line Height* are frames of radio buttons, `( ) Left`, `(■) Full`, beside the frame *Hyphenation*. The number of such a group (or Tab to it and Enter) puts the bar on the button marked: the arrows move it, Enter or the number of a button chooses, Esc leaves it as it was; a click on a button chooses it at once. The same is done for the boxes of choices that 6.2 lays out in frames: **Screen Setup** (Shift-F1, 2, 3: the frames *1. Screen Options*, *2. Display Characters* and *3. Display of Merge Codes* beside *4. Window Options*, *5. Reveal Codes* and *6. Zoom*; Status Line is a drop-down list (Filename, Font, Nothing) that opens in place over the group, as in 6.2 (Enter or a click chooses, Esc closes only the list), Zoom shows `( ) Percentage:    0    ▲▼` as in 6.2, Reveal Codes has its Window Percentage with ▲▼ (typed in place; Up and Down change it by one), Display of Merge Codes and Zoom are radio buttons, and what belongs to Graphics Mode (the graphic Ribbon and Button Bar, the graphic scroll bars, Show Graphics, Quick Table Lines) is dim), **Columns/Tables** (Alt-F7: *2. Tables* beside *4. Floating Cell*, *3. Math* beside *5. Spreadsheet*), **Notes** (Ctrl-F7: *1. Footnote* beside *3. Endnote*, then *2. Comment*), **Mark** (Alt-F5: *1. Mark Text*, *2. Define* beside *3. Master Document*, *Compare Documents* around 8 and 9) and **Graphics** (Alt-F9: two columns with a line between them); the **Window** box (Ctrl-F3, 1) has lines between its groups and, as in 6.2, no Split Screen (View, Split Window and Window, Split Screen have it). A frame lists what its number opens, and the focus of Tab goes from group to group in the order of the numbers. As in 6.2 the number of a group (or Tab to it and Enter) opens it in place: its entries are numbered 1, 2, 3… with their highlighted letters, the other numbers of the box disappear while it is open, and the number or the letter of an entry, or the arrows and Enter, choose it: *Ctrl-F7, 2, 1* creates a comment, *Alt-F7, 3, F* turns Math off. Tab or Shift-Tab close the group and go on to the next (or the one before); Esc closes only the group, with the numbers of the box back, and a second Esc closes the box. A click on an entry chooses it at once. The letter of an open group pressed again (where none of its entries has that letter) opens the group's own box, as the menu bar does: *Alt-F5, D, D* is the Define box. In **Screen Setup** the entries are the settings themselves: an on/off setting is a check box, `[X] Pull-Down Menus`, which its number, its letter, Space or a click turns on and off without leaving the box (*Shift-F1, 2, 3, 1, 4* turns the Ribbon on or off); *Display Characters* shows the two characters, and the other entries open their boxes over Screen Setup.

The Format boxes (Line, Margin, Page, Document, Header/Footer/Watermark, Other and Character Format) and Screen Setup have the buttons **OK** and **Cancel**, as 6.2 has them. OK (or F7) keeps what was changed in the box, and Undo takes it all back in one step (a box closed with OK where nothing changed leaves the document unchanged); Cancel (or Esc) takes back the codes the box put in, the settings of the document changed there (Redline Method and Character, Display Pitch, Initial Font, Summary), leaves Undo and Redo as they were, and in Screen Setup the settings changed there. As in 6.2, Document Initial Codes and Initial Codes Setup, once closed with F7, stay when the Document Format box is cancelled. Columns/Tables, Notes and Mark also have OK and Cancel; the Graphics box has **Retrieve Image... Shft+F10** and **Close**. **Line Spacing** in Line Format is shown as `1.0` with ▲▼ beside it: a click on ▲ or ▼, or Up and Down while the value is typed, change it by a tenth. In Page Format Page Numbering shows the position in use, **F. Force Page** has the radio buttons Odd, Even, New and None (New puts in a hard page, None takes a force code of this page away; *F, O*, *F, E*, *F, W* and *F, N* choose them by their highlighted letters, as in every list of radio buttons of the 6.2 boxes; the box also sees the codes right after the cursor, as after Home, Home, Home, Up at the top of the page), and **6** Subdivide Page opens a box of its own with the number of columns and rows, ▲▼ beside each, and Off, OK, Cancel. **8** Double-sided Printing in Page Format and **5** Redline Method in Document Format are drop-down lists, `[None       ↕]`, as in 6.2: the number opens the list on the choice in use. Character Format labels its values as 6.2 does: *Decimal/Align Character:*, *Thousands Separator:*, and under *Dot Leader Character* the *Character:* and the *Spaces Between Dots:* (1 unless a code says otherwise, as in 6.2; the dots of leaders then print a space apart).

As in 6.2, **F7** in a box opened from another box is the OK of that box and goes back to the box it came from (Format, **1** Line, F7: the Format box again; Text Columns, **Custom Widths...**, F7: Text Columns, whose OK then puts the columns in); a box opened from the menu bar stands alone, so its OK goes back to the document. Enter or Space on **Cancel** is always Cancel. A field you only go through with Tab or Enter keeps its value, even where the box shows it rounded (Table Format, Width); typing replaces the value shown, Backspace takes it away. A click on a button of the box while you type in a field keeps what you typed and then works the button, and clicks on the radio buttons and check boxes of Text Columns and Footnote Options work as in the other boxes.

The on/off items of the Format boxes are check boxes too, as in 6.2: `6. [ ] Hyphenation` in Line Format, `2. [ ] Center Current Page` and `3. [ ] Center Pages` in Page Format. The number, Enter or Space on it, or a click turns it on or off at once, without the Yes/No question of the 5.1 menus. The labels are 6.2's: *Tab Set...*, *Line Spacing:*, *Line Numbering...* with Off or On, the Hyphenation Zone and the margins of Line Format with *Left:* and *Right:* under a line of their own; *Left Margin:* and the rest with a colon in Margin Format; *Page Numbering...*, *Envelope...*, *Suppress... (Page Numbering, Headers, etc.)*, and *D. Delay Codes...* before *B. Page Borders...* in Page Format. Black & White draws the frames as plain lines with the titles in plain text and their numbers bright. On a screen too short or too narrow for them the boxes are drawn in one column without the frames, with Yes and No as values.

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
| Summary: Descriptive Type, Account, Keywords | Y, C, K | fields of the box |
| Redline Method | 4 (Right is an extra) | 5 |
| Redline Character | 4, asked after Left, Alternating or Right | 6 |
| Display Pitch | 1 | 7, typed; below it the radio buttons Automatic and Manual (P, then 1 or 2) |
| Baseline Placement for Typesetters | Shift-F8, 4, 6, 5 | 8, a check box |

### Header/Footer/Watermark

**Shift-F8, 5** opens one box with three lists, as in 6.2: **1** Headers (Header A, Header B, Space Below Header), **2** Footers (Footer A, Footer B, Space Above Footer) and **3** Watermarks (Watermark A, Watermark B). The number of a list opens it in place and numbers its entries. Header A (and the others) opens a small box: the radio buttons **1** All Pages, **2** Even Pages, **3** Odd Pages, and the buttons **Create** (where Enter starts), **Edit**, **Off** and **Cancel**. Create and Edit open the screen of the header; F7 there goes back to the text. Edit takes the header in force at the cursor, or the first one after it; with none, the status line says so. Off ends the header and goes back to the list. The space below the header and above the footer is typed in place, in the list (5.1: Shift-F8, 2, T).

| Choice | 5.1 | 6.2 |
|---|---|---|
| Every Page | 2 | 1 All Pages, then C Create |
| Even Pages | 4 | 2 |
| Odd Pages | 3 | 3 |
| Discontinue | 1 | F Off (the button) |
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
| Special Codes | Home, Tab and the other keys of 5.1 (see below) | 7 |
| Drop Cap | Ctrl-F8, 6, 3 | 8: the box Drop Cap (In Text, In Margin, Edit..., Use Previous, Off), Edit... the box Edit Drop Cap Definition, its Font... the box Drop Cap Font (also Font, Drop Cap... on the menu bar); see [Formatting](Formatting#drop-cap) |

The values stand in the column 6.2 has them in, and the box is as wide and as tall as 6.2's, at the same place (**V**, this program's own, stands on the blank line 6.2 has below 6). **7 Special Codes...** opens a box with the codes 5.1 puts in with keys: under *Hard Tab Codes* **1** Left (Home,Tab), **2** Center (Home,Shft+F6), **3** Right (Home,Alt+F6), **4** Decimal (Home,Ctrl+F6); under *Hyphenation Codes* **Y** Hyphen (-), **A** Dash Character (Home,-), **S** Soft Hyphen (Ctrl+-), **F** Hyphenation Soft Return (Home,Enter), **W** Hyphenation Ignore Word (Home,/); under *Other Codes* **H** Hard Space (Home,Space). The four *Hard Tab Codes with Dot Leaders* (**5** to **8**) are shown dim: this program has no hard tab with a dot leader. A number or letter (or a click, or Space) picks a code; **Enter** (Insert) or **F7** puts it in at the cursor and goes back to the document, as 6.2 does. **Esc** (Cancel), or Insert with nothing picked, goes back to Character Format.

### Other Format

| Choice | 5.1 (Shift-F8, 4, …) | 6.2 (Shift-F8, 7, …) |
|---|---|---|
| Block Protect | Shift-F8 with Block on | 1, a check box: with Block on it puts the block between [Block Pro:On] and [Block Pro:Off]; again it takes them away |
| Conditional End of Page | 2 | 2, a check box; the Number of Lines to Keep Together below it (0 takes the code away) |
| Widow/Orphan Protect | Shift-F8, 1, 9 | 3, a check box |
| End Centering/Alignment | E | 4, a check box |
| Insert Filename (1 Insert Filename, 2 Insert Path and Filename) | F | 5 |
| Advance | 1 | 6 |
| Language | 4 | 7: shown by name (English - U.S.); a list of languages to choose from |
| Bar Code (POSTNET) | R | 8 |
| Printer Functions | 6 | 9 |
| Underline Spaces/Tabs | 7 | U (not shown in the box) |
| Border Options | 8 | O (not shown in the box) |
| Decimal/Align Character, Overstrike, Dot Leader Character, Counters | 3, 5, T, N | Shift-F8, 6 (Character) |

With Block on, **Shift-F8** opens the Format box as in 6.2 (the 5.1 interface asks `Protect block?`); Block Protect is then **7**, **1**.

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
| Binding Offset (Add to Margin) | Shift-F7, B (Print) | 2 |
| Kerning | 1 | 3 |
| Leading Adjustment | 6 | 4 |
| Printer Command | 2 | 5 |
| Word Spacing/Letter Spacing | 3 | 6 |
| Baseline Placement for Typesetters | 5 | Shift-F8, 4, 8 (Document) |

## Setup (Shift-F1)

| Choice | 5.1 keys | 6.2 keys |
|---|---|---|
| Mouse: Double Click Interval (a number with ▲▼, typed or changed with Up and Down; the rest is set in your system: 1 Type, 2 Port, 4 Acceleration Factor, 5 [ ] Left-handed Mouse, shown dim; OK keeps, Cancel puts back) | Shift-F1, 1, 3 | Shift-F1, 1, 3 |
| Display | Shift-F1, 2 | Shift-F1, 2 |
| Environment | Shift-F1, 3 | Shift-F1, 3 |
| Keyboard Layout | Shift-F1, 5 | Shift-F1, 4 |
| Location of Files | Shift-F1, 6 | Shift-F1, 5 |
| Color Printing Palette | Ctrl-F8, 6, 4, 4 (in Font Setup) | Shift-F1, 6 |
| Initial Settings (2 Date Format, 3 Date Language, 5 Initial Codes, 6 Repeat Value, F Initial Font) | Shift-F1, 4 | Shift-F1, I |
| Windows: open .docx/.wpd… files | Shift-F1, 7 | Shift-F1, W |
| Work Like | Shift-F1, O | Shift-F1, O |

Work Like is described in [Setup](Setup#o-work-like).

### Display

In 6.2, Display has **1** Graphics Mode Screen Type/Colors and **2** Text Mode Screen Type/Colors. Here **1** is shown dim (Page Mode and Graphics Mode have no colours of their own to set), **2** is as in 6.2, and the choices of this program follow with numbers of their own: **3** Screen Setup, **4** Zoom (Screen Size), **5** Interface, **6** Window at Start. Everything else the 5.1 Display menu holds is in **Screen Setup** (also **View**, **Screen Setup**, and **Ctrl-F3**, **Shift-F1**): **1** Screen Options, **2** Display Characters, **3** Display of Merge Codes, **4** Window Options, **5** Reveal Codes, **6** Zoom; Window Margin is **7** of Display itself. Inside Screen Options and Window Options the items carry the numbers 6.2 gives them; what 6.2 has and this program does not (the bars of Graphics Mode, Quick Table Lines) is shown dim. The letters of the items work too.

| Choice | 5.1 (Shift-F1, 2, …) | 6.2 (Shift-F1, 2, …) |
|---|---|---|
| Text Screen Type | 3 | 2, 1 Screen Type |
| Colors | 1 | 2, 2 Color Schemes |
| Screen Font Attributes | 2 | 2, F |
| Screen Font (not in 5.1 or 6.2) | 2, 3 | 2, 3 |
| Bold on Screen | D | 2, B |
| Ribbon | N | 3, 1, 4 |
| Outline Bar | O | 3, 1, 5 |
| Button Bar | B | 3, 1, 7 |
| Select Button Bar, Button Bar Options | P, 2 and P, 3 | 3, 1, 8 and 3, 1, 9; View menu, Button Bar Setup |
| Menu Options (for the 5.1 menus) | 4 | (in the 5.1 interface only) |
| Pull-Down Menus (the menu bar of the 6.2 interface stays visible) | — | 3, 1, 1; View menu |
| Alt Key Activates Menus | 4, 4 | 3, 1, 2 |
| Framed Window | W | 3, 4, 1; Ctrl-F3, 1, 2 |
| Horizontal Scroll Bar | H | 3, 4, 3; View menu |
| Vertical Scroll Bar | V | 3, 4, 5 |
| Ruler on Top | U | 3, 4, 6 |
| Comments Display | 8 | 3, 4, 7 |
| Filename on the Status Line | 7 | 3, 4, 8 |
| Hard Return Display Character | R, H | 3, 2, H |
| Space Display Character | R, S | 3, 2, S |
| Reveal Codes Window Size | 6 | 3, 5 |
| Screen Size | 5 | 4 Zoom (Screen Size); 3, 6; View, Zoom |
| Window Margin (not in 5.1 or 6.2) | G | 7 |
| Window at Start (not in 5.1 or 6.2) | A | 6 |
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
| Language (a drop-down) | G | 4 |
| Delimited Text Options | D | 5 |
| Cursor Speed (a drop-down) | 3 | 6 |
| Auto Code Placement (a check box) | Shift-F1, O, A | T (also Shift-F1, O, A) |
| Prompt for Hyphenation (a drop-down) | 7 | 7 |
| Alternate Keyboard (6.2: [ ] WP 5.1 Keyboard (F1 = Cancel), checked = No) | 9 | K |
| Leave Block On (5.1: After Formatting; 6.2: After Block Operation; a check box) | L | V |
| Typing Replaces Blocked Text (a check box) | R | Y |
| Typing Aids | T | X, 1 (Extras of This Program) |
| Default Save Format | F | X, 2 |
| Formula Order in Tables | O (also Shift-F1, O, F) | X, 3 (also Shift-F1, O, F) |
| Start Screen (not in 5.1 or 6.2) | S | X, 4 |
| Check for a New Version at Start (not in 5.1 or 6.2) | N | X, 5 |

The 6.2 box is laid out as 6.2's: 1 to 5 open boxes, 6 and 7 are drop-down lists that open in place, the letters are check boxes that their letter, Space or a click turns on and off, and the buttons are OK and Cancel (Cancel puts back every setting changed in the box, Language and Prompt for Hyphenation too). A Allow Undo, F Format Document for Default Printer on Open, W WP 5.1 Cursor Movement and O Allow Duplicate Codes are shown dim, as settings this program does not have. X Extras of This Program holds what 6.2 does not have. Auto Code Placement and Formula Order are the same settings as the Work Like rows A and F. Beep Options (2) opens a box with three choices: Beep on Error, Beep on Hyphenation, Beep on Search Failure.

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
| Keyboard/Macro Files (6.2: Macros/Keyboards/Button Bar..., a box with Personal Path and Shared Path) | 2 | 2 |
| Grammar Checker (LanguageTool) and its Port | G | 3 Writing Tools..., 1 |
| Style Files, Library Filename, Shared Library Filename | 5 | 5 Style Files... (a box) |
| Documents | 7 | 7 |
| Template Files | T | T |
| Settings Folder (open it) | 8 | S |

As in 6.2 there are also 4 Printer Files, 6 Graphics Files, 8 Spreadsheet Files, R WP.DRS File and *.WFW Files and F Graphics Fonts Data Files; this program has no such files, and they are shown dim. 9 is QuickFinder Files. OK keeps what was changed, Cancel puts it back.

In the 6.2 interface these boxes have the buttons **Directory Tree... F8** and **QuickList... F6**, as in 6.2: they pick the directory for the path being typed (with none being typed, for the item with the focus or the first path).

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
| Blocked Text | Shift-F7 with Block on (asks `Print block?`) | 5 (dim without a block) |
| Select Printer, Number of Copies | S, N | S, N |
| Binding Offset | B | Shift-F8, 7, 9, 2 (Printer Functions), as in 6.2 |
| Booklet | O | 4 Multiple Pages, 7 Print as Booklet |
| Print Job Graphically | J | J |
| Output Options | — | U: 1 Sort, 2 Group, 3 Output Bins, 4 Offset Jogger, 5 Printer Properties |
| Collate Copies | L | U, then 1 Sort or 2 Group |
| Printer Properties | R | U, 5; or Shift-F1 (Setup...) |
| Multiple Copies Generated by, Text Quality, Graphics Quality | U, T, G | E, T, G |
| Print Color (Black: all text printed black; Full Color) | — | L |

The 6.2 box is laid out as 6.2's, in titled frames: *Current Printer* with the **Select...** button, *Print* (1 to 5 as radio buttons), *Output Options*, *Options* (6 to 8) and *Document Settings*, and the buttons **Setup... Shft+F1**, **Print**, **Close** and **Cancel**. As in 6.2 the number (or the letter) of 1 to 5 marks what is printed, and **Print** (Enter) prints it: **Shift-F7**, **2**, **Enter** prints the page. 3 Document on Disk asks for the name of the document first, 4 Multiple Pages opens its box. With Block on the box opens with 5 Blocked Text marked. **Close** (F7) leaves the box and keeps what you changed in it; **Cancel** (Esc) puts the settings of the box back as they were.

**Multiple Pages** (4) is the box Print Multiple Pages: **1** Page/Label Range, **2** Secondary Page(s), **3** Chapter(s), **4** Volume(s), **5** Odd/Even Pages, **6** Document Summary, **7** Print as Booklet, **8** Descending Order (Last Page First). Enter prints. In the 5.1 interface the same is typed at `Page(s):` (`o`, `e`, `s`, `d` with a page list).

**Control Printer** (6) shows the print queue of your system: **C** Cancel Job, **R** Rush Job (not possible, it says so), **\*** (Un)mark, **A** (Un)mark All, **S** Stop, **G** Go, **U** Update. In the 5.1 interface: 1 Cancel Job(s), 2 Rush Job, 3 Display Jobs, 4 Go, 5 Stop.

**Print Preview** (7) has the menus **File** (Setup: Black and White; Close), **View** (100% View, 200% View, Zoom In, Zoom Out, Zoom Area, Select Area, Reset, Full Page, Facing Pages, Thumbnails, Button Bar, Button Bar Setup) and **Pages** (Go To Page, Previous Page, Next Page), and a Button Bar. In the 5.1 interface View Document keeps its line 1 100%, 2 200%, 3 Full Page, 4 Facing Pages, with 5 Thumbnails and 6 Zoom behind it. See [Printing, View Document and PDF](Printing-View-Document-and-PDF#view-document).

## The other function keys

In this interface the function keys are those of the keyboard template of 6.2 (Help, Keyboard Template shows it). Where 6.2 differs from 5.1:

| Key | 5.1 interface | 6.2 interface |
|---|---|---|
| F3 | Repeat (Alternate keyboard) / Help (original) | Switch To: the box Switch to Document (Alternate keyboard, the keyboard of 6.2) / Help (original) |
| Ctrl-Del, Ctrl-Ins | (nothing) / copy the Block to the clipboard | With Block on: Cut and Paste, Copy and Paste (the text goes where the cursor is when Enter is pressed); without a block Ctrl-Del deletes the word, Ctrl-Ins does what it does in 5.1 |
| Ctrl-R | (nothing, or Repeat with the Ctrl-letter keys of 6.2) | Repeat |
| Ctrl-F5 | Text In/Out | Outline (the [Outline box](Styles-and-Outlines#the-outline-box-of-the-62-interface)) |
| F10 | Save | Save As: the box Save Document |
| Ctrl-F12 | (nothing) | Save: a document with a name is written at once; without a name, the box Save Document |
| Ctrl-F11 | (nothing) | Tab Set |
| Shift-F11 | Reveal Codes | WP Characters (as Ctrl-V) |
| Alt-F11 | Reveal Codes | Table Edit (in a table; outside one it asks for the table, as Table, Edit) |
| Shift-F12 | Block | Bookmark |
| Alt-F12 | Block | Envelope |

**Switch to Document** (F3 with the keyboard of 6.2, Home, Shift-F3 with either keyboard, Window, Switch to, or 8 in the Window box) is the box of 6.2: lines **1.** to **9.**, each with the path of the document open there, `(Untitled)` for one without a name, nothing for a number not in use; and the button Cancel, where the focus starts (Enter leaves the box). The number of a line goes to that document; one not in use is opened there, empty, as in 6.2. Tab and the arrows move the focus over the nine lines (the line with it has the cursor, as 6.2 shows it) and Cancel, Enter or Space on a line goes there; a click on a line does too. Shift-F3 alone still goes to the document used before; the 5.1 interface keeps its list of documents.

The names of the boxes follow 6.2 too: Alt-F1 Writing Tools, Ctrl-F2 Speller, F5 File Manager, Shift-F5 Date, Alt-F5 Mark, Ctrl-F6 Decimal Tab, Ctrl-F7 Notes, Shift-F10 Open/Retrieve. A keyboard file chosen in Setup, Keyboard Layout still decides first. A macro of 5.1 recorded with these keys keeps them as `{Ctrl F11}`, `{Shft F12}` and so on (`{Switch To}` and `{Outline}` for F3 and Ctrl-F5), and plays them so in this interface; in the 5.1 interface `{Shft F11}`, `{Alt F11}`, `{Ctrl F11}` are Reveal Codes and the F12 ones Block, as before.

### Notes (Ctrl-F7)

| Choice | 5.1 keys | 6.2 keys |
|---|---|---|
| Footnote | Ctrl-F7, 1 | Ctrl-F7, 1 |
| Comment | Ctrl-F5, 4 | Ctrl-F7, 2 |
| Endnote | Ctrl-F7, 2 | Ctrl-F7, 3 |
| Endnote Placement | Ctrl-F7, 3 | Ctrl-F7, 4 |

Below Footnote and Endnote the choices are the same in both: 1 Create, 2 Edit, 3 New Number, 4 Options. 6.2's Notes box adds **5** Edit Style in Document and **6** Edit Style in Note, which go straight to the styles of the number in the text and in the note (Options, 3 and 4 in this program); Insert Style in Note is dim. The Footnote Options and Endnote Options appear as a box with 5.1's numbers. Comment has 1 Create, 2 Edit, 3 Convert to Text (5.1: Ctrl-F5, 4, the same numbers). Endnote Placement first asks `Restart endnote numbering?`.

### Move (Ctrl-F4)

Ctrl-F4 opens the boxes of 6.2. With Block on it is **Move Block**: *Type* (Block, Tabular Column, Rectangle; Block is marked) beside *Action*: **1** Cut and Paste, **2** Copy and Paste, **3** Delete, **4** Append... (to the end of a file), **5** Delete and Append...; the buttons are Help and Cancel. The focus starts on Cut and Paste: Up and Down move it among the actions, Enter or Space does the one it is on. Tab goes on to Help, Cancel and Type, where Up and Down choose the type (B or R too; C is Copy and Paste, as in 6.2; a tabular column or a rectangle is highlighted as soon as it is chosen), then back to the actions. Cut and Paste and Copy and Paste then wait for Enter as before: `Move cursor; press Enter to retrieve.` Delete and Append... takes the text out only once it has been added to the file: Esc, an empty name or a file that cannot be written leave it where it was.

Without a block the box is **Move**: *Select* (**1** Sentence, **2** Paragraph, **3** Page) beside the same actions, which are dim and have no numbers until a choice of Select has blocked the sentence, paragraph or page around the cursor; then the actions have the numbers 1 to 5 and the focus (*Ctrl-F4, 2, 3* deletes the paragraph). Once something has been cut or copied the box has the button **Paste Block** (Paste Columns, Paste Rectangle for what was cut or copied last), P, which puts it in at the cursor; it takes the place of 5.1's 4 Retrieve. Close leaves the box with what Select blocked still blocked, Cancel (or Esc) takes that block away again. Tab goes Select, Paste Block, Action, Close, Cancel; a click chooses a choice or button. Edit, Cut and Paste and Copy and Paste of the menu bar, and Ctrl-Del and Ctrl-Ins with Block on, do what 1 and 2 do, without the box; Edit, Cut and Copy and Ctrl-X and Ctrl-C put the block on the clipboard at once, without waiting for Enter, and Edit, Paste and Ctrl-V put it in, as the Paste button does. Append to Clipboard is Edit, Append, To Clipboard.

### Date (Shift-F5)

| Choice | 5.1 keys | 6.2 keys |
|---|---|---|
| Date Text, Date Code, Date Format | Shift-F5, 1 / 2 / 3 | Shift-F5, 1 / 2 / 3 |
| Outline | Shift-F5, 4 | Ctrl-F5 (Shift-F5, O or 4 has the choices of 5.1, On, Off and the rest, for macros recorded with them) |
| Paragraph Number | Shift-F5, 5 | Shift-F5, P or 5 |
| Define | Shift-F5, 6 | Shift-F5, D or 6 |

The Date box of the 6.2 interface shows what 6.2 shows: the three choices, and under Date Format today's date in the format in use. 3 Date Format opens the box Date Formats with twelve formats: a number or letter chooses one, **OK** keeps it, and **E** (Edit) takes a pattern of your own. The letters O, P and D work in the Date box but are not shown.

### Columns/Tables (Alt-F7)

| Choice | 5.1 keys | 6.2 keys |
|---|---|---|
| Columns, Tables, Math | Alt-F7, 1 / 2 / 3 | Alt-F7, 1 / 2 / 3 |
| Columns: define | Alt-F7, 1, 3: 1 Type, 2 Number of Columns, 3 Distance Between Columns, 4 Margins; F7 | Alt-F7, 1 opens Text Columns: 1 Column Type, 2 Number of Columns, 3 Distance Between Columns, W Custom Widths (4 is free) |
| Columns: on / off | Alt-F7, 1, 1 / Alt-F7, 1, 2 | Alt-F7, 1, F7 (OK defines the columns and turns them on) / Alt-F7, 1, F |
| Balanced Newspaper columns | Alt-F7, 1, 3, 1, 4 | Alt-F7, 1, 1, 2 |
| Column Borders | Alt-F9, 7, 3; or Alt-F7, 1, 3, B | Alt-F7, 1, 5; or Alt-F9, 3, 3 |
| Floating Cell | Alt-F7, 3, 5 | Alt-F7, 4 |
| Tables: Create, Edit, Join, Split, Calculate All | Alt-F7, 2, 1 / 2, then Alt-F7 in the table (Join, Split) or Alt-F7, 3, 4 (Calculate) | Alt-F7, 2, 1 to 5 (Reformat All Numbers is dim). In a table Alt-F7 opens this box too, as in 6.2: the focus on OK, and 2 opens Tables with the focus on Edit (Alt-F7, 2, Enter is Table Edit) |
| Spreadsheet | Ctrl-F5, 5 | Alt-F7, 5 |

### Table Edit (Alt-F11, or Alt-F7, 2, 2)

With the 6.2 interface Table Edit shows the table alone at the top of the screen, as 6.2 does: the letters of the columns in the top line, the numbers of the rows in the four columns before the table, the text above and below it hidden; its commands are in a frame at the bottom:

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
| Space left and right of the text of the cells | 6, 1 (Left, Right) | 4, 7 (in Column Format, 2, the margins are dim: they are the table's) |
| Position of Table | 6, 3 | 4, P (a list: Left, Right, Center, Full, Set Position) |
| Display Negative Results | 6, 2 | 4, 6 (Number Type) |
| Size (number of rows and columns) | 1 | Ins and Del |
| Join with the next table, split the table | 1, 3 / 4 | Alt-F7, 2, 3 / 4 outside Table Edit; in it 4, O / H (buttons of Table Format) |
| Formula | 5, 2 | 5 (Formula): the box opens typing it; Enter, Enter (OK) |
| Point Mode (show the cell instead of typing it) | F4 in the formula | F4 in the formula |
| Formula Recognition while Typing | 6, 6 | 5, Enter, 2 |
| Copy Formula | 5, 3 | Ctrl-F4 (Move), 4 Cell, Copy: the box Copy Cell, 2 Down / 3 Right, 4 How Many |
| + Subtotal, = Total, * Grand Total | 5, 4 / 5 / 6 | 5, then + / = / * as the formula |
| Functions | 5, 7 | 5, F5 |
| Calculate | 5, 1 | A (Calc) |
| Names | 5, 8 | N (Names): 1 Cell, 2 Column, 3 Row, 4 Table, B Block, L List |
| Fill a block with a series | 5, 9 | U (AutoFill) |
| Lines: Left, Right, Top, Bottom, Inside, Outside | 3, 1–6 | 6 (Lines/Fill), 3–8, then the line style from the list |
| Lines: All | 3, 7 | 6, 1 Default Line (all lines of the table) |
| Shading On / Off | 3, 8 | 6, F (the box Fill Style and Color), 1 Fill Style, a shading or [None] |
| A line with any style and a colour | 3, the side, 8 More | 6, the side; 9 Line Color, 2 Choose Color |
| A fill style with colours | 3, 8, 3 | 6, F, then 1 Fill Style, 2 Foreground Color, 3 Background Color; for the whole table 6, 2 Border/Fill |
| Gray Shading (% of black) | 6, 4 | 6, F, 1, 10% to 100% Shaded Fill |
| Join, Split | 7, 8 | 7, 8 |
| Insert rows / columns | Ins, 1 / 2, then the number | Ins opens the box **Insert**: 1 Columns, 2 Rows, 3 How Many?, 4 Before Cursor Position, 5 After Cursor Position; Enter inserts. New rows and columns take the settings of the cursor's row or column. |
| Delete rows / columns | Del, 1 / 2 | Del opens the box **Delete**: 1 Columns, 2 Rows, 3 Cell Contents (with Block on: Block), 4 How Many?; Enter on OK (or F7) deletes |
| Move/Copy: Block, Row, Column | Ctrl-F4, 1 / 2 / 3 | Ctrl-F4 or M opens the box **Move**: 1 Block, 2 Row, 3 Column, 4 Cell, then the button Move (M) or Copy (P) |
| Move/Copy: Retrieve | Ctrl-F4, 4 | Ctrl-F4 or M, the part, Retrieve (E) |

Cell Format, Column Format and Table Format are boxes with the frames of 6.2; a number opens its group, whose entries are then numbered (1, 1 is Bold). What they change shows at once; OK or F7 keeps it as one undo step, Cancel or Esc takes it back. While a box is open over Table Edit, its frame is single-lined and without titles, as in 6.2. Row Format, 7 Header Row marks the row of the cursor; the rows above it become header rows too (the header rows are always the first rows of the table). In the 5.1 interface Ins inserts at the cursor; the 6.2 Insert box also inserts after it (5).

### File Manager (F5)

F5 opens the box **Specify File Manager List** with the directory and pattern (`*.*`): type another, or press Enter. **Down** (or a click on `↓`) opens the list of the directories and patterns listed before. **F6** QuickList and **F4** QuickFinder are there too, **F8** shows the Directory Tree, and **F5** (Redo) shows the last list again, with its marked files and the bar where it was; Redo is dim while there is no list to bring back. In Black & White the buttons stand in parentheses, `(QuickList... F6)`, with the key bright. The list then stands in the box **File Manager**, the commands in a column at its right. **Enter** (or 1, or a double click) on a directory lists it at once; on `..  Parent` it goes up one level with the bar on the directory just left. A choice that can do nothing on what the bar stands on is dim (dark grey, in Black & White plain without the bright letter): on `.` and `..` Copy, Move/Rename, Delete and Print; on a directory Copy and Print; marked files are copied or deleted wherever the bar is.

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
| Find: the files that contain a word | 9 | F QuickFinder |
| Search for Filename: the next name that contains a text | — | E or F2 (Backward Search: upward) |
| Name Search | N or F2 | N |
| QuickList | Q° or F6 | Q or F6 |
| Sort/Setup° (found files: sort by name or relevance) | U or Shift-F1 | S or Shift-F1 |
| Short/Long Display | 5 | S, then 6 |
| Directory Tree° | T or F8; F8 at the Dir prompt | F8; F8 in Specify File Manager List |
| (Un)mark | * | * |
| (Un)mark All | Alt-F5 | Home, * or Alt-F5 |

Typing **=** in the field of Specify File Manager List opens the box **Change Default Directory** over it, as in 6.2 (H in the File Manager opens it over the list): the field *New Directory* with the present directory, selected (what is typed replaces it), and the buttons **Directory Tree... F8**, **QuickList... F6**, **OK** and **Cancel**. OK makes the directory the default one (with a home directory set in Location of Files, the box is called Change Home Directory and changes that one); Specify File Manager List then shows it with `*.*` (from the File Manager it opens for that, and OK there lists the directory). A directory that is not there is made if you answer Yes to `Create Directory …?` (No is the suggestion); as in 6.2, the default directory stays the same then. Tab and Shift-Tab go round the field and the buttons, on the buttons the arrows too. As in 6.2, **=** opens the box wherever the cursor stands in the field, but not while a button has the focus; and in Specify File Manager List, Change Default Directory, Open Document and the file prompts (Append To and the like) typing does nothing while the focus is on a button or a choice: Tab back to the field first. At the other file prompts `=` is an ordinary character, as in 6.2.

The long display shows the name, the size (large sizes as K, M or G) and the date; the short display the names alone, so that long names fit. The bottom of the list counts the files and the marked ones, and the top of its frame names the order (`Sort by: Date/Time, Descending`). Choices marked ° are extras of the 5.1 interface: they disappear when the extras are hidden.

**File Manager Sort/Setup** (S or Shift-F1) has **1 Sort List by** (Filename, Extension, Date/Time, Size, Descriptive Name, Descriptive Type, No Sort), **2 Display List Mode** (File Names, or Descriptive Names and Types), **3 Descending Sort**, **4 WordPerfect Documents Only**, **5 Compressed Print for List** and **6 Short Display (Names Only)**. In 1 and 2 choose with the letter, the number or the arrows. OK uses the choices until the program ends; **D** Save Defaults to Setup File keeps them. 6.2 has a speedup file for descriptive names at 6; this program does not need one, so 6 is the short display. In the 5.1 interface the same choices are a menu, **1** to **5**, with **6** Save as Defaults.

**Directory Tree** (F8) shows the directories of the drive as a tree, opened down to the directory you came from. Right opens a directory, Left closes it or goes to its parent. **1** Select Directory (or Enter, or a double click) lists it, **2** Other Drive asks for a drive or a directory, **3** Rescan Drive reads the disk again, **4** Use as Pattern puts the directory into the prompt so that you can change the pattern, **N** Name Search goes to a name, and **Shift-F7** prints the tree. In 6.2 Other Drive is a list of drives; here you type the drive.

**QuickFinder Search** (F or F4) has Search For (F), Search In (I: Directory, Subtree, QuickList Entry, Index), File Pattern (P), File Date Range (D: All Dates, On, Before, After, Between), Document Component (C: Entire Document, Text Only, Summary Fields Only, First Page Only) and Index Groups (G); the buttons are Indexer (F4), QuickList (F6), Clear (L), OK and Cancel. A directory, a subtree and a QuickList entry are searched without an index. In Search In, Index, several index names with `;` between them or the name of an index group search several indexes at once. 6.2 has Document Component in its Operators box and has no index groups in this box; Drive, Search Results, Setup, File List, Redo, Operators and Update Index are not there.

**Look** (3) shows the document summary first when the document has one: 1 Next, 2 Prev, 3 Look at Text, 4 Print Summ, 5 Save to File. From the text, 3 goes back to the summary. Look at a picture file shows the picture in Graphics Mode and Page Mode, and its type, file size and dimensions in Text Mode.

**Look at Document** is the text of the file with a cursor and a scroll bar, and the choices of 6.2 in a box at the foot:

| Choice | Keys |
|---|---|
| Next, Previous file of the list | 1 or N, 2 or P |
| Open into a new document | 3 or O |
| Delete (after asking; the next file is shown) | 4 or D |
| * Mark: marks or unmarks the file in the list | 5, * or M |
| Scroll: the arrows move the text instead of the cursor (once more: off) | S |
| Search forward, backward | F2 (or E), Shift-F2; type, then F2 or Enter |
| Block | Alt-F4 or F12, then the arrows |
| Clipboard: Save Block to Clipboard, Append Block to Clipboard | Ctrl-F1 (or C) with a block |
| Look at Summary (a document with a summary) | L |
| Close | F7, Esc or Enter |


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

A choice that can do nothing at the moment is dim (dark grey without the coloured letter; in Black & White plain text without the bright letter), and its key does nothing: in the Speller box Word, Page, Document, From Cursor and Count Words while the document has no word, Word and From Cursor when no word stands at or after the cursor; in Word Not Found Replace Word when there is no suggestion, Ignore Numbers once numbers are ignored. In the Speller box Tab and the arrows move the focus from Close to the choices, and Enter starts the one with the focus. The boxes under the text have the focus too: in Word Not Found Tab goes from the suggestions (whose keys Up and Down stay) to the eight choices and Cancel, and on them Up and Down move it as well (Left and Right stay Edit Word, as in 5.1); Double Word and Irregular Case start on their first choice; Look Up Word goes from the field to Close; Select Dictionary starts on Cancel and the arrows go over the dictionaries. Enter or Space does what has the focus.

### Writing Tools (Alt-F1)

In the 6.2 interface **Alt-F1** opens the box **Writing Tools**: **1** Speller, **2** Thesaurus, **3** Grammar, **4** Document Information, **5** Disable Speller/Grammar (in this part of the document), **6** QuickCorrect. Each opens what it names; the arrows move in the box and Enter chooses. **5** puts the code `[Speller/Grammatik:Off]` at the cursor: the Speller, the red underline and the grammar check leave the text after it alone. Where the checking is off, the box shows `[X]`, and **5** puts `[Speller/Grammatik:On]`: checked again from there. With a Block on, **5** switches the checking off for the Block only. **6** opens the box **QuickCorrect**, see [Spelling, Thesaurus and Languages](Spelling-Thesaurus-and-Languages#quickcorrect). **Tools**, **Writing Tools** on the menu bar opens the same box. 6.2 has Grammatik in place of Grammar. In the 5.1 interface Alt-F1 is the Thesaurus, as in 5.1.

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

The keyboards stand in a box, the choices beside it; the one in use has a `*`. Keyboard files of 5.1 and of 6.2 are listed and can be selected; Select says on the message line which keyboard is now in use (or why a file cannot be used, and the list stays open). Edit and Map open keyboards of 5.1 only.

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

**3** Edit opens the box **Edit Keyboard**, as 6.2 has it: over the whole screen (Setup and Keyboard Layout are not seen while it is open), the keys of the keyboard in a list with **Key**, **Action** and **Description** (the action is `TEXT`, `MACRO` or the name of a command of 6.2, such as `BoldKey`; the keys in the order of the keyboard's key table), the choices under the list.

| Choice | 5.1 keys in Keyboard: Edit | 6.2 keys in Edit Keyboard |
|---|---|---|
| Create (a key and its action: the box Create Key) | 4 | 1 or C |
| Edit (the key of the bar: the box Edit Key) | 1 or Enter | 2, E or Enter |
| Delete Mapping (asks `Delete mapping for Alt+K`, No first; the key has its original action again) | 3 | 3 or D |
| Key Name Search (a small box `Name Search`, `Key:`: press the key; the bar goes to it) | — | N |
| Move (the action to another key; this program's own, not in 6.2) | 5 | M |

Description, Save Macro and Retrieve Macro are in the box Edit Key, as in 6.2. Cancel (Esc) asks `Cancel changes?` (No first) when something was changed.

**Create Key** (1) waits for the key: press it, and it stands after `1. Key:` (`Alt+I`); the key's own command stands after Action Type (`ALTI`), as in 6.2. **Edit Key** (2) opens with the focus on OK. Both have the same items:

| Item | What it does |
|---|---|
| 1 Key | Press another key (Edit Key: the mapping goes to that key). |
| 2 Description | Type the description (up to 40 characters). |
| 3 Text | The key types a text: type it in the field, Enter. |
| 4 Command... | The box **Keyboard Commands**: the commands of 6.2 by name (`AdvanceDlg`, `ALTA` … `BoldKey` …), the key's present one marked `*`; typing goes to the first name that begins so; Enter or Select gives it to the key. A keyboard of 5.1 lists only the commands it can hold. |
| 5 Macro | The key plays a macro. Its three entries are then numbered: **1 Edit/Create Macro** opens the macro editor of 6.x macros on the key's macro (the same editor as Macro Edit; Ctrl-PgUp lists the commands; F7 compiles it and puts it back into the key, with errors the list of them); **2 Retrieve Macro** takes a macro file (`Macro Name:`, with File List F5 and QuickList F6) into the key; **3 Save Macro** writes the key's macro as a macro file (`Save Macro to File`, `Filename:`). Esc leaves the entries. |

OK (or F7) puts the key into the list; the keyboard file is written when Edit Keyboard is left with OK. A keyboard created in the 6.2 interface (Keyboard Layout, 2 Create) is a keyboard of WordPerfect 6, as in 6.2, so its keys can have macros of 6.x; a keyboard of 5.1 stays one of 5.1, and its macros are macros of 5.1 (keystrokes): Edit/Create Macro opens the key macro editor of 5.1 for them, and Retrieve Macro takes only macros of 5.1.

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

In the Style List the focus is on the list, where Up and Down move the bar; Tab (or Shift-Tab) goes to Close and back, as in 6.2, and on Close the arrows move it too. Enter or Space on the list selects the style, on Close closes the box. Edit Style starts on OK; Tab and Shift-Tab (and Up and Down) go round Style Name, Description, Style Type, Based On, Style Contents, Show Style Off Codes, Enter Key Action, OK and Cancel. On Style Name or Description the text is typed at once, and Tab takes it and goes on; on the others Enter or Space does what the number does (opens the type list, the contents, ticks Show Style Off Codes …).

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
| Box options of a kind | Alt-F9, the kind, 4 | Alt-F9, B, B, 5 Options, then the kind: the box Figure Box Options (and so on) |
| Box styles | Alt-F9, 8 | Alt-F9, 1, 4 Styles |
| Retrieve Image | Alt-F9, 1, 1, 1 and the name | Graphics menu, Retrieve Image |
| Line | Alt-F9, 5 | Alt-F9, 2, 1 Create: the box Create Graphics Line (both directions); 2 Edit: Select Graphics Line To Edit, then Edit Graphics Line; 3 Styles (the line styles of the document). See [Graphics](Graphics#graphics-lines-in-the-62-interface) |
| Borders | Alt-F9, 7 | Alt-F9, 3: the boxes Create Paragraph, Page and Column Border, Customize and its boxes, and 4 Styles (the list Border Styles), as in 6.2; see [Graphics](Graphics#the-border-boxes-of-the-62-interface) |
| Fill styles | in the border of a box or paragraph | Alt-F9, 4 Fill Styles |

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
| Edit ToA Full Form | Alt-F5, 5, 4, 2 | Alt-F5, 1, 3 |
| Cross-Reference: Reference, Target, Both | Alt-F5, 1, then 1 / 2 / 3 | Alt-F5, 1, 4 / 5 / 6 |
| Define | Alt-F5, 5 | Alt-F5, 2 |
| Expand Master Document | Alt-F5, 6, 3 | Alt-F5, 3, 1 |
| Condense Master Document | Alt-F5, 6, 4 | Alt-F5, 3, 2 |
| Subdocument | Alt-F5, 2 | Alt-F5, 3, 3 |
| Generate tables, indexes, references | Alt-F5, 6, 5 | Alt-F5, 4 |
| Bookmark (create, find) | Alt-F5, 8, 2 / 3 | Alt-F5, 5, 3 / 1 |
| Bookmark list (Find and Block, Rename, Delete, Move) | Alt-F5, 8, 5 | Alt-F5, 5 |
| Hyperlink (create, follow) | Alt-F5, 8, 1 / 4 | Alt-F5, 6, 1 / 4 |
| Hypertext: Edit, Delete, Return from Jump, Next, Previous, Hypertext is Active | Alt-F5, 8, 6° | Alt-F5, 6, 2 / 3 / 5 / 6 / 7 / 9 |
| Hidden Text | Ctrl-F8, 6, 1 | Alt-F5, 7; or Font, Hidden Text... on the menu bar |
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
| Shell Command (5.1: DOS Command) | Ctrl-F1, 5 | Ctrl-F1, 6 |
| Save to / Append to / Retrieve Clipboard | Ctrl-F1, 2 / 3 / 4 | Ctrl-F1, 3 / 4 / 5 |
| Line Draw | Ctrl-F3, 2 | Ctrl-F3, 5 |
| Rewrite | Ctrl-F3, 3 (or Ctrl-F3 twice) | Ctrl-F3, R (or Ctrl-F3 twice) |
| Page Mode / Text Mode | Ctrl-F3, 4 | Ctrl-F3, 4 / 2 |
| Graphics Mode | Ctrl-F3, 5 (6 from Page Mode) | Ctrl-F3, 3 |
| Zoom (in Page Mode) | Ctrl-F3, 5 | Ctrl-F3, 7 (Percentage or Page Width) |
| Screen Setup | Shift-F1, 2 (Setup: Display) | Ctrl-F3, Shift-F1 in the Screen box (Setup... Shft+F1, as in 6.2); also Shift-F1, 2, 3 and View, Screen Setup... (Ctrl+F3 on the menu, as in 6.2) |

### Font (Ctrl-F8)

The 6.2 Font box is laid out as 6.2's. At the top, in a frame, **1** Font and **2** Size are drop-down lists: **1** (or **F**, or Enter on the field) opens the list of the fonts (the ones Font Setup shows) over the box, as 6.2 draws it: an edit row for a name search, nine names with the font in use marked `*` (on the last row as the list opens), a scroll bar; the numbers of the box are hidden while it is open. The arrows show the font in *Resulting Font* at once; Enter takes it and Esc puts the old one back, both with the focus on OK; Tab takes it and opens the Size field; type the start of a name: the first font that starts so gets the bar and shows in *Resulting Font* at once (letters that match no name leave the last one found), and Enter or F7 takes what is shown. **2** (or **S**) opens the Size field in a frame of its own with the size selected: type a size (`14`, `10.5`) and press Enter (focus on OK); Down (or a click on the field's ↓) opens the list of sizes (numbers without "pt") with the bar on the size in use, whose arrows show the size at once; what the bar shows is what Enter takes. For a size the list does not have (10.5) the list shows the sizes around it with no bar, and Enter keeps 10.5, as in 6.2; Down puts the bar on the size above it, Up on the size below. Esc puts the old size back. Opening and leaving the field, or the list with Esc, never changes a size that is not in the list. The closed field and Resulting Font show whole sizes right-aligned (` 8pt`). A change of the size alone gives a font code with the same name (6.2 writes `[Font Size:14pt]`; this program has no code for the size alone). The mouse: a click on a name or size takes it, the arrows of the scroll bar move, a click outside the list ends it as Enter does. Below are the groups **3** Appearance (check boxes), **4** Relative Size and **5** Position (radio buttons) and **6** Underline (Spaces, Tabs: whether underlining runs through spaces and tabs, 5.1's Shift-F8, 4, 7), each in its titled frame. The box opens with the focus on **OK**, so that Enter right away closes it and changes nothing (no code, the document not modified). As in 6.2, the keys of the box itself are the numbers and the highlighted letters **F** (Font list), **S** (Size list), **A**, **R**, **P**, **U** (the groups), **N** (Normal) and **C** (Color...). A group's number or letter goes into the group: its items then show their numbers and highlighted letters, and the other numbers are hidden. In the group a number or letter marks its item and takes you back out (to OK); Enter marks the item with the focus and goes out too, Space marks it and stays, the arrows go from item to item (Right and Left to the next column), Esc goes out as it is, Tab goes out to the next place. Tab and the arrows at the top go from place to place: OK, Cancel, Font, Size, the four groups (Enter or Space goes into one), Setup, Normal, Color.... The frame *Resulting Font* (one line) shows the font, its size and the attributes that are marked. The buttons: **Setup... Shft+F1**, **Normal** (all attributes off; dim while none is on), **Color...** (**C**: the box **Color Selection** over the Font box, as in 6.2: the colours of the Color Printing Palette in use, **1** Select, **2** Shade (% of Color), **3** Custom Color... (red, green, blue), **N** Name Search (Enter after a shade puts the focus back on the list, where **1** or Enter selects, as in 6.2; **1** on a button only goes to the list), the red, green and blue of the colour highlighted; Graphics Mode dim; Close, Cancel), **OK** and **Cancel** (Esc). Select in Color Selection puts the colour code in at once and comes back to the Font box with what was marked; as in 6.2, Cancel of the Font box then does not take the colour out. Esc there comes back without a colour. Apart from the colour nothing changes in the document until OK. With Block on, the font, the size, the colour and the underlining change for the block only, and the attributes go around it; as in 6.2, the cursor stays where it was in the block. Keystroke macros recorded in the Font box with version 2.0.9 or earlier may press other things now (the letters are those of 6.2); none of them loses text, but record them again. Hidden Text and Drop Cap are not in this box, as in 6.2: they are **Font**, **Hidden Text...** and **Font**, **Drop Cap...** on the menu bar (Hidden Text also Alt-F5, 7; Drop Cap also 8 in Format: Character). The Font menu of the menu bar switches each attribute directly, and has *Print Color...*, which opens the box Color Selection, as **C** in the Font box does (with Block on, the colour goes around the block). **Shift-F1** in the Font box opens Font Setup: **1** Select Initial Font, **2** Select Graphics Fonts (which fonts the lists show), **R** Size Ratios, **C** Color Printing Palette (the palette Color Selection shows). F7 or Esc in Font Setup comes back to the Font box with what was marked. In the 5.1 interface it is **Ctrl-F8**, **6** Other, **4** Font Setup, with the same choices numbered 1 to 4. The Color Printing Palette is also **6** in the Setup box. See [Formatting](Formatting#font-setup).

### Open and Save (Shift-F10, F10)

| 5.1 | 6.2 |
|---|---|
| Shift-F10: the prompt `Document to be retrieved:` | The box **Open Document**: Filename; Method (Shift-F10 changes it): Open into New Document, Retrieve into Current Document, Open as Copy; Down: the last four files; F4 Templates, F5 File Manager, F6 QuickList |
| F10: the prompt `Document to be saved:` | F10 (Save As) and Ctrl-F12 (Save) on a document without a name: the box **Save Document**: Filename; Format (the list of all formats); Shift-F1 Save Setup (1 Fast Save, 2 Default Save Format); F9 Code Page; F5 File List; F6 QuickList; F8 Password |

Fast Save is remembered and changes nothing. See [Files and Formats](Files-and-Formats).

### Exit (F7)

As in 6.2, the box has the number of the document as its title and names the file: `Save C:\Letters\Smith.docx?`, or `Save (Untitled)?`.

| Choice | What it does |
|---|---|
| **S** Save As... | The box Save Document, then the box Exit |
| **Y** Yes | Saves under the name the document has, without another question (a document without a name: the box Save Document), then the box Exit. If another program changed the file meanwhile, or its format cannot hold everything, you are asked first. |
| **N** No | The box Exit |
| Cancel, or **F7** again | Back to the text |

Enter is Yes for a changed document (the box says `Document has been modified.`) and No for an unchanged one. The box **Exit** asks `Exit Blue Screen Writer 51?` or, with another document in use, `Exit Document 2?`: **Y** leaves, **N** clears the screen for a new document, Cancel or F7 goes back to the text. When the changes were not saved it says so, and Enter is Cancel.

### Search and Replace (F2, Shift-F2, Alt-F2)

| 5.1 | 6.2 |
|---|---|
| F2, Shift-F2: the prompts `-> Srch:` and `<- Srch:` | The box **Search**, numbered 1 to 5 as in 6.2 (the numbers show and choose while no text is being typed): Search For; Backward Search, Case Sensitive Search, Find Whole Words Only, Extended Search (their letters S, B, C, W, X); F5 Codes, Shift-F5 Specific Codes; F2 searches |
| Alt-F2: `w/Confirm?`, `-> Srch:`, `Replace with:` | The box **Search and Replace**, numbered 1 to 8 as in 6.2 (the numbers show and choose while no text is being typed): Search For, Replace With, Confirm Replacement, Backward Search, Case Sensitive Search, Find Whole Words Only, Extended Search, Limit Number of Matches (their letters S, R, F, B, C, W, X, L); F2 replaces |
| At a prompt: Shift-F1 the options, F5 the codes, Shift-F5 codes with a value (extras) | in the boxes |

While a text field has the focus, letters and numbers are typed into it; Enter, Tab or Shift-Tab leave it, and then the letters and the numbers choose. Tab goes on from the text to the check boxes, Specific Codes, Search F2 and Cancel; Space or Enter ticks the check box with the focus (Enter then moves on to Search F2). Codes (F5) puts a code into a text, so it is dim while no text has the focus. The buttons name their keys, which are bright; in Black & White the buttons stand in parentheses, `(Specific Codes... Shft+F5)`.

See [Editing Basics](Editing-Basics#search-f2-shift-f2).

### Convert Case, Characters, QuickMenu

- **Shift-F3** with Block on: the box Convert Case with 1 Uppercase, 2 Lowercase, 3 Initial Caps.
- **Ctrl-V**, **Ctrl-2** (and **Ctrl-W** with the Ctrl-letter keys of 6.2): the box **WordPerfect Characters** with 1 Number (and beside it the Unicode number, U, which 6.2 does not have), 2 Set and 3 Characters, laid out as in 6.2. In the 5.1 interface press the Compose key twice.
- The right mouse button opens the menu bar, or a QuickMenu when **Shift-F1**, **O**, **R** says so (in both interfaces). This choice does not depend on the interface.

## The menu bar

With the 6.2 interface the bar has the ten menus of 6.2. Each item does what the key shown beside it does. An item shown dim (dark grey, in Black & White plain without the bright letter) cannot be chosen at the moment; the 5.1 interface shows it in brackets (Cut, Copy and Convert Case need a Block, Paste something cut or copied; the Table items below Edit need the cursor in a table). A ► opens a submenu, given here in parentheses; a semicolon stands where the menu has a separator line, as in 6.2.

| Menu | Items |
|---|---|
| **File** | New, Open, Retrieve, Open as Copy, Template, Close, Save, Save As; File Manager, Master Document (Expand, Condense, Subdocument), Compare Documents (Add Markings, Remove Markings, Compare with Disk Document, Accept All Changes, Reject All Changes, Revisions, Track Changes), Summary; Setup (Mouse, Display, Environment, Keyboard Layout, Location of Files, Color Printing Palette, Initial Settings, Work Like), Print, Print Preview; Go to Shell, Exit, Exit All Docs (Home,F7: as in 6.2, Home and F7 leave all documents, asking about each one that is not saved) |
| **Edit** | Undo, Redo, Undelete, Repeat; Cut and Paste (Ctrl+Del), Copy and Paste (Ctrl+Ins), Cut, Copy, Paste, Append (To File, To Clipboard); Block, Select (Sentence, Paragraph, Page: only blocks the text, as in 6.2; the Move box is Ctrl-F4), Convert Case (To Upper, To Lower; dim without a Block, as in 6.2); Search, Replace; Bookmark, Go to (Set QuickMark and Find QuickMark are buttons of the box Bookmark, and Ctrl+Q, Ctrl+F) |
| **View** | Text Mode, Graphics Mode, Page Mode (the one in use has a check mark); Reveal Codes, Ribbon, Ruler, Outline Bar, Pull-Down Menus; Button Bar, Button Bar Setup (Edit, Select, Options); Zoom (Automatic, Whole Page Width, Classic 80 Columns, Larger Text, Smaller Text, Smallest Text; in Text Mode Ctrl+= and Ctrl+Shift+- do the last two, in Page and Graphics Mode they zoom the page), Split Window, Print Preview; Horizontal Scroll Bar, Vertical Scroll Bar; Screen Setup |
| **Layout** | Character, Line, Page, Document, Columns; Envelope, Make It Fit, Other; Margins, Justification (Left, Center, Right, Full, Full, All Lines), Tab Set, Alignment (`Indent ->`, `Indent -><-`, `Margin Rel <-`, Center, Flush Right, Tab Align, Hard Page); Header/Footer/Watermark, Footnote and Endnote (Create, Edit, New Number, Options; Endnote also Placement), Comment (Create, Edit, Convert to Text); Styles, QuickFormat |
| **Tools** | Writing Tools (the Writing Tools box, as Alt-F1); Macro (Play, Record, Control; Stop and Edit), Outline (On, Off, Move Family, Copy Family, Delete Family, Outline Style; Edit Outline, Show Levels, Hide/Show Body Text, Hide Family, Show Family, Change to Body Text / Outline Level), Merge (Run, Define), Sort, Date (Text, Code, Format); Index (Mark, Define), Table of Contents (Mark, Define), List (Mark, Define), Cross-Reference (Reference, Target, Both), Table of Authorities (Mark Short, Mark Full, Short Form, Define), Generate; Math (On, Off, Define, Calculate, Floating Cell), Spreadsheet; Hypertext |
| **Font** | Font; Normal, Size/Position (Superscript, Subscript; Fine, Small, Large, Very Large, Extra Large), Bold, Underline, Double Underline, Italics, Outline, Shadow, Small Caps, Redline, Strikeout; Print Color; Characters, Hidden Text, Drop Cap, Number Form (an addition of this program) |
| **Table** | Create Table, Edit (Alt+F11), Multiple Tables (Reformat All Numbers dim, Join, Split), Floating Cell (Create, Edit); Insert, Delete, Join Cells, Split Cell(s), Copy Cell; Cell Format, Column Format, Row Format, Table Format, Lines/Fill; Calculate (All, Current Table), AutoFill (with Block on), Formula, Names, Size Column to Fit |
| **Graphics** | Retrieve Image; Graphics Boxes (Create, Edit, Numbering, Styles, Options), Graphics Lines (Create, Edit, Styles), Borders (Paragraph, Page, Column, Styles); Fill Styles, Line Styles; Line Draw |
| **Window** | Minimize, Frame, Maximize; Tile, Cascade; Next, Previous, Switch, Switch to (the box Switch to Document; F3 with the keyboard of 6.2); Move, Size, Split Screen |
| **Help** | Contents, Index, How Do I, Template; Coaches, Macros, Tutorial; System Information |

In the Edit menu, as in 6.2, **Cut and Paste** and **Copy and Paste** take the block and wait for Enter where it goes (`Move cursor; press Enter to retrieve.`), while **Cut** and **Copy** put it on the clipboard at once (and of your system's); **Paste** (Ctrl-V with the Ctrl-letter keys of 6.2) pastes the clipboard of your system: what you copied last, here (with its codes) or in another program. The highlighted letters are those of 6.2: Cut and Past**e**, Cop**y** and Paste, Cu**t**, **C**opy, **P**aste, **S**elect, Searc**h**.

**Help, How Do I** presses the right keys for the interface in use and shows them; **Help, Coaches** teaches a task step by step.

**Tools**, **Macro** has the three items of 6.2: Play (Alt+F10), Record (Ctrl+F10) and Control (Ctrl+PgUp). Two items are this program's own: Stop ends the recording, and Edit opens a macro in the macro editor (Home, Ctrl-F10). Record and Edit can be chosen while no macro is recorded, Stop only while one is.

## What stays as in 5.1

- The box **Text In/Out** of 5.1 (1 Dos Text, 2 Password, 3 Save As, 4 Comment, 5 Spreadsheet, 6 Revisions, 7 Document Info, 8 Link/Bookmark) keeps its 5.1 numbers where a menu item opens it (File, Compare Documents, Revisions; the password is F8 in the Save Document box, as in 6.2). Its key, Ctrl-F5, is Outline in this interface, as in 6.2; the choices are on the keys of 6.2: F10 Save As, Ctrl-F7 Comment, Alt-F7 Spreadsheet, Alt-F1, 4 Document Information.
- These screens fill the screen and are numbered as in 5.1: **Page Number Position**, **Math Definition**, **Paragraph Number Definition** (Shift-F5, D), the definition screens of **Mark Text, Define** (the Define box itself is new), **Select Printer**, the **Base Font** list, **Document Information**, **Spreadsheet: Import**, and the **macro editor** (Macro: Edit).
- Line Draw, Go To and Outline Edit stay on the bottom line.
- A macro that presses menu numbers was recorded for one interface. Where the numbers differ, it does not do the same in the other. Macros that use the letters work in both.

## What 6.2 has and this program does not

The list is in [For WordPerfect 6 Users](For-WordPerfect-6-Users#not-here). In the boxes on this page these numbers are left free:

| Box | Free | What 6.2 has there |
|---|---|---|
| Display (Shift-F1, 2) | 1 | Graphics Mode Screen Type/Colors |
| Screen Setup (Shift-F1, 2, 3) | 3 | Display of Merge Codes |
| Screen Options (Shift-F1, 2, 3, 1) | 3, 6, G | Ribbon and Button Bar of Graphics Mode, Show Graphics |
| Window Options (Shift-F1, 2, 3, 4) | 2, 4, 9 | Scroll bars of Graphics Mode, Quick Table Lines |
| Location of Files (Shift-F1, 5) | 4, 6 | Printer Files, Graphics Files |
| Line Numbering Format | 1, 3, 5 | |
| Character Format (Shift-F8, 6) | 7 | Special Codes |
| Print (Shift-F7) | 9 | Fax Services |
| Text Columns (Alt-F7, 1) | 4 | Line Spacing Between Rows (shown, dim) |
| Shell (Ctrl-F1) | 2 | |
| Hypertext (Alt-F5, 6) | 8 | Edit Hypertext Style (shown, dim) |
| Sort | 6 | Allow Undo (a sort can always be undone) |
| Edit Text Screen Colors | 5 | Font |
