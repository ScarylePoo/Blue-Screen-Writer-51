# Two Interfaces, One Program

Blue Screen Writer 51 began as WordPerfect 5.1 for today's computers. Version 2 added nearly everything that the later DOS version, WordPerfect 6.2, could do, a second way of showing the menus that looks and is numbered like 6.2, and a screen called Work Like for the few things the two versions do differently. This page explains how these fit together, so that you can decide how much of it you want.

The short version:

- There is **one program** and **one kind of document**. Nothing you choose on this page changes what is in your files.
- The program has **the features of both** versions, all the time. You do not choose between 5.1 and 6.2 features.
- There are **two interfaces**: two ways of showing the same menus. That is a matter of looks and of menu numbers.
- There are **ten true differences**: places where 5.1 and 6.2 do the same thing in two ways, so that the program must take one. **Work Like** is where you choose, row by row or all at once.
- If you want the program to be exactly 5.1, or exactly 6.2, a few keys do that. They are in [Choosing your setup](#choosing-your-setup).

## What is underneath

```
  WHAT YOU CHOOSE                              WHAT IS ALWAYS THE SAME

  How the menus look
 ┌───────────────────────────────┐
 │ 5.1 interface                 │
 │   menus on the bottom line    │           ┌──────────────────────────────┐
 │   and full screen, 5.1 numbers│──┐        │ ONE DOCUMENT                 │
 │   (extras shown or hidden)    │  │        │   text and codes, as Reveal  │
 ├───────────────────────────────┤  │        │   Codes shows them           │
 │ 6.2 interface                 │  ├───────►├──────────────────────────────┤
 │   dialog boxes, menu bar      │  │        │ ONE SET OF FEATURES          │
 │   always on, 6.2 numbers      │──┘        │   all of 5.1, nearly all of  │
 └───────────────────────────────┘           │   6.2, and the program's own │
                                             ├──────────────────────────────┤
  How ten things behave                      │ ONE SET OF FUNCTION KEYS     │
 ┌───────────────────────────────┐           │   Shift-F8 is Format, F7 is  │
 │ Work Like (Shift-F1, O)       │           │   Exit, in every setup       │
 │   each row: the 5.1 way or    │──────────►├──────────────────────────────┤
 │   the 6.2 way                 │           │ ONE SETTINGS FILE, the same  │
 │   two presets set all rows    │           │   files on disk, one macros  │
 └───────────────────────────────┘           │   folder                     │
                                             └──────────────────────────────┘
  What the page looks like
 ┌───────────────────────────────┐
 │ Text Mode, Page Mode or       │──────────► the same document, shown
 │ Graphics Mode  (Ctrl-F3)      │            as blue screen or as paper
 └───────────────────────────────┘
```

A document is a stream of text and **codes**, exactly as in WordPerfect: `[BOLD]`, `[L/R Mar:1",1"]`, `[Header A:…]`. Reveal Codes shows them. Every feature, old or new, works by putting codes into that stream. A watermark is a code. A border is a code. A counter is a code. That is why it does not matter through which menu you put it there, and why a document made in one setup opens unchanged in any other.

The function keys are the same everywhere: **Shift-F8** is Format, **Ctrl-F8** is Font, **Alt-F7** is Columns and Tables, **F7** is Exit. An interface decides only what appears after you press the key: where each choice stands, and which number it has.

## Why "hybrid" is the right word

WordPerfect 6.2 was not 5.1 with a new face. It was a larger program that kept most of 5.1 and changed some of it. So there are four kinds of things, and the program treats each kind in its own way:

| Kind | Example | What the program does |
|---|---|---|
| **The same in both** | Bold, margins, footnotes, Block, Reveal Codes | One feature. Each interface shows it in its own place. |
| **Only in 6.2** | Watermarks, borders, counters, Make It Fit, table functions, Page Mode, QuickFinder | One feature, available in both interfaces. In the 5.1 menus it is an extra choice on a letter. |
| **In both, but done differently** | What Ctrl-B means; how a macro is recorded; whether `1+2*2` is 6 or 5 | Both ways are built in. A row of **Work Like** chooses. |
| **In neither** | Word files, Undo, revisions, track changes, PDF | The program's own. Always there, in both interfaces. |

Nothing had to be left out to make room for something else. That is the whole idea: you are never asked to give up a 5.1 habit to get a 6.2 feature, or the other way round.

## The three kinds of things you meet

### 1. Pure 5.1

The keys, the menus and their numbers exactly as in WordPerfect 5.1: **Shift-F8**, **1**, **7** for the left and right margins, **Ctrl-F7**, **1**, **1** for a footnote, **F5** List Files, **Alt-F5** Mark Text, and so on. This is what the program shows when you first start it, and what most of this manual describes. In the 5.1 interface, no 5.1 key and no 5.1 menu number has been changed.

### 2. Features from WordPerfect 6, in both interfaces

Watermarks, borders, counters, Make It Fit, the table functions, QuickFinder, Page Mode and many more did not exist in 5.1. Each of them is available in both interfaces, but it sits in a different place:

- **In the 5.1 interface** it is an **extra choice on a letter** in the menu where it belongs. Format: Page has the numbers 1 to 8 of 5.1 and, below them, `W - Watermarks`, `E - Envelope` and others. A few one-line menus got one more number at the end (Font: `6 Other`; Graphics: `7 Borders; 8 Box Styles`; Screen: `4 Page Mode; 5 Graphics Mode`). If you never press them, everything is as before. You can also **hide** them all.
- **In the 6.2 interface** it is where WordPerfect 6.2 has it, with the number 6.2 gave it.

| Feature | 5.1 interface | 6.2 interface |
|---|---|---|
| Watermark | **Shift-F8**, **2** Page, **W** | **Shift-F8**, **5** Header/Footer/Watermark, **3** |
| Paragraph border | **Alt-F9**, **7** Borders, **1** (or Shift-F8, 1, B) | **Alt-F9**, **3** Borders, **1** (or Shift-F8, 1, 5) |
| Paragraph margins | **Shift-F8**, **1**, **P** | **Shift-F8**, **2** Margins |
| Make It Fit | **Shift-F8**, **M** | **Shift-F8**, **8** |
| QuickFormat | **Shift-F8**, **Q** | **Shift-F8**, **9** |
| Envelope | **Shift-F8**, **2**, **E** | **Shift-F8**, **3** Page, **7** |
| Subdivide Page | **Shift-F8**, **2**, **V** | **Shift-F8**, **3**, **6** |
| Counters | **Shift-F8**, **4** Other, **N** | **Shift-F8**, **6** Character, **4** |
| Bar code | **Shift-F8**, **4**, **R** | **Shift-F8**, **7** Other, **8** |
| Hidden Text | **Ctrl-F8**, **6** Other, **1** | **Ctrl-F8**, **6**; or **Alt-F5**, **7** |
| Drop Cap | **Ctrl-F8**, **6**, **3** | **Ctrl-F8**, **7**; or **Shift-F8**, **6**, **8** |
| Font Setup | **Ctrl-F8**, **6**, **4** | **Shift-F1** in the Font box |
| Bookmark | **Alt-F5**, **8**, **5** Bookmark List | **Alt-F5**, **5** |
| Hypertext | **Alt-F5**, **8**, **6** | **Alt-F5**, **6** |
| Box styles | **Alt-F9**, **8** | **Alt-F9**, **1**, **4** |
| Table functions | in Table Edit: **5** Math, **7** Functions | in Table Edit: **5** Formula, **U** |
| Run Merge box | **Ctrl-F9**, **R** | **Ctrl-F9**, **1** |
| Booklet printing | **Shift-F7**, **O** | **Shift-F7**, **4** Multiple Pages, **7** |
| Control Printer | **Shift-F7**, **4** | **Shift-F7**, **6** |
| QuickFinder | **F5**, Enter, **F4** | **F5**, Enter, **F4** |
| Grammar check | **Ctrl-F2**, **G** | **Ctrl-F2**, **G** |
| Page Mode | **Ctrl-F3**, **4** | **Ctrl-F3**, **4**; or **View**, **Page Mode** |
| QuickMark: set, find | **Ctrl-Q**, **Ctrl-F** | **Ctrl-Q**, **Ctrl-F** |
| Outline Edit | **Ctrl-O** | **Ctrl-O** |
| Block with the cursor keys | **Shift** + a cursor key | **Shift** + a cursor key |

Some of these features have keys of their own, as the last rows show. Those keys were free in 5.1.

A few features have no function key in either version. In the 5.1 interface they are on the menu bar (**Alt-=**): **New**, **Open as Copy**, **Template** and **Exit All Docs** in **File**; **Tile Windows**, **Cascade Windows** and **Window Frame** (Frame, Minimize, Maximize, Move, Size) in **Edit**. They are extras, so they are hidden with the others.

### 3. The 6.2 presentation

The third thing is not a feature but a look. With the 6.2 interface:

- every menu is a **dialog box** over the document, with the title, the numbers and the letters of WordPerfect 6.2;
- the **menu bar** is always on top and has the ten menus of 6.2: File, Edit, View, Layout, Tools, Font, Table, Graphics, Window, Help;
- Table Edit, the File Manager, the Speller, Tab Set, Styles, Sort, Paper Size, the box editor for graphics, Open and Save, Search and Replace and others are arranged as in 6.2.

The old 5.1 features are in those boxes too, in their 6.2 places. Margins are an example: 5.1 has left and right under Line and top and bottom under Page; 6.2 has one Margins box, **Shift-F8**, **2**. Both make the same codes.

[The 6.2 Interface](The-6.2-Interface) lists every key that differs. [For WordPerfect 6 Users](For-WordPerfect-6-Users) is the place to start if 6.2 is what you know.

## Work Like: the true differences

Most of what separates 5.1 from 6.2 is covered by the two points above: features, and where they are in the menus. A small rest is different in kind. There, both versions do *the same thing*, but in two ways that cannot both hold at once. One key cannot be both Compose and Paste.

**Shift-F1**, **O** Work Like lists these, one row each (in both interfaces; **L** is Location of Files, as in 5.1 and 6.2).

| Row | The 5.1 way | The 6.2 way |
|---|---|---|
| **I** Interface | 5.1 menus | 6.2 dialog boxes |
| **C** Ctrl-Letter Keys | Ctrl-V is Compose, Ctrl-Y is Redo | Ctrl-B Bold, Ctrl-I Italics, Ctrl-X, Ctrl-C, Ctrl-V Cut, Copy, Paste, and more |
| **M** Macros Recorded as | Ctrl-F10 records keystrokes | Ctrl-F10 records commands |
| **G** Merge Codes Written as | `{FIELD}1~` | `FIELD(1)` |
| **F** Formula Order | Left to right: `1+2*2` is 6 | Multiplication first: `1+2*2` is 5 |
| **D** Formula Results Displayed as | `5.00` | `5` |
| **R** Right Mouse Button | The menu bar | The QuickMenu |
| **A** Auto Code Placement | A format code goes where the cursor is | It goes to the start of the paragraph or page |
| **N** New Documents Start with | Full justification | Left justification |
| **H** Headers and Footers Start with | The margins, font and tab settings in force where the header code stands | The document's Initial Codes only |

Three things to know about the rows:

- **Each row stands alone.** The interface is only the first row. You can have the 5.1 menus with the Ctrl-letter keys of 6.2, or the 6.2 boxes with 5.1's formula order.
- **Two presets set all rows at once:** **1** Everything like WordPerfect 5.1 (how the program starts) and **2** Everything like WordPerfect 6.2. Each asks `No (Yes)`.
- **No row takes a feature away.** With "Macros Recorded as" set to 5.1 keystrokes, macros of WordPerfect 6 still play. With "Merge Codes Written as" set to 5.1, merge files of 6.x still work.

[Setup](Setup#o-work-like) describes exactly what each side of each row does.

## What is neither 5.1 nor 6.2

Some things belong to this program alone. They are there in both interfaces, mostly on **Ctrl-F5** Text In/Out, which keeps its 5.1 menu in both:

| The program's own | Where | Described in |
|---|---|---|
| Documents saved as Word files (.docx), with every code kept | F10 | [Files and Formats](Files-and-Formats) |
| Some 25 file formats opened; Save As PDF, ODT, RTF, HTML, Markdown, WordPerfect 5.1 and 6 | Shift-F10; Ctrl-F5, 3 | [Files and Formats](Files-and-Formats) |
| Undo and Redo, many steps | Ctrl-Z, Ctrl-Y | [Safety](Safety-Undo-Recovery-and-Revisions) |
| Crash recovery, automatic saving, a history of every saved version | automatic; Ctrl-F5, 6 | [Safety](Safety-Undo-Recovery-and-Revisions) |
| Track changes and comments exchanged with Word | Alt-F5, 7; Ctrl-F5, 4 | [Track Changes and Comments](Track-Changes-and-Comments) |
| Spell check as you type, language recognised per paragraph, smart quotes | Shift-F1, 3, T | [Spelling, Thesaurus and Languages](Spelling-Thesaurus-and-Languages) |
| Arabic and Hebrew, Chinese, Japanese and Korean | — | [Spelling, Thesaurus and Languages](Spelling-Thesaurus-and-Languages) |
| Nine documents open at once | Home, 1 to 9 | [Editing Basics](Editing-Basics) |
| Word counts, standard lines, invoice amount | Ctrl-F5, 7 | [Document Information](Document-Information) |
| Excel and CSV data | Ctrl-F5, 5 | [Spreadsheets](Spreadsheets) |
| The Windows clipboard, the mouse, zoom of the text screen | Ctrl-Ins, Shift-Ins | [The Screen and Keyboard](The-Screen-and-Keyboard) |

## Choosing your setup

Three settings decide how the program presents itself:

| Setting | Keys | Choices | In `settings.txt` |
|---|---|---|---|
| **Work Like** | **Shift-F1**, **O** | The ten rows and the two presets | `interface`, `formula_order`, and a `like_…=62` line per row |
| **Interface** (the first row of Work Like, also in Display) | **Shift-F1**, **2**, **I** | **1** 5.1 menus; **2** 6.2 dialog boxes | `interface=51` or `interface=62` |
| **WordPerfect 6 Extras** | **Shift-F1**, **2**, **X** | **1** Shown (the standard); **2** Hidden | `show_extras=yes` or `show_extras=no` |

The **view** is separate from all three: Text Mode, Page Mode or Graphics Mode (**Ctrl-F3**; see [Screen Views and Bars](Screen-Views-and-Bars)).

| You want | Keys |
|---|---|
| **Exactly 5.1.** The menus as you have known them, nothing added, every behaviour as in 5.1. | **Shift-F1**, **O**, **1**, **Y** (only needed if you changed a row). Then **Shift-F1**, **2**, **X**, **2** Hidden. View: Text Mode. No bars. |
| **5.1 with everything.** The 5.1 menus and behaviour, with the features from WordPerfect 6 at hand on their letters. This is how the program starts. | Nothing to do. To come back to it: **Shift-F1**, **O**, **1**, **Y**, and **Shift-F1**, **2**, **X**, **1** Shown. |
| **Exactly like 6.2.** Dialog boxes, the 6.2 menu bar and numbers, its Ctrl-letter keys, its macro recording, its way of writing merge codes, its formula order and results, its QuickMenu, its placing of format codes, left justification for new documents. | **Shift-F1**, **O**, **2**, **Y**. |
| **Only the look of 6.2.** The dialog boxes, everything else as 5.1. | **Shift-F1**, **2**, **I**, **2**. |
| **A mix.** For example the 5.1 menus, but Ctrl-B for bold and Ctrl-C, Ctrl-V for copy and paste. | **Shift-F1**, **O**, then the letter of each row you want changed and **1** or **2**. The Setup menu then shows *Work Like: Custom*. |
| **Any of these, on the page instead of the blue screen.** | Add Page Mode (**Ctrl-F3**, **4**) or Graphics Mode. In the 6.2 interface also the **View** menu. |

To go back from anything: **Shift-F1** is Setup in every setup, and Work Like is **O** in both interfaces. **1**, **Y** there brings back the program as it first started.

### Two icons: one for 5.1, one for 6.2

You can have both ways at hand without changing Work Like each time. Start the program with a switch:

| Start it as | It works |
|---|---|
| `bsw51.exe --like 62` | Like WordPerfect 6.2 throughout, as preset **2** of Work Like |
| `bsw51.exe --like 51` | Like WordPerfect 5.1 throughout, as preset **1** |

The switch holds **for that session only**. Nothing of it is written to the settings file, so the next ordinary start is as you left it. Both ways share everything else: your macros, dictionaries, colours and all other settings. If you change a row of Work Like in such a session, the change lasts until you leave the program; the title of the Work Like screen says that the session was started with the switch.

How to make the two icons:

- **Windows:** make two shortcuts to `bsw51.exe` (right-click, **Show more options**, **Send to**, **Desktop (create shortcut)**). Right-click one, choose **Properties**, and at the end of **Target** add a space and `--like 62`. Name it as you like.
- **Linux:** `./install.sh --with-62` makes a second menu entry, *Blue Screen Writer 51 (6.2 interface)*, with its own icon, and the command `bsw62` (see [Installing on Linux](Installation-and-Starting#installing-on-linux)). By hand: two launchers, one with `--like 62` after the program name.
- **macOS:** a copy of the app whose name ends in **62**, for example *Blue Screen Writer 62*, starts like 6.2 by itself. On every system a copy of the program file named `bsw62` does the same. A `--like` switch, if given, wins over the name.

There is an icon with **62** on it for the second one:

- **Windows:** in the shortcut's **Properties**, click **Change Icon…**. The program file has two icons; pick the one with 62. (`bsw62.ico` in the program folder is the same icon.)
- **macOS:** right-click the app, **Show Package Contents**, open *Contents → Resources* and open `bsw62.icns` in Preview. Press ⌘A and ⌘C. Then select your 62 copy in the Finder, press ⌘I (Get Info), click the small icon at the top left of the Info window and press ⌘V. The Dock shows the usual icon while the program runs.
- **Linux:** `install.sh --with-62` uses it by itself. By hand: `bsw62.png` in the program folder, for the `Icon=` line of the second launcher.

Documents you open by double click go to the copy that is registered with your system (see [Installation and Starting](Installation-and-Starting)); a second copy or shortcut does not change that.

### What "Hidden" does, exactly

With the extras hidden, the 5.1 menus show only what WordPerfect 5.1 showed, and the hidden letters and numbers do nothing. Three things stay on the screen so that you can find your way back: **O** Work Like in Setup, and **I** Interface and **X** itself in Setup, Display.

Hidden means not drawn and not answering:

- **In the Format menus:** all the letters below the numbers (Make It Fit, QuickFormat, Paragraph Borders and Margins, Watermarks, Envelope, Counters, Bar Code and the rest), and the letters M, E, C, V of Page Numbering.
- **In the one-line menus:** `6 Other` of Font, `7 Borders` and `8 Box Styles` of Graphics, `4 Page Mode` and `5 Graphics Mode` of Screen, `8 Bookmark/Link` of Mark Text, `7`, `8`, `9` of Merge Codes, `R Run Merge` of Merge/Sort, `5 Full, All Lines` of Justification, `4 Balanced` of the column types, and **G**, **S**, **E** of the Speller.
- **In Print:** **O** Booklet, **J** Print Job Graphically, **L** Collate Copies, **R** Printer Properties.
- **In List Files:** the line with Tree, Sort/Setup and Print List, and QuickList and QuickFinder.
- **At the Search prompt:** the hint, with the options and the code lists.
- **On the menu bar:** New, Open as Copy, Template and Exit All Docs in File; Tile, Cascade and Window Frame in Edit; Grammar and the outline tools in Tools; Hidden Text, Drop Cap and Number Form in Font; Borders in Graphics; Tutorial, Macros and System Information in Help.
- **In Help:** the six topics on the first screen.

What is still there, because it never was in a 5.1 menu:

- the keys of their own: **Shift** with the cursor keys, **Ctrl-Q** and **Ctrl-F**, **Ctrl-O**, double click on a code in Reveal Codes;
- **Help**, Index, How Do I, Coaches and Template on the menu bar: help does no harm;
- **Work Like**: its rows keep working. If you set the Ctrl-letter keys of 6.2, Ctrl-B is still Bold with the extras hidden;
- the program's own features (Ctrl-F5, Ctrl-Z and so on): they are not from WordPerfect 6 and are never hidden.

What you lose in the 5.1 interface while the extras are hidden: the features that have no other way in, for example Watermarks, Envelope, Make It Fit, QuickFormat, Counters, Subdivide Page, Delay Codes, Booklet, the table functions and number types, the Run Merge box, and the way into Page Mode and Graphics Mode. A bar or a view that was on when you hid the extras stays on; **Ctrl-F3**, **4** still takes you back to the blue screen. To get these features back, show the extras again (**Shift-F1**, **2**, **X**, **1**) or use the 6.2 interface.

Documents are not affected. A watermark that is in a document still prints, and its code is still in Reveal Codes, whether the menu choice is hidden or not.

The setting has no effect in the 6.2 interface: there the features from WordPerfect 6 are always shown, and the Display box does not list it.

## What stays the same whatever you choose

- **Your documents.** The same codes, the same files. Open a document in one setup, save it in another: nothing changes.
- **Reveal Codes.** One look, in both interfaces and in all three views.
- **The function keys**, the cursor keys, Block, Undelete, the Alternate or original keyboard, your keyboard file.
- **The settings file.** One `settings.txt` holds everything; both interfaces read and change the same settings.
- **Ctrl-F5 Text In/Out** keeps its 5.1 choices in both interfaces. (In WordPerfect 6.2 that key is Outline. Here the outline is on Shift-F5 and Ctrl-O in both.)
- **A number of screens** look as in 5.1 in both interfaces. They are listed at the end of [The 6.2 Interface](The-6.2-Interface#what-stays-as-in-51).
- **Help.** The Index gives the keys of the interface you use. The text of the pages is written around the 5.1 menus. How Do I and the Coaches name and press the keys of the interface you use.

## Macros in the two interfaces

The program has two kinds of macros. They behave differently when you change your setup.

| Kind | What is in it | Does the interface matter? |
|---|---|---|
| **Command macro** of WordPerfect 6 (`MarginLeft(1.5")`, `Font("Courier New")`) | Commands that name what is to be done | **No.** A command macro does the same in both interfaces and with every row of Work Like. |
| **Keystroke macro** of WordPerfect 5.1 (`{Format}17…`) | The keys that were pressed | **Yes**, where it presses menu numbers. |

A keystroke macro that presses **menu numbers** was recorded for the interface that was on. Where the two interfaces number a menu differently, the macro does something else in the other one. Example: *Shift-F8, 2* opens Page in the 5.1 interface and Margins in the 6.2 interface.

- Keystroke macros that use the **letters** of the choices work in both where the letter is the same: *Shift-F8, P* is Page in both.
- Your old WordPerfect 5.1 macros (`.WPM`) press 5.1 numbers. Run them in the 5.1 interface, or convert them to command macros (see [WordPerfect 6 Macros](WordPerfect-6-Macros#converting-a-keystroke-macro)).
- A keystroke macro that presses a **Ctrl-letter key** depends on the row *Ctrl-Letter Keys* in the same way.
- If you share macros with others, record them as commands: **Shift-F1**, **O**, **M**, **2**.

Which kind **Ctrl-F10** records is the row *Macros Recorded as*. **Alt-F10** plays both kinds in every setup. See [Macros and Keyboard Layouts](Macros-and-Keyboard-Layouts) and [WordPerfect 6 Macros](WordPerfect-6-Macros).
