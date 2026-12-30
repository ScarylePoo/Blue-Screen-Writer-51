# Setup (Shift-F1)

**Shift-F1** (Setup) holds the settings that stay in effect every time you start the program. They are saved at once in the file `settings.txt` in the settings folder (`%APPDATA%\Blue Screen Writer 51` on Windows, `~/.config/blue-screen-writer-51` on Linux, `~/Library/Application Support/Blue Screen Writer 51` on macOS).

The keys on this page are those of the 5.1 interface. Where the 6.2 interface differs, its keys are given as *6.2 interface: …*; the complete list is in [The 6.2 Interface](The-6.2-Interface).

This page shows the Setup menus of the 5.1 interface. The choices marked *From WordPerfect 6* are the extras: they have letters, not numbers, and item **X** of Display hides them. In the 6.2 interface Setup is a box with other numbers: **1** Mouse, **2** Display, **3** Environment, **4** Keyboard Layout, **5** Location of Files, **6** Color Printing Palette, **I** Initial Settings, **W** Windows: open .docx/.wpd… files, **O** Work Like (**L** is Location of Files, as in 6.2 and in the 5.1 interface). Every setting on this page is there too; each section below gives its 6.2 keys. The two settings that decide how the program presents itself, **I** Interface and **X** Extras, are explained in [Two Interfaces, One Program](Two-Interfaces-One-Program).

How the Setup screens work: press the number (or highlighted letter) of an item. For choices press the number shown at the bottom; for values type the value and press **Enter**. **Esc**, **Enter** or **0** go back one screen; **F7** returns to the document.

Yes/No items: in the 5.1 interface the bottom line shows the name of the item and its value now, as in WordPerfect 5.1: `Yes (No)` when it is Yes, `No (Yes)` when it is No. Press **Y** for Yes or **N** for No. **Enter** keeps the value shown first, so nothing changes. **Esc** also leaves the value as it was. In the 6.2 interface a small box with **Yes** and **No** opens; the button of the value now is marked. **Y** or **N** chooses, and **Enter** keeps the marked one.

```
Setup

     1 - Mouse
     2 - Display
     3 - Environment
     4 - Initial Settings
     5 - Keyboard Layout                         ALTRNAT (built in)
     6 - Location of Files
     7 - Windows: open .docx/.wpd… files         with Blue Screen Writer 51
     O - Work Like                               WordPerfect 5.1
```

## 1 Mouse

| Item | What it does |
|---|---|
| **3 Double Click Interval** | Two clicks on the same place within this time are a double click. In 100ths of a second, from 10 to 200. Standard: 45. |
| **1 Type and Port**, **5 Acceleration Factor**, **6 Left-Handed Mouse** | Information only. These belong to your system: set them there. |

*6.2 interface: **Shift-F1**, **1** Mouse, the box of 6.2: **1** Type, **2** Port (a drop-down), **3** Double-click Interval (a number with ▲▼: type it, or Up and Down; from 10 to 200), **4** Acceleration Factor, **5** [ ] Left-handed Mouse. All but 3 belong to your system and are shown dim. **OK** (Enter, F7) keeps the interval, **Cancel** (Esc) puts back the one the box opened with.* Kept in `settings.txt` as `double_click`. See [The Screen and Keyboard](The-Screen-and-Keyboard) for what the mouse does.

## 2 Display

| Item | Choices | Standard |
|---|---|---|
| **1 Colors/Fonts/Attributes** | 1 Standard colours (white on blue, each attribute in its own colour, Doc 2 white on cyan); 2 Classic blue (the factory colours of WordPerfect 5.1 and 6.2: light gray on blue, bold white, and each other attribute, size and position in its own pair of colours); 3 Black & White (the whole screen in black and white, menus, boxes and bars too; the letters that choose are bold, the chosen item reverse, the buttons of the 6.2 boxes in parentheses); 4 Custom… (your own colours, see below); 5 Color Schemes… (named colour sets, see below; *from WordPerfect 6*) | Standard colours |
| **2 Screen Font Attributes** | 1 Real bold/italic/underline (letters are drawn bold, slanted, underlined, on top of the colours); 2 Colours only (as on a DOS screen); 3 Screen Font… (the font of the text screen, see [Screen font](#screen-font-shift-f1-2-2-3) below; *not in 5.1 or 6.2*) | Real bold/italic/underline |
| **3 Text Screen Type** | 1 80x25; 2 80x43; 3 80x50 (number of lines). The menu shows it as, for example, `80x25 16 Color`. | 80x25 |
| **4 Menu Options** | See below | |
| **5 Screen Size** | 1 Automatic (large letters: 80 columns fill the window; documents with Chinese, Japanese or Korean get just enough extra columns for their lines); 2 Whole page; 3 Classic 80 columns; 4 Larger text; 5 Smaller text; 6 Smallest text (letters 8 pixels high, the smallest the screen draws, as small as they get when the window is made small with the mouse). Larger and Smaller start from the letters as they are on the screen. When 80 columns and 25 lines already fill the window, Larger makes the window larger, and the program opens with that window from then on (`window_text`, until Automatic is chosen). A message says so when there is no room (a maximized window, the edge of the monitor). With the start-up switch `/ss=rows,columns` the lines and columns stay and the window gets larger or smaller; choices 1 to 3 leave the `/ss` screen until the next start. 7 Keep proportions… (Yes / No, at first No): the window keeps its shape when you drag its frame, so the letters get larger or smaller without empty stripes or stretched lines. On Windows and macOS the frame follows while you drag (macOS: written without a Mac at hand, not tried there yet); the window does not grow beyond the edge of the monitor; on Linux the window is put right a moment after you let go. Kept as `keep_proportions`. The letters of the seven choices are A, W, C, L, S, T and K. *Not in 5.1 or 6.2.* | Automatic (large letters) |
| **6 Reveal Codes Window Size** | Number of lines of the Reveal Codes part (1–20), for a 25-line screen | 10 |
| **7 Filename on the Status Line** | Yes / No | Yes |
| **8 Comments Display** | Yes / No: show document comments and subdocument codes in boxes on the screen | Yes |
| **A Window at Start** | 1 Normal; 2 Maximized; 3 Full Screen (the whole screen, without a title bar). The window changes at once and starts that way from then on. With Classic 80 columns the text screen keeps the shape of its letters and stands in the middle of a wider window. *Not in 5.1 or 6.2.* | Normal |
| **D Bold on Screen** | 1 Colour only: bold text has the letters of normal text and shows only by its colour (brighter, or the colour chosen for Bold), as on the DOS screen; 2 Colour and heavy letters: also in the heavy letters of a bold font. Counts with 2 Screen Font Attributes set to Real bold/italic/underline. It is the same for the document, the menus, the letters that choose in the boxes and the titles. With your own colours where Bold has the colour of normal text, and on the Black & White screen in a reverse (black on white) bar, bold keeps the heavy letters, or it could not be seen. Page Mode, View Document and printing are not affected. Kept as `bold_heavy`. *Not in 5.1 or 6.2.* | Colour only |
| **B Button Bar** | Yes: a row of buttons for the mouse under the menu bar. *From WordPerfect 6.* See [Screen Views and Bars](Screen-Views-and-Bars). | No |
| **H Horizontal Scroll Bar** | Yes: a scroll bar on the row above the status line shows which part of the width of the page is on the screen; a click or a drag on it moves the view. *From WordPerfect 6.* | No |
| **I Interface** | 1 5.1 menus; 2 6.2 dialog boxes. With 2, the menus appear as boxes over the document, laid out and numbered as in WordPerfect 6.2, and the menu bar with the ten menus of 6.2 is always shown. The function keys stay the same. To come back, press the same keys: Shift-F1, 2, I, 1. See [For WordPerfect 6 Users](For-WordPerfect-6-Users) and [The 6.2 Interface](The-6.2-Interface). | 5.1 menus |
| **G Window Margin** (before version 2.0.11: M, now 4 Menu Options alone) | 1 None; 2 Small; 3 Medium; 4 Large: room between the text and the edge of the window, in the colour of the text screen, so the menu title on the top line and the menu on the bottom line do not touch the window frame. The margin grows with the letters (zoom, screen size, the scaling of Windows). Classic 80 columns stays 80x25; with Automatic the letters get a little smaller; with a fixed zoom the screen may have a column or a line fewer. *Not in 5.1 or 6.2.* | Small |
| **N Ribbon** | Yes: a row under the menu bar shows the justification, font and size at the cursor, and Styles and Columns. A click on a field opens the menu that sets it. *From WordPerfect 6.* | No |
| **O Outline Bar** | Yes: a row of buttons for outline editing under the other bars (see [Styles and Outlines](Styles-and-Outlines)). *From WordPerfect 6.* | No |
| **R Hard Return and Space Display Characters** | Opens a small menu with **H** Hard Return Character and **S** Space Character. Hard return: type one character, for example `¶` (Ctrl-V composes one; with the Ctrl-letter keys of 6.2 it is Ctrl-W). It is shown on the edit screen wherever a hard return ends a line. It is not printed. Empty: nothing is shown. Space: one character, for example `·`, shown in place of every space on the edit screen. Neither is printed. | Empty |
| **P Button Bar Setup** (before version 2.0.11: T, now 3 Text Screen Type alone) | 1 Edit the bar in use; 2 Select, make, delete or rename a bar; 3 Options: where the bar stands (top, bottom, left or right side). *From WordPerfect 6.* See [Screen Views and Bars](Screen-Views-and-Bars#button-bar). | Standard, top |
| **U Ruler on Top** | Yes: the tab ruler (tab stops and margins, as in Reveal Codes) stays in the first line of the document window. *From WordPerfect 6.* | No |
| **V Vertical Scroll Bar** | Yes: a scroll bar in the last column shows where the cursor is in the document; a click on it goes there. *From WordPerfect 6.* | No |
| **W Framed Window** | Yes: the current document is shown in a frame that can be moved and sized; No: it fills the screen. Not kept in `settings.txt`. *From WordPerfect 6.* See [Screen Views and Bars](Screen-Views-and-Bars). | No |
| **X WordPerfect 6 Extras** | 1 Shown: the 5.1 menus carry extra choices on letters for the features that come from WordPerfect 6 (for example W Watermarks and E Envelope on Format: Page). 2 Hidden: these choices are left out, and the 5.1 menus look as in 5.1. Hidden also takes U, B, P, N, V, H, W, O, G and A out of this menu, 5 Color Schemes out of 1 Colors, G, D, L, R and O out of Environment, F Initial Font out of Initial Settings, and T, G and the Shared Library Filename out of Location of Files. Bars that are on stay on. The features are still there through the 6.2 interface, through the menu bar, and through keys of their own such as Shift with the cursor keys or Ctrl-Q. See [Two Interfaces, One Program](Two-Interfaces-One-Program). | Shown |

The items stand in this order on the screen. Kept in `settings.txt`: `ruler`, `button_bar`, `ribbon`, `scroll_bar` (vertical), `hscroll_bar`, `outline_bar`, `filename_on_status`, `comments_display` (each `yes` or `no`), `reveal_rows`, `show_extras=yes` or `no`, `interface=51` or `62`, `window_margin` (pixels for letters 18 pixels high: None 0, Small 4, Medium 8, Large 14; any number up to 40; 0 is the look of earlier versions), `window_start=normal`, `maximized` or `full`. The zoom of the text screen (Ctrl + =, Ctrl + Shift + minus, Ctrl + 0, or Screen Size) is kept as `zoom_px`, the height of a line in pixels (0 = automatic) with `screen_mode=fit`; the number of lines then follows from the height of the window. `rows` (Text Screen Type) only counts with `screen_mode=classic`.

*6.2 interface:* **Shift-F1**, **2** Display is a smaller box: **1** Graphics Mode Screen Type/Colors (dim: nothing to set), **2** Text Mode Screen Type/Colors, **3** Screen Setup, **4** Zoom (Screen Size), **5** Interface, **6** Window at Start. The other settings sit one or two boxes deeper:

| 6.2 keys | Holds |
|---|---|
| **2** Text Mode Screen Type/Colors | **1** Screen Type, **2** Color Schemes, **3** Screen Font, **F** Screen Font Attributes, **B** Bold on Screen |
| **3** Screen Setup, **1** Screen Options | **1** Pull-Down Menus, **2** Alt Key Activates Menus, **4** Ribbon, **5** Outline Bar, **7** Button Bar, **8** Select Button Bar, **9** Button Bar Options |
| **3**, **2** Display Characters | **H** Hard Return Character, **S** Space Character |
| **3**, **4** Window Options | **1** Framed Window, **3** Hor. Scroll Bar, **5** Vert. Scroll Bar, **6** Ruler, **7** Display Comments, **8** Status Line: Filename, Font or Nothing, as in 6.2 (Font shows the font in force at the cursor, for example `Courier New 12pt`; kept as `status_font`. Filename, the default, shows the font too as long as the document has no name, as 6.2 does. The 5.1 interface keeps its own Filename on the Status Line.) |
| **3**, **5** and **3**, **6** | Reveal Codes: **2** Window Percentage, the part of the screen the Reveal Codes window takes, as 6.2 gives it (`40` = the 10 lines of 5.1 on a screen of 25; typed in place, Up and Down change it by one; as in 6.2 from 5 to 95, less is taken as 5 and more as 95; kept as typed (`reveal_pct`) and in lines of a 25-line screen for 5.1's setting (`reveal_rows`), which, set in the 5.1 interface, takes over again); Zoom (the Screen Size of 5.1, also **4** in Display) |
| **7** | Window Margin (not in 6.2) |
| **6** | Window at Start (not in 6.2) |
| **5** Interface | as in 5.1 |

The numbers are those of 6.2 where 6.2 has the item; a number 6.2 gives to something this program does not have stays free. Screen Setup is also in the Screen box: **Ctrl-F3**, then **Shift-F1** (or **S**), as in 6.2.

**X** WordPerfect 6 Extras is not in the 6.2 box: it changes only the 5.1 menus. The bars are also on the **View** menu.

The zoom keys (**Ctrl + =**, **Ctrl + Shift + minus**, **Ctrl + 0**, Ctrl + mouse wheel) also change the screen size, and the result is kept.

### Custom colours (Shift-F1, 2, 1, 4)

**4 Custom…** selects your own colour set and opens the **Setup: Colors** screen. The first time, the set is a copy of the colours you were using.

The top line shows the 16 colours with the letters **A** to **P**. Below it there is one line for each attribute: Normal, Blocked, Underline, Strikeout, Bold and so on, then Bold & Underline, Other Combinations, and the two colours of Reveal Codes. Each line has a **Foreground** colour (the letters), a **Background** colour and a **Sample**.

| Key | What it does |
|---|---|
| **Arrow keys** | Move the cursor. Left and Right change between Foreground and Background. |
| **A** to **P** | Sets that colour at the cursor. You see the change at once. |
| **1 RGB of a Color** | Changes one of the 16 colours itself, for example to a darker blue. Type the letter of the colour, press Enter, then type the new value as `#RRGGBB` (for example `#000080`) and press Enter. To get the original colour back, delete the value (Home, Ctrl-End) and press Enter. |
| **2 Reset** | Makes the custom set a copy of Standard colours, Classic blue or Black & White again, with the original 16 colours. |
| **F7** | Back to the document. **Esc** or **Enter** goes back to the Display menu. |

You can also click a place with the mouse, and click a letter in the top line.

Every change is saved at once. The custom set is used in all documents; Doc 2 has no colour of its own. If you choose another set later, your custom set is kept, and **4 Custom…** brings it back.

The colours are kept in `settings.txt` in the settings folder (**Shift-F1**, **6**, **8** opens it). To use the same colours on another computer, copy that file there, or copy only these lines:

- `colors=custom`
- `color_normal=15,1`, `color_bold=11,1` and so on: foreground and background as numbers 0 to 15 (A = 0, B = 1 … P = 15). A line that is missing takes the standard colour.
- `palette_1=#000080`: your own value for one of the 16 colours (here colour 1, the blue). Only colours you changed have a line.
- `box_text=0,7`, `box_letters=4,7`, `box_selected=15,4`, `box_buttons=7,1`, `box_shadow=8,0`: the colours of the dialog boxes of the 6.2 interface (set in the 6.2 interface, see Color schemes below).

*6.2 interface:* there is no Custom item; choose **[Custom]** in the Color Schemes box (**Shift-F1**, **2**, **2**, **2**) and press **3** Edit.

### Screen font (Shift-F1, 2, 2, 3)

*Not in 5.1 or 6.2.* In the 6.2 interface: **Shift-F1**, **2** Display, **2** Text Mode Screen Type/Colors, **3** Screen Font.

The text screen uses the built-in DejaVu Sans Mono. (Japanese and Korean fonts such as MS Gothic draw the sign of the yen or the won in the place of the backslash; the backslash then comes from the built-in font, so that `C:\` stays `C:\`.) The list shows the monospaced fonts installed on your system (Consolas, Courier New, Menlo …), with a `*` at the one in use.

| Key | What it does |
|---|---|
| **1** Select | Uses the highlighted font at once, for the document, the menus and the boxes. Enter and a double-click do the same. The first entry is the built-in font. |
| **2** Font File | Asks for the name of a font file (`.ttf`, `.otf`, `.ttc`) that is not installed. A name without a folder is looked for in the current directory; the whole path is kept. |
| **N** Name Search | Finds a font by its first letters. |

A font whose letters differ in width is refused. Characters the font does not have come from the built-in one, and lines and boxes are drawn by the program, so they join in every font. If the font is gone at a later start, the program says so and uses the built-in font. Page Mode, View Document and printing are not affected: they show the fonts of the document. Kept as `screen_font` (the name of the font, or the font file; empty = built in).

### Color schemes (Shift-F1, 2, 1, 5)

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F1**, **2** Display, **1** Colors/Fonts/Attributes, **5** Color Schemes |
| 6.2 | **Shift-F1**, **2** Display, **2** Text Mode Screen Type/Colors, **2** Color Schemes |

A colour scheme is a colour set with a name. You would use one to switch quickly between, say, a light screen by day and the classic blue at night. The list has the built-in schemes (in brackets in the 6.2 box): Standard colours, Classic blue and Black & White (the three of this menu), **Light** (black on white), **High Contrast** (white and yellow on black) and **Amber** (an amber screen of the old days); then **Custom**, your custom set above; then the schemes you made. `*` marks the scheme in use.

| Key | What it does |
|---|---|
| **1** Select | Uses the highlighted scheme. Enter and a double-click do the same. |
| **2** Create | Asks for a name and makes a new scheme, a copy of the one in use, and opens it for editing. |
| **3** Edit | Opens the highlighted scheme for editing. A built-in scheme is copied first, under a name you type. |
| **4** Delete | Deletes one of your schemes. |
| **5** Copy | Copies the highlighted scheme under a new name. |
| **N** Name Search | Finds a scheme by its first letters. |

In the 5.1 interface, editing a scheme opens the **Setup: Colors** screen above. In the 6.2 interface it opens the **Edit Text Screen Colors** box:

| Key | What it does |
|---|---|
| **1** Text Attributes | The list shows the attributes of the text (Normal, Blocked, Underline …) and the two colours of Reveal Codes. |
| **2** Menus & Dialogs | The list shows the parts of the dialog boxes: Dialog Text, Titles & Letters, Selected Button, Other Buttons, Shadow. A sample box shows the result. |
| **4** Color… | Opens a grid of foreground and background colours for the highlighted item. |
| **R** RGB of a Color…, **T** Reset… | As **1** and **2** of Setup: Colors. |
| **N** Name Search | Finds an item in the list. |

A scheme of your own is a file `<name>.txt` in the folder `schemes` of the settings folder, with the same lines as above. The scheme in use is kept in `settings.txt` as `colors=scheme:<name>` (the built-in ones as `colors=light`, `contrast` and `amber`). Copy the file to another computer to take the scheme with you.

### Menu Options (Shift-F1, 2, 4)

These are the options of the menus and the menu bar of the 5.1 interface. They are set in the 5.1 interface; the 6.2 interface has its own in Screen Setup.

| Item | Choices | Standard |
|---|---|---|
| **1 Menu Letter Display** | How the highlighted letters in menus are shown: 1 Bold, 2 Underline, 3 Reverse, 4 Normal. In the 5.1 interface it counts for the letters of every menu, full-screen menus and Yes/No questions too; the numbers, titles and values stay bold, as in 5.1 | Bold |
| **7 Menu Bar Separator Line** | Yes / No: a line below the menu bar when it stays visible | No |
| **4 Alt Key Selects Pull-Down Menu** | Yes: pressing the Alt key alone and letting it go opens the menu bar, and again closes it (Alt with another key, AltGr or Alt-Tab does not) | No |
| **8 Menu Bar Remains Visible** | Yes / No: the pull-down menu bar (File, Edit, Search, Layout, Mark, Tools, Font, Graphics, Help) stays at the top of the screen | No |

The items stand in this order on the screen, as in WordPerfect 5.1. **Alt-=** or the right mouse button shows the menu bar at any time (the right button only while Work Like row R is set to 5.1, see [Work Like](#o-work-like)).

In the 6.2 interface the menu bar stays on the top row unless **Shift-F1**, **2**, **S**, **1**, **1** Pull-Down Menus is set to No (also **View**, **Pull-Down Menus**). **2** Alt Key Activates Menus in the same box is the same setting as **4** above.

## 3 Environment

| Item | What it does |
|---|---|
| **1 Backup Options** | See below. |
| **2 Beep Options** | Three Yes/No choices: **1** Beep on Error (an `ERROR:` message; standard No), **2** Beep on Hyphenation (when the program asks where to hyphenate; standard Yes), **3** Beep on Search Failure (`* Not found *`; standard No). The beep is the standard sound of Windows. On other systems the program stays silent. |
| **3 Cursor Speed** | How far a held key goes. Your system sends the repeats of a held key; the program cannot make them come faster. It can count each repeat more than once: 1 Normal, 2, 3 or 4 steps for each repeat. This holds for the cursor keys, PgUp, PgDn, Del and Backspace in the document, not in menus. Standard: Normal. |
| **7 Prompt for Hyphenation** | When automatic hyphenation is on: 1 Never ask (hyphenate automatically), 2 When Required (ask only in some cases, when the program cannot decide by itself; the standard), 3 Always ask. |
| **8 Units of Measure** | See below. |
| **9 Alternate Keyboard** | Yes: F1 = Help, Esc = Cancel, F3 = Repeat (the standard; in the 6.2 interface F3 = Switch To and Ctrl-R = Repeat, as on the keyboard of 6.2). No: the original keyboard, F1 = Cancel, F3 = Help, Esc = Repeat. Has no effect while a .WPK keyboard file of 5.1 is selected; under a keyboard file of 6.2 it decides the keys the file leaves alone. |
| **D Delimited Text Options** | *From WordPerfect 6.* See below. |
| **F Default Save Format** | The format of a document saved without an extension: 1 Word (.docx), 2 WordPerfect 5.1 (.wp5), 3 WordPerfect 6 (.wpd), 4 OpenDocument (.odt), 5 RTF, 6 Text, 7 Markdown. See [Files and Formats](Files-and-Formats). Standard: Word. |
| **G Language** | *From WordPerfect 6.* The language of text that has no Language code: the Speller, the Thesaurus and hyphenation use it. It is the same choice as the language in the Speller. A Language code in a document (Shift-F8, 4, 4) still wins. A new installation starts with the language of your system if its dictionary is installed (German on a German system), else with US English. |
| **L Leave Block On After Formatting** | *From WordPerfect 6.* No (as in 5.1): Block goes off after you format the blocked text. Yes (as in WordPerfect 6.2): Block stays on, so you can give the same text a second attribute, for example Bold and then Small Caps. The next cursor movement turns Block off. |
| **N Check for a New Version at Start** | Yes / No: the answer you gave at the first start; No until you say Yes. See [Checking for a new version](#checking-for-a-new-version) below. *Not in 5.1 or 6.2.* Kept as `check_version`. |
| **O Formula Order in Tables** | *From WordPerfect 6.* 1 Left to right (5.1): 1+2*2 = 6; 2 Multiplication first (6.x): 1+2*2 = 5. The same setting as row **F** of [Work Like](#o-work-like), where it is explained. |
| **R Typing Replaces Blocked Text** | *From WordPerfect 6.* No (as in 5.1): a character typed with Block on extends the block to that character. Yes (as in 6.2): what you type replaces the blocked text. The replaced text can be brought back with Undelete or Ctrl-Z. |
| **S Start Screen** | The seconds the start screen stays (the name of the program, its version and its address): 0 to 30, at first 2; 0 shows none. A click or any key ends it at once, and what you type is not lost (**Enter**, **Space** and **Esc** only end it). With a start macro there is none. See [Starting the program](Installation-and-Starting#starting-the-program). *Not in 5.1 or 6.2 as a setting.* Kept as `start_screen`. |
| **T Typing Aids** | Smart quotes, spell check as you type, autocorrect. See below. |

The items stand on the screen with the numbers first, then the letters by the alphabet. G, D, L, R and O are extras from WordPerfect 6 and are hidden with them (Display, X).

*6.2 interface:* **Shift-F1**, **3** Environment is the box of 6.2: items 1 to 5 open boxes, 6 and 7 are drop-down lists, and the letters are check boxes. The program's own settings that 6.2 does not have are in **X** Extras of This Program.

| 5.1 | 6.2 | | 5.1 | 6.2 |
|---|---|---|---|---|
| 1 Backup Options | **1** | | L Leave Block On After Formatting | **V** [ ] Leave Block On After Block Operation |
| 2 Beep Options | **2** | | R Typing Replaces Blocked Text | **Y** [ ] |
| 8 Units of Measure | **3** | | 9 Alternate Keyboard | **K** [ ] WP 5.1 Keyboard (F1 = Cancel): checked = the original keyboard |
| G Language | **4** (a drop-down) | | (not in 5.1) | **T** [ ] Auto Code Placement |
| D Delimited Text Options | **5** | | T Typing Aids | **X**, **1** |
| 3 Cursor Speed | **6** (a drop-down) | | F Default Save Format | **X**, **2** |
| 7 Prompt for Hyphenation | **7** (a drop-down) | | O Formula Order in Tables | **X**, **3** |
| S Start Screen | **X**, **4** | | N Check for a New Version at Start | **X**, **5** |

A drop-down opens in place: the arrow keys or the first letter move, **Enter** chooses, **Esc** closes it. **Tab** and the arrow keys move between the items and the buttons; **Enter** or **Space** works the one marked, a click works too. **A** Allow Undo, **F** Format Document for Default Printer on Open, **W** WP 5.1 Cursor Movement and **O** Allow Duplicate Codes are in the box as in 6.2 but dim: the program always undoes, has no printer to format for, and keeps one way of moving the cursor and of placing codes. **OK** (Enter, F7) keeps what you changed, **Cancel** (Esc) puts every setting of the box back as it was when the box opened.

### Checking for a new version

The first time the program starts, it asks `Show notices of new versions?`. The answer is No unless you choose Yes (**Enter**, **Esc**, **F1** and **F7** are No too), it is kept, and the question does not come again. **Check for a New Version at Start** shows the answer and changes it whenever you like. (If the settings folder cannot be written, the program does not ask, and shows no notices.)

Without a Yes the program never asks the network for anything about versions. With Yes, the program asks once a day at most, when it starts, the public releases page of the project on GitHub which version is the latest (the address is `https://api.github.com/repos/ScarylePoo/Blue-Screen-Writer-51/releases/latest`). Nothing about you, your computer, your documents or the version you use is sent; as with every web page you open, GitHub sees the internet address the question comes from. The program does not wait for the answer, downloads nothing and installs nothing, and says nothing when there is no connection. It uses the `curl` of your system (part of Windows 10 and later, macOS and most Linux systems); without it nothing happens.

When a newer version is out, the status line of an empty document without a name says so at the left: `Version … is available (click here)`. A click opens the releases page in your browser. The line goes as soon as you type, open a menu or open a document. The same is said in Help, in System Information. The day of the last question and the version found are kept in `version_check.txt` in the settings folder.

**T** Auto Code Placement (Yes or No) is the same setting as row **A** of [Work Like](#o-work-like), where it is explained.

### Delimited Text Options (Shift-F1, 3, D)

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F1**, **3** Environment, **D** Delimited Text Options |
| 6.2 | **Shift-F1**, **3** Environment, **5** Delimited Text Options |

A delimited text file holds one record after the other, with a sign between the fields: a CSV file is one. The program reads such files as merge data files and when you import or link a spreadsheet.

| Item | What it is | Standard |
|---|---|---|
| **1 Field Delimiter** | What stands between two fields. | Found in the file: a tab if the first line has one, else `;` or `,`, whichever is more frequent |
| **2 Record Delimiter** | What ends a record. | The line end |
| **3 Field Encapsulate Character** | The sign around a field that may itself hold a delimiter. Doubled inside the field it stands for itself. Empty: none. | `"` |
| **4 Strip Characters** | Characters that are removed from the data. | None |
| **5 Standard Values** | Asks `Standard Values No (Yes)`; **Y** puts all four back. | |

Type `[TAB]`, `[CR]`, `[LF]` or `[FF]` for a tab, a carriage return, a line feed or a form feed. A delimiter may be several characters long. Kept in `settings.txt` as `delim_field`, `delim_record`, `delim_quote`, `delim_strip`.

### Backup Options (Shift-F1, 3, 1)

*6.2 interface: **Shift-F1**, **3**, **1** opens the Backup box with other keys: **1** Timed Document Backup, **2** Minutes Between Backups, **3** Back Up Original Document (.BK!), **A** Autosave Word Documents, **D** Backup Directory.*

| Item | What it does | Standard |
|---|---|---|
| **1 Timed Document Backup** | Yes/No, and **Minutes Between Backups**. Changed documents are copied to the backup folder as `BSW51.BK1.docx` and `BSW51.BK2.docx`. | Yes, 10 minutes |
| **4 Autosave Word Documents (min.)** | Minutes between automatic saves of named .docx documents to their own file (0 = off). | 5 |
| **2 Original Document Backup (.BK!)** | Yes: before a document is saved over an existing file, the old file is kept as *name*`.bk!`. | Yes |
| **3 Backup Directory** | The folder for timed backups. Empty = `%APPDATA%\Blue Screen Writer 51\Backup`. | |

The crash recovery copy (every 30 seconds) and the revision history are always on and have no settings. See [Safety: Undo, Recovery and Revisions](Safety-Undo-Recovery-and-Revisions).

### Typing Aids (Shift-F1, 3, T)

*6.2 interface: **Shift-F1**, **3**, **X**, **1**.*

| Item | What it does | Standard |
|---|---|---|
| **1 Smart Quotes** | Typing `"` and `'` gives the typographic quotes of the language. `Double only`, `Single only` or other marks shown here come from QuickCorrect of the 6.2 interface or a macro; **Y** or **N** sets both kinds and the marks of the language again. | Yes |
| **2 Quote Style Language** | 1 Auto (spelling language): the quotes of the language set in Environment, **G** Language; or always 2 Deutsch „…“, 3 Français « … », 4 Italiano «…», 5 Español «…», 6 Russian «…», 7 US English “…”, 8 UK English “…”. A [Lang] code in the text always wins. | Auto, shown as `Same as spelling language` |
| **3 Spell Check As You Type** | Red underline for misspelled words. | Yes |
| **4 Autocorrect Typing Errors** | Corrects common typing errors when you finish a word. | Yes |
| **5 Add to Autocorrect List** | Add your own correction: `Wrong word:`, then `Replace with:`. The screen shows how many entries your list has and where the file is. | |

See [Spelling, Thesaurus and Languages](Spelling-Thesaurus-and-Languages).

### Units of Measure (Shift-F1, 3, 8)

*6.2 interface: **Shift-F1**, **3**, **3**.*

| Item | What it does |
|---|---|
| **1 Display and Entry of Numbers for Margins, Tabs, etc.** | The unit used in menus and when you type a number without a unit. |
| **2 Status Line Display** | The unit of *Ln* and *Pos* on the status line. |

Choices: 1 `"` inches (the standard), 2 `c` centimetres, 3 `p` points, 4 `w` 1200ths of an inch, 5 `u` 4.2 units (lines and columns, as WordPerfect 4.2 counted them).

Whatever the setting, you can always type a value with its own unit, for example `2.5c` or `1"`.

## 4 Initial Settings

*6.2 interface: **Shift-F1**, **I**, with the same numbers and letters.*

| Item | What it does | Standard |
|---|---|---|
| **2 Date Format** | The pattern for Shift-F5 Date (Shift-F5, 3 shows a full screen that explains the characters). The bottom line explains the numbers: 1 Day, 2 Month, 3 Month name, 4 Year, 5 Year (2 digits), 6 Weekday, 7 Hour (24), 8 Hour (12), 9 Minute, 0 am/pm. See [Formatting](Formatting). | `3 1, 4` |
| **3 Date Language** | 1 English or 2 Deutsch month and day names. | English |
| **5 Initial Codes** | Opens an editing screen (with Reveal Codes) for codes that every **new** document starts with, for example your usual margins, font, justification or footnote options (**Ctrl-F7**, **1**, **4**). Press F7 when done: you are back in *Setup: Initial Settings*. These codes are no part of the document on the screen: editing them does not mark it as changed. | none |
| **6 Repeat Value** | How many times F3 (Repeat) repeats a key when you do not type a number. | 8 |
| **F Initial Font (all new documents)** | The font and size every new document starts with. A document you have started and the files you open keep their own font. Also in Font Setup ([Formatting](Formatting#font-setup)). *From WordPerfect 6.* | Courier New 12 pt |

Initial codes of an individual document are set in **Shift-F8**, **3**, **2** (*6.2 interface: **Shift-F8**, **4**, **1** Document Initial Codes; **4**, **2** Initial Codes Setup there is item 5 above*).

## 5 Keyboard Layout

*6.2 interface: **Shift-F1**, **4**.*

Opens the list of `.WPK` keyboard files: select, create, edit or map keyboards, or go back to the built-in Alternate or Original keyboard. The two interfaces number the choices differently: in 5.1 **1** Select, **2** Delete, **3** Rename, **4** Create, **5** Copy, **6** Original, **7** Edit, **8** Map, **A** Alternate (built in), **N** Name search; in 6.2 **1** Select, **2** Create, **3** Edit, **4** Delete, **5** Copy, **6** Rename, **7** Map, **O** Original, **A** Alternate (built in), **N** Name Search. See [Macros and Keyboard Layouts](Macros-and-Keyboard-Layouts).

## 6 Location of Files

*6.2 interface: **Shift-F1**, **5** Location of Files, with the numbers of 6.2: **1** Backup Files, **2** Macros/Keyboards/Button Bar... (a box with the Personal and the Shared Path), **3** Writing Tools... (the Grammar Checker), **4** Printer Files (dim), **5** Style Files... (the Directory and the Library Filenames), **6** Graphics Files (dim), **7** Documents, **8** Spreadsheet Files (dim), **9** QuickFinder Files... (the Personal and the Shared path of the QuickFinder indexes, see [QuickFinder, QuickList and Templates](QuickFinder-QuickList-and-Templates)), **T** Template Files, **R** WP.DRS File and *.WFW Files (dim), **F** Graphics Fonts Data Files (dim), and **S** Settings Folder (opens it). **OK** keeps what you changed, **Cancel** puts it back. **F8** Directory Tree and **F6** QuickList pick the directory instead of typing it, here and in the boxes one level down.*

*Typing a path (both interfaces): the path as it is shown is replaced by the first key you type (in 6.2 Backspace empties it); **End**, **Home** or an arrow key first keeps it, and you type or delete inside it (**Del** too), for example **End** and `\Letters` for a sub-folder. A path may be relative (to the current folder), start with `~` (your home folder), end in a separator, contain spaces or stand in quotation marks. A folder that is not there: in the 6.2 interface the program asks **Create Directory …?** and makes it (as 6.2 does); in the 5.1 interface the message line says it is not found and the old path stays.*

A path too long for the screen loses its middle, for example `C:\…\Letters\Outgoing`. Its end, the folder or file name, stays visible.

| Item | What it is | Standard (when empty) |
|---|---|---|
| **1 Backup Files** | Folder for timed backups (the same as Backup Directory above). | `%APPDATA%\Blue Screen Writer 51\Backup` |
| **2 Keyboard/Macro Files** | Folder for `.WPM` macros and `.WPK` keyboards. | The `WPM` folder next to the program, then the program folder and the `WPM` folder of the settings folder. New files go to the first `WPM` folder, or to that of the settings folder when there is none next to the program. |
| **5 Style Files**, **Library Filename** and **Shared Library Filename** | Folder for style files, the personal style library used by Alt-F8, and the shared style library (*from WordPerfect 6*; shown with the extras on and in the 6.2 interface). A name without a folder is looked for in the style folder. The Style List of 6.2 sets both libraries too (**6** Options, **1**). See [Styles and Outlines](Styles-and-Outlines#styles-of-wordperfect-6). | Personal library: `STYLE\LIBRARY.STY` next to the program, if it exists. The shared library has no default: it must be named here before the Style List can show it |
| **7 Documents (home directory)** | Your home directory: the program starts in it, and **F5 always suggests it**, even after you looked at other folders. In F5, typing **=** changes it. | None: F5 suggests the current folder, starting with the folder the program was started from |
| **T Template Files** | *From WordPerfect 6.* Folder of your templates (menu bar, File, Template). See [QuickFinder, QuickList and Templates](QuickFinder-QuickList-and-Templates). | The folder `Templates` in the settings folder |
| **G Grammar Checker (LanguageTool)** and **Port** | *From WordPerfect 6 (there: Grammatik).* The folder where you unpacked the free program LanguageTool, and the port it answers on on this computer. Needed only for Ctrl-F2, G. See [Spelling, Thesaurus and Languages](Spelling-Thesaurus-and-Languages). | Empty; port 8081 |
| **8 Settings Folder (open it)** | Not a setting: shows where the program keeps `settings.txt`, `startup.txt`, revisions and recovery copies (on a Mac also your macros, in `WPM`), and pressing **8** opens that folder in Explorer, Finder or the file manager. | — |

A folder that does not exist is refused with `ERROR: Directory not found` and the name of the folder.

## 7 Windows: open .docx/.wpd… files

*6.2 interface: **Shift-F1**, **W**.* Windows only.

| Choice | What it does |
|---|---|
| **1 Register and choose as default** | Registers Blue Screen Writer 51 for word-processing file types (for your Windows user only), then opens the Windows *Default apps* window, where you choose it for .docx, .doc and the other types you want. |
| **2 Remove registration** | Removes the registration again. |

See [Installation and Starting](Installation-and-Starting).

## O Work Like

*Blue Screen Writer 51's own.*

To start the program like 5.1 or like 6.2 for one session, without changing these rows for good, use the switch `--like 51` or `--like 62`: see [Two icons: one for 5.1, one for 6.2](Two-Interfaces-One-Program#two-icons-one-for-51-one-for-62). The title of this screen then says how the session was started, and what you change here is not saved.

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F1**, **O** Work Like |
| 6.2 | **Shift-F1**, **O** Work Like |

**L** opens 6 Location of Files, as in 5.1 and 6.2, so Work Like is **O** (the letter marked in its name; before version 2.0.11 it was **L** in the 5.1 interface). In the 6.2 interface it is also on the menu bar: **File**, **Setup**, **Work Like**.

WordPerfect 5.1 and WordPerfect 6.2 do a few things in two different ways: the same key means two things, or the same work gives two results. The program can do both. Work Like is the one screen where you choose. It has one row for each such difference, and two presets that set all rows at once.

Work Like does not add or remove anything. Every feature of the program is there with either choice of every row. A row only decides which of two ways the program takes.

```
Setup: Work Like

     1 - Everything like WordPerfect 5.1    (as now)

     2 - Everything like WordPerfect 6.2

     I - Interface                          5.1 menus
     C - Ctrl-Letter Keys                   5.1 (few)
     M - Macros Recorded as                 5.1 keystrokes
     G - Merge Codes Written as             5.1 {FIELD}1~
     F - Formula Order                      5.1 left to right
     D - Formula Results Displayed as       5.1 two decimals (5.00)
     R - Right Mouse Button                 5.1 menu bar
     A - Auto Code Placement                5.1 codes at the cursor
     N - New Documents Start with           5.1 Full justification
     H - Headers and Footers Start with     5.1 margins and font where they stand
```

### The two presets

| Key | What it does |
|---|---|
| **1** Everything like WordPerfect 5.1 | Asks `No (Yes)`. **Y** sets every row to the 5.1 way. This is how the program starts. |
| **2** Everything like WordPerfect 6.2 | Asks `No (Yes)`. **Y** sets every row to the 6.2 way. The menus change to the dialog boxes of 6.2 at once. |

A preset shows *(as now)* while every row agrees with it. In the Setup menu the value beside *Work Like* reads **WordPerfect 5.1**, **WordPerfect 6.2** or, when the rows are mixed, **Custom**.

To come back from the 6.2 preset (which also switches to the 6.2 interface): **Shift-F1**, **O**, **1**, **Y**.

### Changing one row

Press the letter of the row, then **1** for the 5.1 way or **2** for the 6.2 way. The rows do not depend on each other. You can keep the 5.1 menus and use the Ctrl-letter keys of 6.2, or use the 6.2 dialog boxes and keep 5.1's way of calculating.

### What each row does

**I Interface**

| | |
|---|---|
| 5.1 menus | The menus are on the bottom line or fill the screen, with the numbers of 5.1. The menu bar appears when you press **Alt-=**. |
| 6.2 dialog boxes | The menus are boxes over the document, with the numbers and letters of 6.2. The menu bar of 6.2 is always on top. |

The same setting as **Shift-F1**, **2** Display, **I**. Nothing in your documents changes. See [Two Interfaces, One Program](Two-Interfaces-One-Program) and [The 6.2 Interface](The-6.2-Interface).

**C Ctrl-Letter Keys**

| | |
|---|---|
| 5.1 (few) | **Ctrl-V** is Compose. **Ctrl-Y** is Redo. The other letters named on the right do nothing. |
| 6.2 (Ctrl-B, Ctrl-I...) | **Ctrl-B** Bold, **Ctrl-I** Italics, **Ctrl-U** Underline, **Ctrl-N** Normal, **Ctrl-X** Cut, **Ctrl-C** Copy, **Ctrl-V** Paste, **Ctrl-W** and **Ctrl-A** Compose, **Ctrl-R** Repeat, **Ctrl-T** outline item or body text, **Ctrl-P** page number, **Ctrl-Y** next document. |

**Ctrl-Z** (Undo), **Ctrl-Q** and **Ctrl-F** (QuickMark) and **Ctrl-O** (Outline Edit) work with either choice. With the 6.2 keys, Redo is **Edit**, **Redo** on the menu bar, and Compose is also **Ctrl-2**. The full table is in [Keyboard Reference](Keyboard-Reference#the-ctrl-letter-keys-of-62).

**M Macros Recorded as**

| | |
|---|---|
| 5.1 keystrokes | **Ctrl-F10** records the keys you press, as 5.1 does. A new macro opens in the 5.1 macro editor. |
| 6.2 commands | **Ctrl-F10** records commands in the macro language of WordPerfect 6 (`Font("Courier New")`, `MarginLeft(1.5")`). A new macro opens as text in the 6.x macro editor. |

The row decides only how a *new* macro is made. **Alt-F10** plays macros of both kinds with either choice, and an existing macro is always edited as the kind it is. See [WordPerfect 6 Macros](WordPerfect-6-Macros) and [Macros and Keyboard Layouts](Macros-and-Keyboard-Layouts).

**G Merge Codes Written as**

| | |
|---|---|
| 5.1 `{FIELD}1~` | Merge codes are shown and listed as in 5.1: `{FIELD}1~`, `{END RECORD}`, `{DATE}`. |
| 6.2 `FIELD(1)` | The same codes are shown and listed as in 6.2: `FIELD(1)`, `ENDRECORD`, `DATE`. **Shift-F9** lists the commands under their 6.2 names. |

Only the way of showing and choosing the codes differs. A form file or a data file made one way works the other way, and merge files of 5.1 and of 6.x are read with either choice. See [Merge and Sort](Merge-and-Sort).

**F Formula Order**

| | |
|---|---|
| 5.1 left to right | A table formula is worked out from left to right: `1+2*2` gives 6. |
| 6.2 * / before + - | Multiplication and division come first: `1+2*2` gives 5. |

The same setting as *Formula Order in Tables* in **Shift-F1**, **3** Environment (**O**; in the 6.2 interface **X**, **3**). With multiplication first, powers come before multiplication and division, and those before addition and subtraction. Parentheses give the same result either way. The setting counts the next time a table is calculated; results already in a document change only then. See [Tables, Columns and Math](Tables-Columns-and-Math#formula-order).

**D Formula Results Displayed as**

| | |
|---|---|
| 5.1 two decimals (5.00) | The result of a plain formula (one that 5.1 could calculate too) is written with two decimals: `2+3` gives 5.00. |
| 6.2 as they are (5) | The result is written as it is: `2+3` gives 5. |

A cell that has a number type (currency, percent, fixed and so on) shows its result in that type with either choice.

**R Right Mouse Button**

| | |
|---|---|
| 5.1 menu bar | A click with the right button opens the menu bar, as in 5.1. |
| 6.2 QuickMenu | A click with the right button on the text opens the QuickMenu, a short menu at the pointer. See [Editing Basics](Editing-Basics#quickmenu). |

**A Auto Code Placement**

| | |
|---|---|
| 5.1 codes at the cursor | A format code is put exactly where the cursor stands, and works from there on. A margin change in the middle of a line begins on the next line. |
| 6.2 paragraph or page start | The program moves the code to where it can work at once. A code for paragraphs goes to the start of the paragraph the cursor is in. A code for pages goes to the top of the page the cursor is on. A code of the same kind that already stands there is replaced, so codes do not pile up. |

Codes for paragraphs: left and right margins, paragraph margins and first line indent, paragraph spacing, line spacing, line height, justification, tab set, hyphenation and hyphenation zone, line numbering, paragraph borders. Headers, footers and watermarks also go to the start of the paragraph, as in WordPerfect 6.2.

Codes for pages: top and bottom margins, Center Page and Center Pages, paper size, page number position, a new page number and its numbering method, the page number format, Suppress, page borders, Delay Codes.

With Block on, the codes go where the Block is, with either choice. In the 6.2 interface this row is also in **Shift-F1**, **3** Environment, **T** Auto Code Placement. Look at the result in [Reveal Codes](Reveal-Codes).

**N New Documents Start with**

| | |
|---|---|
| 5.1 Full justification | A new, empty document has Full justification, as in 5.1. |
| 6.2 Left | A new, empty document has Left justification, as in 6.2. |

The row counts for empty documents only. A document that has text keeps what it has. A justification code in your Initial Codes (**Shift-F1**, **4** Initial Settings; 6.2 interface: **Shift-F1**, **I**) comes first with either choice.

**H Headers and Footers Start with**

| | |
|---|---|
| 5.1 margins and font where they stand | A header or footer has the left and right margins, the font and the tab settings in force where its code stands in the document, as 5.1 prints it. |
| 6.2 the Initial Codes only | A header or footer starts with the document's Initial Codes and Initial Base Font, whatever stands in front of its code, as 6.2 prints it. |

The row is new in version 2.0.11. Settings in which every other row was the 6.2 way ("Everything like WordPerfect 6.2") get the 6.2 way for it, so headers print as they did; all other settings get the 5.1 way.

Footnotes and endnotes start with the Initial Codes with either choice. See [Footnotes, Endnotes, Headers and Footers](Footnotes-Endnotes-Headers-and-Footers).

### What is not a row

- **X WordPerfect 6 Extras** (in Display) decides whether the 5.1 menus show the choices that came from WordPerfect 6. That is about what you see, not about how something works. See [Two Interfaces, One Program](Two-Interfaces-One-Program#what-hidden-does-exactly).
- **Alternate Keyboard** (in Environment) is the choice between F1 Help with Esc Cancel, and 5.1's original F3 Help with F1 Cancel. Both versions of WordPerfect offer both.
- **The view** (Text Mode, Page Mode, Graphics Mode), the bars and the Default Save Format are ordinary settings. The presets leave them alone.

### In the settings file

`settings.txt` holds `interface=51` or `interface=62`, `formula_order=51` or `formula_order=62`, and one line for each other row that is set to the 6.2 way: `like_shortcuts=62`, `like_macros=62`, `like_merge=62`, `like_digits=62`, `like_rightclick=62`, `like_codes=62`, `like_newdoc=62`.

## Settings kept elsewhere

A few settings are made where they are used and remembered automatically:

| Setting | 5.1 interface | 6.2 interface |
|---|---|---|
| Printer | **Shift-F7**, **S** Select Printer | **Shift-F7**, **S** Select |
| Print options (copies generated by, text and graphics quality) | **Shift-F7** | **Shift-F7** |
| Speller language | **Ctrl-F2**, **7**; also **Shift-F1**, **3**, **G** | **Ctrl-F2**, **N** Language; also **Shift-F1**, **3**, **4** |
| Price per standard line, characters per line | **Ctrl-F5**, **7** Document Info | the same |
| Recent documents | automatic (**Shift-F10**, then **Up**) | automatic (**Shift-F10**, the list ↓ of the Filename field) |
| Screen zoom | **Ctrl + =**, **Ctrl + Shift + minus**, **Ctrl + 0** | the same |
| Text Mode, Page Mode or Graphics Mode, and the zoom of the page | **Ctrl-F3** (see [Screen Views and Bars](Screen-Views-and-Bars)) | **Ctrl-F3**, or the **View** menu |
| Return address of envelopes | **Shift-F8**, **2**, **E**, **6** Options, **S** Save Return Address as Default | **Shift-F8**, **3**, **7** Envelope |
