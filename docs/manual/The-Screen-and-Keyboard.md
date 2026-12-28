# The Screen and Keyboard

## The editing screen

When you start Blue Screen Writer 51 you see an almost empty blue screen. That is your page. There are no toolbars: everything is done with the function keys, just as in WordPerfect 5.1.

This page describes that screen, the keyboard, the menus and the mouse as they are when you first start the program: the **5.1 interface**. If you learned WordPerfect 6, you can have the menus as dialog boxes instead; see [For WordPerfect 6 Users](For-WordPerfect-6-Users). How the two fit together is explained in [Two Interfaces, One Program](Two-Interfaces-One-Program).

The keys on this page are those of the 5.1 interface. Where the 6.2 interface differs, its keys are given as *6.2 interface: …*; the complete list is in [The 6.2 Interface](The-6.2-Interface).

At the bottom of the screen is the **status line**:

```
C:\Users\...\Letter.docx                             Doc 1 Pg 1 Ln 1" Pos 1"
```

| Part | Meaning |
|---|---|
| left side | The file name of the document (can be switched off: **Shift-F1**, **2** Display, **7**; *6.2 interface: **Shift-F1**, **2**, **S**, **4**, **F***). Messages and prompts also appear here. A message (such as `* Not found *`) goes away at the next key you press, or by itself after a few seconds (an error message after a little longer); a prompt stays until you answer it. |
| **Doc 1** … **Doc 9** | Which document you are working in. |
| **Pg** | The page the cursor is on, numbered as the document numbers it: after a New Page Number (**Shift-F8**, **2**, **6**, **1**) of 30 it shows `Pg 30`, the next page `Pg 31`, as in 5.1 and 6.2. The number counts from where the code stands: on the lines above a code in the middle of a page the old number is shown. Roman page numbers are shown in digits (`iv` as `Pg 4`). |
| **Ln** | The distance of the cursor line from the top of the page. |
| **Pos** | The distance of the cursor from the left edge of the paper. The number is shown in the colour or style of the text attributes at the cursor (for example bold), as in 5.1. |
| **Col** | Shown in front of "Doc" when the cursor is inside text columns. |

The left side of the status line also shows these words while they apply:

| Word | Meaning |
|---|---|
| **Block on** (blinking) | A Block is being marked. |
| **Macro Def** (blinking) | A macro is being recorded. |
| **Typeover** | Typing replaces text instead of inserting it. |
| **Math** | The cursor is in a Math area. |
| **Outline** | Outline mode is on. |
| **Levels 1-2**, **Body hidden** | Part of an outline is folded away (see [Styles and Outlines](Styles-and-Outlines)). |
| **[Track]** | Track Changes is on. |

The units of Ln and Pos (inches, centimetres, points…) are set in **Shift-F1**, **3**, **8** Units of Measure (*6.2 interface: **Shift-F1**, **3**, **3***).

### Several documents

You can have two documents open at the same time, **Doc 1** and **Doc 2**, and **Shift-F3** (Switch) changes between them, as in 5.1. Doc 2 has its own screen colour (white on cyan with the standard colours), so you always know where you are.

If two are not enough, there are nine (as in WordPerfect 5.1 for Unix): **Home**, then **1** to **9**, goes to that document, and **Home**, **Shift-F3** lists them all. Shift-F3 always switches between the document you are in and the one you were in before. Documents with even numbers use the Doc 2 colour.

To see two at the same time, press **Ctrl-F3**, **1** Window and type the number of lines for the top window (for example 11). Each document then gets half of the screen. To go back to one full window, use Ctrl-F3, 1 again and type 0 (or a number as large as the screen). With the mouse, click into the other window to switch to it. (In the 6.2 interface Ctrl-F3, 1 opens the box Window: choose **L** Split Screen there.) Documents can also be shown in frames, all at once: see [Screen Views and Bars](Screen-Views-and-Bars#framed-windows-tile-and-cascade).

### Reveal Codes

**F11** or **Alt-F3** splits the screen: the lower part shows the text with all the hidden formatting codes. Press the key again to close it. See [Reveal Codes](Reveal-Codes).

### Other views of the document

The text screen shows every letter in the same size. Two other views show the real fonts: **Page Mode** (**Ctrl-F3**, **4**), where you write on the page as it will print, and **Graphics Mode** (**Ctrl-F3**, **5**), the real fonts without the paper. **Ctrl-F3**, **4** Text Mode brings the blue screen back. You can also add a Button Bar, a Ribbon, an Outline Bar, a Ruler and scroll bars for the mouse, and show the documents in frames. All of this comes from WordPerfect 6 and is described, with the keys of both interfaces, in [Screen Views and Bars](Screen-Views-and-Bars).

### Large, clear letters and zoom

The letters are large and clear, like the old full-screen DOS mode: 80 columns fill the window. You can make the window as large as you like or maximise it; the letters grow with it.

| Key | Effect |
|---|---|
| **Ctrl + Shift + minus** | Smaller letters. You see more of the line; the page gets margins and is centred. |
| **Ctrl + =** | Larger letters again. When they fill the window, the window gets larger. |
| **Ctrl + 0** | Back to normal (automatic size). |
| **Ctrl + mouse wheel** | The same as these keys, but the window keeps its size. |

(Plain **Ctrl + minus** is not a zoom key: it types a soft hyphen, as in 5.1.)

To choose a fixed screen size, go to **Shift-F1**, **2** Display, **5** Screen Size (*6.2 interface: **Shift-F1**, **2**, **S**, **6** Zoom, or **View**, **Zoom***). The choices are:

1. Automatic (large letters) — the standard;
2. Whole page — the screen grows with the window and shows the full width of the page;
3. Classic 80 columns;
4. Larger text (when the letters already fill the window, the window gets larger);
5. Smaller text;
6. Smallest text;
7. Keep proportions… (Yes: the window keeps its shape when you resize it with the mouse).

Each choice also has a letter: **A**, **W**, **C**, **L**, **S**, **T** (Smallest) and **K**.

Another font for the screen: see [Screen font](Setup#screen-font-shift-f1-2-2-3).

**Shift-F1**, **2**, **3** Text Screen Type (*6.2 interface: **Shift-F1**, **2**, **2**, **1** Screen Type*) chooses how many lines the classic screen has: 80x25, 80x43 or 80x50, and switches to the classic screen (choice 3 above) if another one was in use. (If you edit `settings.txt` by hand: `rows=43` only counts together with `screen_mode=classic`.) When you choose 43 or 50 lines, the window takes the shape of that screen, so the letters keep their natural proportions (they are not squeezed as on old graphics cards).

As in 5.1, a start-up switch sets a text screen of any size for one session: `/ss=rows,columns`, for example `bsw51 /ss=43,80` (on a Mac: `open -a "Blue Screen Writer 51" --args /ss=43,80`). Rows can be 25 to 200, columns 80 to 400.

To use the switch every time without typing it (for example on a Mac, where a program is not normally started with switches), put it in a text file called `startup.txt` in the settings folder (`%APPDATA%\Blue Screen Writer 51` on Windows, `~/.config/blue-screen-writer-51` on Linux, `~/Library/Application Support/Blue Screen Writer 51` on macOS), for example a single line `/ss=43,80`.

The easy way to get the file there: drag a file called `startup.txt` (or `settings.txt`) onto the program window. The program asks `1 Copy to the settings folder; 2 Open as text` and, if such a file is already there, `Replace …? No (Yes)`. Copied settings apply at once, `startup.txt` at the next start. **Shift-F1**, **6**, **8** opens the settings folder itself (*6.2 interface: **Shift-F1**, **5**, **S***).

When a document contains Chinese, Japanese or Korean text, the screen uses a few more columns so that whole lines stay visible.

### Colours

**Shift-F1**, **2** Display, **1** Colors/Fonts/Attributes chooses a colour set:

1. **Standard colours** — bright white text on blue, each attribute (bold, underline, italics, redline…) in its own colour, and Doc 2 in white on cyan;
2. **Classic blue** — the factory colours of WordPerfect 5.1 (light grey on blue);
3. **Black & White** — the whole screen in black and white, as on a monochrome display: not only the text but also the menus, the menu bar and its pull-down menus, the dialog boxes of the 6.2 interface, the button bar, ribbon, ruler and the other bars. The letter that chooses an item is bold, the chosen item or button is shown in reverse, the buttons of the 6.2 boxes stand in parentheses, and a choice that is not available has no bold letter. Pages in Page Mode and View Document keep their own colours (View Document has its own Black and White setting);
4. **Custom…** — your own colours. You choose a foreground and a background colour for each attribute, and you can change the 16 colours themselves (a darker blue, a lighter grey);
5. **Color Schemes…** — a list of named colour schemes (more built-in ones, and your own) to select, create, edit, delete or copy.

*6.2 interface: **Shift-F1**, **2**, **2**, **2** Color Schemes.* All of this is described in [Setup](Setup).

**Shift-F1**, **2**, **2** Screen Font Attributes (*6.2 interface: **Shift-F1**, **2**, **2**, **F***) decides whether bold, italics and underline are shown with real bold, slanted and underlined letters on top of the colours ("Real bold/italic/underline", the standard), or with colours only, as on a DOS screen. With real letters, **Shift-F1**, **2**, **D** Bold on Screen (*6.2 interface: **Shift-F1**, **2**, **2**, **B***) decides whether bold shows by its colour only (the standard, as on the DOS screen) or also in heavy letters.

## The keyboard

### Function keys

Every function key works as in WordPerfect 5.1, alone and together with **Shift**, **Ctrl** and **Alt**. The keyboard template (press **F1** twice) shows them all:

| Key | Ctrl | Shift | Alt | Alone |
|---|---|---|---|---|
| F1 | Shell | Setup | Thesaurus | Help * |
| F2 | Spell | Search backward | Replace | Search forward |
| F3 | Screen | Switch | Reveal Codes | Repeat * |
| F4 | Move | Indent both sides | Block | Indent |
| F5 | Text In/Out | Date/Outline | Mark Text | List Files |
| F6 | Tab Align | Center | Flush Right | Bold |
| F7 | Footnote | Print | Columns/Table | Exit |
| F8 | Font | Format | Style | Underline |
| F9 | Merge/Sort | Merge Codes | Graphics | End Field |
| F10 | Macro Define | Retrieve | Macro | Save |
| F11 | | | | Reveal Codes |
| F12 | | | | Block |

\* On the Alternate keyboard (the standard). See below. The template on the screen shows the original keyboard (F1 Cancel, F3 Help) and, under it, a line with the three keys of the Alternate keyboard.

The complete list of keys, including the cursor keys and the new keys, is in the [Keyboard Reference](Keyboard-Reference).

### The Alternate keyboard and the original keyboard

WordPerfect 5.1 came with two layouts, and many people used the "Alternate keyboard" (the ALTRNAT keyboard file). Blue Screen Writer 51 has both built in. **The Alternate keyboard is switched on when you first start the program.**

Only three keys differ:

| Key | Alternate keyboard (standard) | Original keyboard |
|---|---|---|
| **F1** | Help | Cancel / Undelete |
| **F3** | Repeat (the old Esc function) | Help |
| **Esc** | Cancel / Undelete | Repeat |

All other keys are the same on both.

**In this manual, keys are given for the Alternate keyboard.** If you use the original keyboard, read "F1" wherever this manual says "Esc (Cancel)", and "F3" wherever it says "F1 (Help)".

**To switch:** press **Shift-F1** (Setup), **3** (Environment), **9** (Alternate Keyboard), then **Y** for the Alternate keyboard or **N** for the original keyboard. The choice is kept for next time. *6.2 interface: **Shift-F1**, **3**, **K**.*

You can also load your own keyboard file (`.WPK`) in **Shift-F1**, **5** Keyboard Layout (*6.2 interface: **Shift-F1**, **4***). A loaded keyboard file decides all keys itself. See [Macros and Keyboard Layouts](Macros-and-Keyboard-Layouts).

### How menus work

Most function keys show a **menu line** at the bottom of the screen, for example Ctrl-F5:

```
1 DOS Text; 2 Password; 3 Save As; 4 Comment; 5 Spreadsheet; 6 Revisions; 7 Document Info; 8 Link/Bookmark: 0
```

- Press the **number**, or the **highlighted letter** (the "mnemonic"), to choose. As in 5.1, both are shown in bold (in the bold colour of your colour set), in the menu lines and in the full-screen menus, and so are the title of a menu, the present values, the name in front of a menu line, the answer **Enter** gives (the last `0`), and questions and prompts; the lists of values at the bottom of a Setup or Format screen have letters too.
- Press **Esc** (Cancel) to go back one step, or **0**, **Enter** or the **Space bar** to leave the menu.
- As in 5.1, any other key that is not a choice of the menu leaves it too, and does nothing else: the Space bar, a letter, an arrow key, and the function key that opened the menu (press **Ctrl-F4** again to leave the Move menu, **Alt-F9** again to leave Graphics). A menu that was opened from another menu goes back to that one where 5.1 does: Shift-F5, 4 Outline and 6 Define go back to the Shift-F5 menu, the screens of Alt-F8 Styles back to the list of styles, the screens of Shift-F8 Format back to Format. The search prompt works the same way: **F2** or **Shift-F2** pressed again while nothing is typed leaves it, and the cursor stays where it was.
- Where 5.1 gives such a key a task of its own, it keeps it: Space at the Para Num prompt (Shift-F5, 5) puts in an automatic paragraph number as Enter does; **Shift-F9** at the Field and Input prompts of Merge Codes puts the code in as Enter does, and Shift-F9 on the Merge Codes line opens the list of all merge codes (as 6 More); **Ctrl-F7** in a footnote or endnote puts the note's number in; **Alt-F9** on the Definition screen of a graphics box asks for another kind of box (Figure, Table Box, Text Box, User Box, Equation); at a prompt for a file name, Space before anything is typed leaves the prompt, and at *Input file to sort: (Screen)* it takes (Screen) as Enter does. At prompts where text is typed, Space is a space.
- Larger menus fill the whole screen (for example Shift-F8 Format). They work the same way: press the number or the letter in front of an item.
- To type a value (for example a margin), press its number, type the value and press **Enter**. **F7** (Exit) also accepts the value; a second F7 leaves all menus and returns to the document.
- With the mouse you can click a menu choice.

Measurements can be typed in any unit by adding a letter: `1"` or `1i` (inches), `2.5c` (centimetres), `72p` (points), `1200w` (1200ths of an inch). Without a letter, the unit chosen in Setup is used.

### Typing special characters and other languages

You can type with your normal Windows keyboard layout, including German, French, Russian, Arabic or any other layout you have installed in Windows. Switch layouts with **Windows key + Space**.

The classic **Compose** key also works: press **Ctrl-V** (or **Ctrl-2**), then two characters that make up the one you want:

| Type | Result | Type | Result |
|---|---|---|---|
| a " | ä | s s | ß |
| e ' | é | e \` | è |
| e ^ | ê | n ~ | ñ |
| c , | ç | a e | æ |
| o / | ø | a o | å |
| < < | « | > > | » |
| - - | – (en dash) | - = | — (em dash) |
| E = | € | L - | £ |
| c o | © | r o | ® |
| t m | ™ | s o | § |
| + - | ± | 1 2 | ½ |
| x * | × | : - | ÷ |
| . . | … | ^ o | ° |
| , , | „ | * . | • |

The two characters can be typed in either order. Capital letters work too (A " gives Ä).

You can also give a WordPerfect character set number: press **Ctrl-V**, type the set and the number separated by a comma (for example `1,23`) and press **Enter**.

For Chinese, Japanese and Korean, use the Windows input method (IME). See [Spelling, Thesaurus and Languages](Spelling-Thesaurus-and-Languages).

**A table of characters.** Press the Compose key a second time at `Key =` (**Ctrl-V**, **Ctrl-V**) to pick a character from a table of the WordPerfect character sets and of Unicode blocks. In the 6.2 interface Compose opens that box at once.

**Any Unicode character by its number.** At `Key =` type `U+` (or `U,`) and the number, then **Enter**: `U+1E62` or `U,1E62` gives Ṣ. See [Editing Basics](Editing-Basics#the-table-of-characters).

## The mouse (optional)

You never need the mouse. If you want it:

| Mouse action | Effect |
|---|---|
| **Click** in the text | Puts the cursor there. |
| **Drag** across text | Marks a Block. |
| **Double-click** a word | Marks that word as a Block. |
| **Mouse wheel** | Scrolls the text. |
| **Ctrl + mouse wheel** | Larger or smaller letters. |
| **Right mouse button** | Opens the pull-down menu bar. Inside a menu or prompt it works like Cancel. |
| **Ctrl + click** on a hyperlink | Opens the link (a plain click while Hypertext is Active is on). |
| Click in a menu | Chooses that item. |
| Click in a list (F5 List Files, Revisions, printers…) | Selects that line; a double-click opens it. |
| Click in the other window (split screen) | Switches to that document. |

The Block can be dragged to another place with the left button (Ctrl copies), and the right button can open a QuickMenu instead of the menu bar: see [Editing Basics](Editing-Basics#mouse).

## The pull-down menu bar

Press **Alt-=** (or click the right mouse button) to open the menu bar at the top of the screen, as in WordPerfect 5.1:

```
File Edit Search Layout Mark Tools Font Graphics Help        (Press F1 for Help)
```

- Press the highlighted letter, or move with the **arrow keys** and press **Enter**, to open a menu.
- Choose an item with its highlighted letter, or with the arrow keys and **Enter**, or click it.
- **Esc** (Cancel) goes back one level: from a sub-menu to its menu, from a menu to the bar, from the bar to the document, as in 5.1. **F7** (Exit) closes the bar and all its menus at once.
- Items shown in `[ ]` cannot be used at the moment (some need a Block, some need no Block). **Up** and **Down** pass over them, and a menu opens on its first item that can be used (also when you click it open), as in 5.1. The letter of such an item does nothing: the highlight stays where it was, as in 5.1.
- An item with an arrow (►) has a menu of its own. It appears beside the item as soon as the item is chosen; **Enter**, the item's letter or **Right** goes into it.

Every item does exactly the same as the matching function key, so the menu bar is a good way to find a feature whose key you have forgotten. The key is shown beside each item, in a column of its own.

The menu bar and its menus look as in 5.1: blue letters on grey in a line frame, the highlighted letters red, the chosen menu and item grey on red, lines between the groups of items, and on the right of the bar the key that opens Help (*(Press F1 for Help)*, or F3 with the keyboard where F3 is Help). The status line stays on the bottom line. The colours come from the colour set, as in 5.1 (Setup: Display, Menu Options): the text has the colour of **Shadow**, the highlighted letters that of **Redline**, the chosen item that of **Blocked** (see Setup: Colors). A colour set in which Shadow is the colour of the normal text shows the menus in reverse of the text instead, and the highlighted letters as *Menu Letter Display* says. Where a letter would get the colours of the chosen item (Reverse does this in some colour sets), its ground is the bright (or the dark) shade of that colour instead, so that letters never look like a chosen item. With Black & White the menus are black and white like the rest of the screen.

| Menu | Contains |
|---|---|
| **File** | New, Retrieve, Open as Copy, Save, Text In, Text Out, Password, Revisions, List Files, Template, Summary, Print, Setup (Mouse, Display, Environment, Initial Settings, Keyboard Layout, Location of Files, Button Bar), Go to Shell, Exit, Exit All Docs |
| **Edit** | Move (Cut), Copy, Paste, Append, Delete, Undelete, Undo, Redo, Block, Select (Sentence, Paragraph, Page), Comment, Convert Case, Switch Document, Window, Tile Windows, Cascade Windows, Window Frame (Frame, Minimize, Maximize, Move, Size), Reveal Codes |
| **Search** | Forward, Backward, Next, Previous, Replace, Extended, Go to |
| **Layout** | Line, Page, Document, Other, Columns, Tables, Math, Footnote, Endnote, Justify, Align, Styles |
| **Mark** | Index, Table of Contents, List, Cross-Reference, Table of Authorities, Define, Generate, Master Documents, Subdocument, Track Changes, Document Compare |
| **Tools** | Spell, Thesaurus, Grammar, Macro, Date Text, Date Code, Date Format, Outline (On, Off, Move, Copy and Delete Family, Edit Outline, Show Levels, Hide/Show Body Text, Hide Family, Show Family, Outline Bar), Paragraph Number, Define, Merge Codes, Merge, Sort, Line Draw |
| **Font** | Base Font, Normal, Appearance, Superscript, Subscript, Fine, Small, Large, Very Large, Extra Large, Print Color, Characters, Hidden Text, Drop Cap |
| **Graphics** | Figure, Table Box, Text Box, User Box, Equation, Line, Borders |
| **Help** | Help, Index, How Do I, Coaches, Tutorial, Macros, Template, System Information |

Items that cannot be chosen at the moment are shown in brackets and skipped by the arrow keys, as in 5.1. In the Edit menu, without a Block: Move (Cut), Copy, Append and Convert Case; with a Block on: Paste, Undelete, Switch Document and Window. **Delete** can be chosen either way: without a Block it deletes the character at the cursor, like the Del key.

The menu bar can stay visible all the time: **Shift-F1**, **2** Display, **4** Menu Options, **8** Menu Bar Remains Visible. This and the Alt key that opens the bar are described in [Screen Views and Bars](Screen-Views-and-Bars#the-menu-bar).

This is the menu bar of the 5.1 interface. With the 6.2 interface the bar is always shown and has the ten menus of WordPerfect 6.2 (File, Edit, View, Layout, Tools, Font, Table, Graphics, Window, Help); see [The 6.2 Interface](The-6.2-Interface).

## Help

Press **F1** (Help; F3 on the original keyboard).

- On the first Help screen, **press a letter** to see an alphabetical list of features that start with that letter, with the key and keystrokes for each one. If the list is long, press the same letter again for the next part.
- **Press any function key** (alone or with Shift, Ctrl or Alt) to read what that key does.
- **Press Help again** to see the function key template.
- **Enter** or the **Space bar** leaves Help.

*6.2 interface: Help is a box with a list of topics; see [The 6.2 Interface](The-6.2-Interface#help).*

The Help menu of the menu bar (**Alt-=**, Help) also has **How Do I**, a list of everyday tasks that presses the keys for you, and **Coaches**, lessons that take you through a task step by step in your own document. If you are new to these keys, start there. All three are described in [Help, How Do I and Coaches](Help-How-Do-I-and-Coaches).

## Shell: the Windows command prompt

**Ctrl-F1** (Shell) offers:

1. **Go to Shell** — opens a Windows command prompt in the current folder. Type `EXIT` there to close it.
2. **Save** (Clipboard) — puts the Block, or without a Block the whole document, on the clipboard of your system.
3. **Append** (Clipboard) — puts it behind what the clipboard holds.
4. **Retrieve** (Clipboard) — pastes the clipboard at the cursor.
5. **DOS Command** — runs one command and shows what it printed. Press any key to return to your document.

These are the numbers WordPerfect 5.1 shows when it runs under its Shell, so macros written for it press the right choice. (Up to version 2.0.11 the command was 2, and Save, Append and Retrieve were 3, 4 and 5: a macro recorded here that uses this menu needs the new numbers.) With the extras hidden the menu is that of 5.1 without the Shell: **1** Go to Shell and **2** DOS Command, and **5** is DOS Command there too. There is one clipboard, that of your system; documents are not mailed from here.

*6.2 interface: **Ctrl-F1**, **1** Go to Shell, **3** Save to Clipboard, **4** Append to Clipboard, **5** Retrieve Clipboard, **6** Shell Command.*
