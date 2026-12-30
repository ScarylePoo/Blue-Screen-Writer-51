# Troubleshooting and FAQ

## Starting

**Windows says "Windows protected your PC" when I start bsw51.exe.**
The program is new and not signed with a commercial certificate, so Windows SmartScreen may warn about it. Click **More info**, then **Run anyway**. This is needed only once.

**The speller, thesaurus or hyphenation does not work ("not found" errors).**
The folders `dict`, `thes` and `hyph` must be next to `bsw51.exe`. If you copied only the program file somewhere else, copy the folders too, or start the program from its own folder.

**My macros are not found.**
Put the `.WPM` files into the `WPM` folder next to `bsw51.exe`, or set their folder in **Shift-F1**, **6** Location of Files, **2** Keyboard/Macro Files.

**After a crash I was asked to recover a document, and I said No by mistake.**
The text is kept in the revision history. Open the document (or, for an unnamed document, see below), press **Ctrl-F5**, **6**, and look for the entry *Left without saving*.

## Keyboard

**F1 shows Help instead of Cancel (or the other way round).**
The program starts with the Alternate keyboard (F1 Help, Esc Cancel, F3 Repeat). To use the original keyboard (F1 Cancel, F3 Help, Esc Repeat): **Shift-F1**, **3**, **9**, **N**. If you selected a `.WPK` keyboard file, it decides; choose **A** (Alternate) or **6** (Original) in Shift-F1, 5 to go back to a built-in layout. (6.2 interface: Shift-F1, 4, then **A** or **O**; there the Alternate keyboard is that of 6.2, with F3 Switch To and Ctrl-R Repeat.)

**I select a keyboard file in Shift-F1, Keyboard Layout, but the old keyboard stays.**
Select names the keyboard now in use on the message line; Setup shows it beside Keyboard Layout. If the file cannot be used, the message says why and the list stays open. Keyboard files of 5.1 and of 6.2 are both read.

**Ctrl-B does not make text bold. Ctrl-C and Ctrl-V do not copy and paste.**
Those are the Ctrl-letter keys of WordPerfect 6.2. 5.1 used some of these keys for other things (Ctrl-V is Compose), so you choose: **Shift-F1**, **O** Work Like, **C** Ctrl-Letter Keys, **2**. Without them, F6 is Bold, and Ctrl-Ins and Shift-Ins copy and paste. See [Setup](Setup#o-work-like).

**Ctrl-V pastes instead of asking "Key =" (or Ctrl-Y changes the document instead of doing Redo).**
The Ctrl-letter keys of 6.2 are on. Either use **Ctrl-2** for Compose and **Edit**, **Redo** on the menu bar, or go back to the 5.1 keys: **Shift-F1**, **O**, **C**, **1**.

**The program suddenly behaves differently: menus are boxes, codes jump to the start of the paragraph, a new document is not justified.**
The rows of Work Like were set to the 6.2 way. **Shift-F1**, **O**, **1**, **Y** sets everything back to the way of 5.1 (Work Like is **O** in both interfaces). The same screen shows each difference by itself. See [Two Interfaces, One Program](Two-Interfaces-One-Program).

**My macro does something else than it used to.**
A keystroke macro presses menu numbers. If it was recorded with the 5.1 menus and you now use the 6.2 dialog boxes (or the other way round), the numbers mean other choices. Run it in the interface it was recorded in, or record it as commands (**Shift-F1**, **O**, **M**, **2**): a command macro works the same everywhere. Since version 2.0.10 the letters of the 6.2 Font box (Ctrl-F8) are those of the real 6.2 (U is Underline, P Position, S the Size field …): a keystroke macro recorded in that box with an earlier version may now mark something else. The same holds for Setup (Shift-F1) in the 6.2 interface, whose letters follow 6.2 too (**O** is Work Like, **L** Location of Files). So a keystroke macro recorded in the 6.2 interface before version 2.0.10 that works the Font box or Setup by their letters must be recorded again. Version 2.0.11 did the same in the 5.1 interface where two choices of one menu shared a letter: Work Like is now **O** in Setup (**L** opens Location of Files, as in 5.1), and in Setup, Display Button Bar Setup is **P** and Window Margin **G**; a keystroke macro recorded in the 5.1 interface before 2.0.11 that pressed the old letters must be recorded again. None of them loses text. See [Two Interfaces, One Program](Two-Interfaces-One-Program#macros-in-the-two-interfaces).

**Ctrl-F10 opens a text of commands instead of recording my keys (or the other way round).**
That is the row *Macros Recorded as* of Work Like: **Shift-F1**, **O**, **M**, **1** for keystrokes as in 5.1, **2** for commands as in 6.2.

**The right mouse button opens a small menu, not the menu bar (or the other way round).**
**Shift-F1**, **O**, **R** Right Mouse Button.

**Ctrl + minus does not make the letters smaller.**
Ctrl + minus is the soft hyphen, as in WordPerfect 5.1. Use **Ctrl + Shift + minus** to zoom out, **Ctrl + =** to zoom in, and **Ctrl + 0** for normal.

**I cannot type accented letters / Cyrillic / Arabic.**
Add the keyboard layout in Windows (Settings, *Time & Language*, *Language & region*) and switch with **Windows key + Space**. Or use Compose: **Ctrl-V**, then for example **a** and **"** for ä.

**How do I type a character that is not on my keyboard, such as Ṣ?**
Press **Ctrl-V** (or **Ctrl-2**), type `U+1E62` (or `U,1E62`, with a comma as in `1,23`) and press **Enter**. Any Unicode character works this way: the number is the one Word shows in *Insert Symbol* as the character code. Or press **Ctrl-V** twice and pick the character from the table: **1** Set, the Unicode blocks below the line `— Unicode —` (Ṣ and Ṯ are in Latin Extended Additional). In the 6.2 interface one **Ctrl-V** opens the table; type `U+1E62` there and **Enter**. Word keeps such characters; `.wp5` and `.wpd` files cannot (see [Editing Basics](Editing-Basics#the-table-of-characters)).

**AltGr does not work.**
AltGr characters (for example @ or € on European keyboards) are typed normally; the program treats AltGr as text, not as Ctrl+Alt.

## Files

**Where are my documents saved?**
Where you saved them. The file name on the status line shows the full path. If you typed only a name, the document went into the current folder (see F5).

**I opened an old .WP5 file, pressed F10, and now there is a .docx file.**
That is intended: documents are saved as Word files. The old file is left untouched. If you need a different format, use **Ctrl-F5**, **3** Save As, or type a name ending in another extension (.rtf, .odt, .txt…).

**Can I still save in WordPerfect 5.1 format?**
Yes. Use **Ctrl-F5**, **3** Save As, **8** WordPerfect 5.1, or type a name ending in `.wp5` at F10. A document opened from a `.wp5` file stays a 5.1 file when you press F10. WordPerfect 6 format is under **9** More (or a name ending in `.wpd`). To save every new document that way, set **Shift-F1**, **3**, **F** Default Save Format. A WordPerfect file cannot hold everything this program can do; the Replace question and the status line name what is not kept. See [Files and Formats](Files-and-Formats).

**Can I work in WordPerfect 6 format?**
Yes. A document opened from a `.wpd` file stays one when you press F10. For new documents set the Default Save Format to WordPerfect 6 (**Shift-F1**, **3**, **F**; 6.2 interface: **Shift-F1**, **3**, **X**, **2**). When a file cannot keep something, the Replace question and the status line name it. Keep a Word copy of documents that use the program's own features. See [Files and Formats](Files-and-Formats).

**Do my WordPerfect 6 macros and merge files work?**
Macros of WordPerfect 6.0 to 6.2 for DOS are played from their files, and form and data files of 6.x are read with their merge codes. A macro command for a feature the program does not have stops the macro with a message. See [WordPerfect 6 Macros](WordPerfect-6-Macros) and [Merge and Sort](Merge-and-Sort).

**A password-protected .wp5 file made with version 1.7.0 does not open in WordPerfect.**
Version 1.7.0 wrote the 5.1 password protection in a way WordPerfect does not accept. Open the file here (it still opens with its password) and save it again with version 2: it is then written the right way.

**A file opens as strange text.**
The program opens any file. If it does not recognise the format, it shows the readable text in it, like Notepad. Saving it creates a new .docx; the original is never changed.

**A file does not open: "ERROR: File cannot be read".**
The file is damaged. The document in the window stays as it was. Try the backup or an earlier revision of the file.

**I forgot the password of a document.**
There is no way to open an encrypted document without its password. Keep a note of your passwords in a safe place.

**Saving to a network drive fails.**
Check that you have write access to that folder. The program saves through a temporary file `~name.wptmp` in the same folder; if a share does not allow renaming, it writes the file directly.

**There are files ending in .bk! next to my documents.**
These are the previous versions kept by *Original Document Backup*. You can delete them, or switch the feature off in **Shift-F1**, **3**, **1**, **2**.

## Writing and formatting

**I set a margin and the code is not where the cursor was.**
Auto Code Placement is on: paragraph codes go to the start of the paragraph and page codes to the top of the page, as in WordPerfect 6.2. To put codes exactly at the cursor, as 5.1 does: **Shift-F1**, **O**, **A**, **1**.

**1+2*2 in a table gives 6, not 5 (or 5, not 6).**
5.1 calculates from left to right, 6.2 multiplies first. **Shift-F1**, **O**, **F** Formula Order chooses. Parentheses always work: `1+(2*2)`.

**A formula shows 5.00 and I want 5 (or the other way round).**
**Shift-F1**, **O**, **D** Formula Results Displayed as. A number type on the cell decides for that cell.

**I widened a table column and the column beside it got narrower.**
That is how WordPerfect does it: the room comes from the columns to the right. To make the table itself wider, widen its last column. See [Tables, Columns and Math](Tables-Columns-and-Math#column-widths).

**I typed .5 in Tab Set and got a tab at 5 inches.**
In Tab Set a period is the dot leader, as in 5.1. Type `0.5`.

**A new document is not justified at the right margin.**
New documents start with Left justification when the row *New Documents Start with* of Work Like is set to 6.2. **Shift-F1**, **O**, **N**, **1** brings Full justification back for new documents. In a document that has text, set it with **Shift-F8**, **1**, **3** (6.2 interface: **Shift-F8**, **1**, **2**).

**The merge codes look different: FIELD(1) instead of {FIELD}1~.**
They are the same codes, shown the 6.2 way. **Shift-F1**, **O**, **G** chooses.

## Safety

**How do I get back yesterday's version of a document?**
Open the document, press **Ctrl-F5**, **6** (Revisions), choose the version, and press **1** to look at it, **2** to open it next to the current one, **3** to compare, or **4** to restore it.

**I worked on a new document that I never saved, and it is gone.**
If the program crashed, start it again; it offers the recovery copy. Otherwise look in `%APPDATA%\Blue Screen Writer 51\Recovery` (recovery copies) and `%APPDATA%\Blue Screen Writer 51\Backup` (timed backups, `BSW51.BK1.docx` and `BSW51.BK2.docx`). The `.docx` backup files can be opened with Shift-F10.

**Automatic saving changed my file and I did not want that.**
Every automatic save is also a revision; restore the earlier one with Ctrl-F5, 6. To switch automatic saving off: **Shift-F1**, **3**, **1**, **4**, type **0**.

## Screen

**The letters are too small / too large.**
Use **Ctrl + =** and **Ctrl + Shift + minus**, or **Shift-F1**, **2**, **5** Screen Size.

**I see coloured text instead of bold or italics.**
That is the classic look. To see real bold, italic and underlined letters: **Shift-F1**, **2**, **2**, **1**.

**I cannot see headers, footers or footnotes on the screen.**
As in 5.1, they are not shown on the text screen. Use **View Document** (Shift-F7, 6), look at their codes in Reveal Codes, or switch to **Page Mode** (Ctrl-F3, 4), which shows the page with everything on it while you write. See [Screen Views and Bars](Screen-Views-and-Bars).

**The screen is a white page instead of the blue screen.**
Page Mode or Graphics Mode is on. Press **Ctrl-F3**, **4** Text Mode (6.2 interface: Ctrl-F3, 2, or View, Text Mode).

**The menus are grey boxes in the middle of the screen, with other numbers.**
The 6.2 interface is on. To go back to the 5.1 menus press **Shift-F1**, **2**, **I**, **1**. To set everything back to the way of 5.1 at once: **Shift-F1**, **O** Work Like, **1**, **Y** (**O** in both interfaces; **L** is Location of Files, as in 5.1 and 6.2). See [Two Interfaces, One Program](Two-Interfaces-One-Program).

**The 5.1 menus have choices on letters that WordPerfect 5.1 did not have (W Watermarks, M Make It Fit, 7 Borders…).**
These are the features that came from WordPerfect 6. They change no 5.1 key or number. To hide them: **Shift-F1**, **2**, **X**, **2** Hidden. See [Two Interfaces, One Program](Two-Interfaces-One-Program).

**A row of buttons or a ruler appeared at the top of the screen.**
A bar was switched on. Switch it off in **Shift-F1**, **2** Display (B Button Bar, N Ribbon, O Outline Bar, U Ruler on Top), or in the View menu of the 6.2 interface.

**Part of my outline has disappeared.**
It is folded away, not deleted. Press **Ctrl-O**, then **A** (show all levels) and, if `Body hidden` is on the status line, **B**; **F7** ends Outline Edit. See [Styles and Outlines](Styles-and-Outlines).

**Comment boxes are missing.**
Check **Shift-F1**, **2**, **8** Comments Display. Inside newspaper columns, comment boxes are not shown on the editing screen in this version.

## Printing

**Nothing is printed.**
Check which printer is selected: **Shift-F7**, **S**. The status line shows where the pages were sent. Look at the printer's queue in Windows.

**PDF does not work.**
On Windows, Save As PDF (Ctrl-F5, 3, 2) uses the printer *Microsoft Print to PDF* when it is installed, and the program's own PDF writer when it is not. On Linux it always uses its own writer. If a PDF made through the Windows printer fails, start the program with the environment variable `BSW51_PDF=builtin` to use the built-in writer. See [Printing, View Document and PDF](Printing-View-Document-and-PDF).

**Printing on Linux says "CUPS is not installed".**
The commands `lp` and `lpstat` are missing. Install the package `cups-client` (Debian, Ubuntu) or `cups` (Fedora, Arch), or make a PDF with Ctrl-F5, 3, 2.

**The printout looks different from the screen.**
The editing screen uses a fixed-width screen font; printing uses the real fonts. **View Document** (Shift-F7, 6) shows exactly what will be printed.

## What works differently from WordPerfect

- **Shift-F7**, **7** Initialize Printer only tells you that there is nothing to initialize: the program prints through the printers of your system and has no printer files of its own. What Draft, Medium and High of **G** and **T** do depends on the printer driver.
- **Ctrl-F5** is Text In/Out in both interfaces, as in 5.1. (In WordPerfect 6.2 that key is Outline.)
- Documents are saved as Word files unless you choose another format.
- If you come from WordPerfect 6: [For WordPerfect 6 Users](For-WordPerfect-6-Users) lists what 6.2 has and this program does not.
- Things that are still open or untested are listed in the project's `docs/TODO.md`.

## Where to get help

- Press **F1** (Help) in the program: press a letter for the feature index, or a function key for its description.
- The pull-down menu bar (**Alt-=**) shows every function with its key. Its Help menu has **How Do I** (a list of tasks that presses the keys for you) and **Coaches** (lessons, step by step). See [Help, How Do I and Coaches](Help-How-Do-I-and-Coaches).
- Report problems on the project's GitHub page (Issues).
