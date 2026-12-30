# Files and Formats

This page explains how to open (retrieve), save and manage documents: F10 Save, Shift-F10 Retrieve, F7 Exit, F5 List Files (the File Manager), Ctrl-F5 Text In/Out, the file formats the program reads and writes, and passwords. For a quick answer to "can it open my file?", see [Formats at a glance](#formats-at-a-glance).

The keys on this page are those of the 5.1 interface. Where the 6.2 interface differs, its keys are given as *6.2 interface: …*; the complete list is in [The 6.2 Interface](The-6.2-Interface). **Ctrl-F5** Text In/Out is the same in both.

## File names and folders

File names can be as long as you like and may contain spaces, umlauts and accents, for example *Contract Miller 2026 – final.docx*. You do not need 8.3 names any more.

Folders work the same way: *Documents*, *Desktop*, mapped network drives such as *S:*, and network paths such as `\\server\share\Translations` all work. A name without a folder is taken from the **current folder**, which you set with F5 (see below) or permanently in **Shift-F1**, **6** Location of Files, **7** Documents.

### Pasting a path

Wherever a file or directory name is typed (List Files F5, Save F10, Retrieve Shift-F10, macros, the directories of Location of Files, the file boxes of the 6.2 interface) **Ctrl-V** or **Shift-Ins** pastes the first line of the clipboard: copy a folder in the address bar of Windows Explorer, or a file with *Copy as path*, press **F5** and **Ctrl-V**, then **Enter**. The quotation marks *Copy as path* puts around the path are left out. What you paste takes the place of the name suggested; type on behind it, for example `\letter.docx` after a folder. A special character at such a prompt is made with **Ctrl-2** (Compose); in the text Ctrl-V stays Compose in the 5.1 interface. On macOS and Linux only text copied inside the program can be pasted.

## Saving: documents are Word files

**F10** (Save) and **F7** (Exit) save your document as a **Word document (.docx)**. This has big advantages:

- anyone can open it directly in Word, LibreOffice, or on a phone;
- you can open .docx files that others send you, and send them back;
- everything you do here is kept: every code you see in Reveal Codes (styles, tables, footnotes, headers, pictures, comments, tracked changes…) is stored in the file and comes back exactly, even after the file was edited in Word.

### Save (F10)

1. Press **F10**. The prompt shows `Document to be saved:` with the current name.
2. Press **Enter** to keep the name, or type a new name (with or without a folder) and press **Enter**.
3. If a file with that name exists, you are asked `Replace <name>? No (Yes)`. Press **Y** to replace it, **N** to type another name. A file with the read-only attribute is never written over: you see `ERROR: File creation error — the file is read-only`, and the name is asked for again: type another one.

If you type a name **without an extension**, `.docx` is added (or the extension of another format, if you chose one as the default: see [The default save format](#the-default-save-format)). If you type another extension, the document is saved in that format: `.txt` (plain text), `.rtf`, `.odt`, `.ott`, `.fodt`, `.htm`/`.html`, `.md` (Markdown), `.wp5` (WordPerfect 5.1), `.wpd` or `.wp6` (WordPerfect 6) or `.bsw` (the program's own code-stream format). Any other extension gives a Word document.

One exception protects old files: an existing WordPerfect file keeps its version, whatever its extension says. Many WordPerfect 5.1 files are called `.wpd`; such a file is saved again as a 5.1 file, so that WordPerfect 5.1 can still open it. To change the version, use **Ctrl-F5**, **3** Save As.

What F10 offers for a document you opened from another format:

| The document came from | F10 offers |
|---|---|
| A format the program also writes: `.wp5`, `.wpd`, `.wp6`, `.rtf`, `.odt`, `.html`, `.txt`, `.md` | The same name. The document stays in its format. For a WordPerfect file, the `Replace` question names what that format cannot keep. |
| A format the program only reads: Word `.doc`, WordPerfect 4.2 or 5.x files with another extension (for example `.wp` or none), WordStar, Works and the others | The same name ending in **.docx** (or in the extension of your default save format). The old file stays untouched next to it. |

**With a Block on**, F10 saves only the Block. You are asked for a `Block name:`.

Every save is also kept in the document's revision history (Ctrl-F5, 6) and the previous file is kept as a `.bk!` backup. See [Safety: Undo, Recovery and Revisions](Safety-Undo-Recovery-and-Revisions).

### The Save Document box

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | (not used: F10 asks on the bottom line, as above) |
| 6.2 | **F10**, or **File**, **Save** |

In the 6.2 interface F10 opens a dialog box (a window with choices) instead of the prompt.

1. Type the name in **Filename**. The box shows the current folder below it.
2. To choose the format, open **Format** (**Alt-R**, or a click). The list has every format the program writes: Word, WordPerfect 5.1, WordPerfect 6, OpenDocument, Flat ODF, ODF Template, RTF, HTML, Markdown, Text, BSW stream and PDF. Choosing one gives the name its extension and writes that format, whatever the file was before. Without a choice the name decides, as at the 5.1 prompt.
3. Press **Enter** (OK).

The other keys of the box:

| Key | What it does |
|---|---|
| **F9** Code Page | The encoding of a text file: UTF-8, Windows-1252 (Western), DOS 850, Windows-1251 (Cyrillic). |
| **F8** Password | The password menu: **1** Add/Change, **2** Remove (see [2 Password](#2-password)). |
| **F5** File List | The box Specify File Manager List, to pick a folder or file. |
| **F6** QuickList | Your named folders (see [QuickFinder, QuickList and Templates](QuickFinder-QuickList-and-Templates)). |
| **Shift-F1** Setup | The box Save Setup: **1** Fast Save (unformatted) and **2** Default Save Format, the same setting as [The default save format](#the-default-save-format). |

**Limits:** Fast Save is only there because 6.2 has it. WordPerfect 6 could save a document without formatting it for the printer; this program always saves the same way, so the check box is remembered and changes nothing. The choice between enhanced and original passwords of WordPerfect 6 is not here.

### Exit (F7)

Press **F7**. You are asked `Save document? Yes (No)` (with `(Text was not modified)` at the right when nothing changed since the last save), then whether to leave the program (`Exit Blue Screen Writer 51?`) or, when both documents are in use, the current document (`Exit doc 1?`). Answering **N** to the second question clears the screen for a new document.

*6.2 interface: a box that names the file, with Save As, Yes, No and Cancel ([Exit](The-6.2-Interface#exit-f7)); the File menu also has **Close** (the same as F7).*

### Exit All Docs

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Alt-=**, **File**, **Exit All Docs** |
| 6.2 | **File**, **Exit All Docs** |

Exit All Docs leaves the program at once if no document has unsaved changes. Otherwise it goes to the first document with unsaved changes and asks about it as F7 does. Choose it again after each answer.

**Limits:** In the 5.1 interface it is on the menu bar only, and it is hidden with the other extras (**Shift-F1**, **2**, **X**).

## Retrieving (opening) documents

### Shift-F10 Retrieve

1. Press **Shift-F10**. The prompt shows `Document to be retrieved:`.
2. Type the name (and folder if needed) and press **Enter**.

If a document is already on the screen, you are asked `Retrieve into current document? No (Yes)`. **Y** inserts the file at the cursor; **N** leaves things as they are. To open a document on its own, first clear the screen (F7, N, N) or switch to the other document (Shift-F3).

**Enter** with no name (5.1 interface, as in 5.1): the block you last moved or copied with **Ctrl-F4** goes in at the cursor, as often as you like. If nothing was moved or copied yet, nothing happens.

### The Open Document box

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | (not used: Shift-F10 asks on the bottom line, as above) |
| 6.2 | **Shift-F10**, or **File**, **Open** |

1. Type the name in **Filename**. **Down** in Filename lists the last four files you used.
2. Choose the **Method**. **Shift-F10** again moves to the next one:
   - **Open into New Document**: the file opens in the next free document (the standard);
   - **Retrieve into Current Document**: the file is inserted at the cursor (the box is then called Retrieve Document);
   - **Open as Copy**: the file opens as a document without a name (see below).
3. Press **Enter** (OK).

**F4** Templates, **F5** File Manager and **F6** QuickList lead on to those (see [QuickFinder, QuickList and Templates](QuickFinder-QuickList-and-Templates)).

### New and Open as Copy

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Alt-=**, **File**, **New** or **Open as Copy** |
| 6.2 | **File**, **New** or **Open as Copy** |

- **New** goes to the first of the nine documents that is not in use, so you start with an empty screen without closing anything.
- **Open as Copy** asks `Document to open as a copy:` and opens the file as a new document **without a name**. You can change it freely; the file itself cannot be overwritten by accident, because F10 asks for a new name.

In the 6.2 File menu, **Open** is Shift-F10 and **Retrieve** is the same box with the method Retrieve into Current Document.

**Limits:** In the 5.1 interface both are on the menu bar only and are hidden with the other extras (**Shift-F1**, **2**, **X**); **Shift-F3** or **Home**, **1** to **9** also give you an empty document.

### Recent documents

At `Document to be retrieved:`, press the **Up arrow**. It shows the last document you used; press **Up** again for the one before, up to the last **9** documents. **Down** goes back. Press **Enter** to open the one shown.

### Dragging a file onto the window

Drag a document from Explorer (or Finder, or a Linux file manager) onto the program window to open it. If the current document is in use, the file opens in the first document that is free (Doc 2, Doc 3 …).

### Opening a document from Windows

Start the program with a file (drag the file onto `bsw51.exe`), or register the program as the Windows program for documents (**Shift-F1**, **7**, see [Installation and Starting](Installation-and-Starting)). Then a double-click in Explorer or in an e-mail opens the document directly.

## F5 List Files

List Files shows the files of a folder, and lets you open, look at, copy, move, delete and print them. In the 6.2 interface it is called the File Manager; see [The File Manager (6.2 interface)](#the-file-manager-62-interface).

1. Press **F5**. The prompt shows `Dir C:\Users\…\Documents\*.*`: your **home directory** if you set one (Shift-F1, 6 Location of Files, 7 Documents), otherwise the current folder. With a home directory, F5 always starts there, wherever you looked last; just edit the path to look elsewhere this time.
2. Press **Enter** to list this folder, or type another folder or a pattern (for example `S:\Letters\*.docx`) and press **Enter**.
   - Press **F5** again instead (F5, F5) to return to the **list you looked at last**, with the cursor on the same file in the same place on the screen, as in 5.1.
   - Press **F8** for the **directory tree** (from WordPerfect 6, see below) to choose the folder there instead of typing it.
   - To **change the current folder** permanently for this session, type **=** first. The prompt changes to `New directory =`; type the folder and press Enter. A folder that is not there can be made: `Create <folder>? No (Yes)`, as in 5.1 (the current folder stays the same). With a home directory set, the prompt reads `Home directory =` and changes your home directory (kept for next time).

The list shows all files with their full long names, sizes, dates and times, the parent folder (`..`) and sub-folders. At the top, in the colours of the bars (red in the standard colours, as in 5.1), are the folder name, the size of the current document, the free disk space and the number of files. When a choice asks something (the `Dir` prompt after Enter on a folder, Other Directory, Move/Rename, Copy, Find, Delete, Name Search), the question takes the place of the menu at the bottom and the list stays on the screen above it.

Move with the **arrow keys** and **Page Up/Down**; **End** goes to the last file and **Ctrl-Home** to the first. As in 5.1, **Home**, **Home**, **Up** goes to the first entry and **Home**, **Home**, **Down** to the last; **Home**, **Up** goes to the first entry on the screen and **Home**, **Down** to the last one on the screen (bottom right), and pressed again a screen further. You can also click with the mouse. Then choose:

| Key | Action |
|---|---|
| **1** or **R** Retrieve | Opens the highlighted document. (Double-click does the same.) |
| **2** or **D** Delete (or the **Delete** key) | Deletes the file after asking. With marked files see below. |
| **3** or **M** Move/Rename | Type a new name, or a folder to move it there. What you type replaces the name shown; press a cursor key first to change that name instead. A name without a folder is one in the folder listed. If there is a file of that name, you are asked `Replace <name>? No (Yes)`; **8** Copy asks the same, for each file. |
| **4** or **P** Print | Prints the file without opening it. `Page(s): (All)` asks for the pages: **Enter** prints all, or type for example `2-4`. |
| **5** or **S** Short/Long Display | Switches between a compact list in two columns and a detailed one. The choice is remembered: the next list, and the list after the next start, show the same (as in 5.1, where it is a setting). |
| **6** or **L** Look | Shows the text of the file without opening it. **Enter** does the same. On a folder, Enter or 6 lists that folder. |
| **7** or **O** Other Directory | Changes the current folder: type its name or path at `New directory =` and press **Enter**; the prompt `Dir` shows it with `*.*`, and **Enter** again lists it (Cancel goes back to the old list). If the folder is not there, the program asks `Create <folder>? No (Yes)`; **Y** makes it and shows it in the list, as in 5.1. |
| **8** or **C** Copy | Copies the file to another name or folder. |
| **9** or **F** Find | Type a word or phrase; only the files that contain it remain in the list. |
| **N** Name Search | Type the start of a file name; the highlight jumps there. **F2** does the same. |
| **Q** QuickList (or **F6**) | Your list of folders and files with names of your own. From WordPerfect 6. See [QuickFinder, QuickList and Templates](QuickFinder-QuickList-and-Templates). |
| **K** QuickFinder (or **F4**) | Searches an index of the words in your documents. From WordPerfect 6. Same page. |
| **T** Tree (or **F8**) | The directory tree, to list another folder. From WordPerfect 6. See below. |
| **U** Sort/Setup (or **Shift-F1**) | The order of the list and what it shows. From WordPerfect 6. See below. |
| **I** Print List (or **Shift-F7**) | Prints the list as it stands. From WordPerfect 6. See below. |
| **\*** | Marks or unmarks the highlighted file (for Copy, Delete, Move or Print of several files). |
| **Alt-F5** or **Home**, **\*** | Marks all files, or unmarks all if some are marked. |
| **Esc**, **F7**, **Space**, **0** | Leaves the list. |

**With files marked**, Copy, Delete, Move and Print first ask whether you mean them, as in 5.1: `Copy marked files? No (Yes)`. **Y** takes all marked files (Copy asks `Copy all marked files to:`, Move `Move marked files to:`, a folder; Delete asks once more, `Marked files will be deleted.  Continue?`); **N** takes only the file at the bar.

In **Look** (5.1 interface; for the 6.2 interface see Look at Document in [The 6.2 Interface](The-6.2-Interface)), use the **Up/Down arrows** and **Page Up/Down** to read; **Home**, **Home**, **Up** / **Down** shows the start / the end, **Home**, **Up** / **Down** a screen up / down. The bottom line shows `Look: 1 Next Doc; 2 Prev Doc: 0`: **1** (or **N**) shows the next file of the list, **2** (or **P**) the previous one, without going back to the list in between, so you can leaf through a folder until you find the right document. Folders are passed over; at the last (first) file the key does nothing. Any other key returns to the list, with its cursor on the file you looked at last, ready for **1 Retrieve**.

If the document has a **summary** (see [Document Information](Document-Information)), Look shows the summary first (descriptive name, subject, author, typist and the other fields). The bottom line is then `Look Doc Summ: 1 Next; 2 Prev; 3 Look at Text; 4 Print Summ; 5 Save to File`: **3** shows the text, **4** prints the summary, **5** saves it as a text file. From the text, **3** goes back to the summary. Look at a **picture file** shows the picture itself in Graphics Mode and Page Mode; in Text Mode it shows the type of the picture, the size of the file and its dimensions.

### The File Manager (6.2 interface)

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **F5**, **Enter** (List Files, above) |
| 6.2 | **F5**, or **File**, **File Manager** |

In the 6.2 interface **F5** opens the box **Specify File Manager List**: type the folder and pattern at Directory and press **Enter**. In the box, **Down** opens the folders listed before, **F6** is QuickList, **F4** QuickFinder, **=** Change Default Dir, **F8** Directory Tree and **F5** Redo (the last list again, with its marks). The list then appears as the **File Manager**, with its commands in a column at the right. **Enter** on a folder lists it at once (on `..` the folder above, with the bar on the folder you came from). Choices that cannot be used on what the bar stands on are dim:

| Key | Action | Same as in the 5.1 list |
|---|---|---|
| **1** or **O** Open into New Document | Opens the file in the next free document. **Enter** does the same. | 1 Retrieve |
| **2** or **R** Retrieve into Current Doc | Inserts the file at the cursor. | — |
| **3** or **L** Look | Shows the file without opening it. | 6 Look |
| **4** or **C** Copy | Copies the file (or the marked files). | 8 Copy |
| **5** or **M** Move/Rename | Moves or renames it. | 3 Move/Rename |
| **6** or **D** Delete | Deletes it after asking. | 2 Delete |
| **7** or **P** Print | Prints the file without opening it. | 4 Print |
| **8** or **T** Print List | Prints the list (also **Shift-F7**). | I Print List |
| **9** or **I** Create Dir | Makes a new folder. | — |
| **H** Change Default Dir | Changes the current folder; Specify File Manager List then opens with it, and OK lists it. | 7 Other Directory |
| **U** Current Dir (**F5**) | The box Specify File Manager List again, for another folder. | — |
| **F** QuickFinder (also **F4**) | Finds the files that contain a word or phrase; see [QuickFinder, QuickList and Templates](QuickFinder-QuickList-and-Templates). | K QuickFinder, 9 Find |
| **E** Search (**F2**) | The box **Search for Filename**: type part of a name; **Search F2** (or Enter) moves the bar to the next file whose name contains it (capitals or not), round past the end; **Backward Search** looks upward. | — |
| **N** Name Search | Type the start of a file name; the bar jumps there. | N Name Search |
| **Q** QuickList (**F6**) | Your named folders and files (not in 6.2's list; it stands after the real choices). | Q QuickList |
| **\*** (Un)mark, **Home**, **\*** (Un)mark All | Marks files for Copy, Move, Delete and Print. | \*, Alt-F5 |
| **Shift-F1** (or **S**) Sort/Setup | The box File Manager Sort/Setup (see below). | U Sort/Setup |
| **F8** | The directory tree (see below). | T Tree |

### File names in the boxes of the 6.2 interface

Every box of the 6.2 interface that asks for a file name (Open, Save As, Play, Record and Edit Macro, Append To, Hypertext links to a document or macro, Merge files, Styles, Subdocument, Compare, Sort files, Save summary) has **File List... F5** and **QuickList... F6**, and its field has a `↓` (or **Down**) with the names and patterns given there before.

- **F5** shows the box **Select List** with the folder and pattern of the field; **Enter** shows the **File List**: the files and folders (marked ►). Arrows or **N** Name Search choose; **1** Select (or **Enter**, or a double click) answers with the file, or lists the folder; **2** Directory changes the folder and pattern; **3** File Manager (**F5**) opens the File Manager there; **4** Use as Pattern puts the name into the field, to change it before you press Enter.
- **F6** shows the QuickList: **1** Select answers with the entry (a folder or pattern shows its File List), **5** Use as Pattern puts it into the field.
- In Open Document a pattern such as `C:\Letters\*.wpd` shows its File List at Enter; the patterns typed there come back under `↓` with the files opened last.

In the 5.1 interface **F5** at a prompt for a file (`Document to be retrieved:`, `Document to be saved:`, `Macro:`, `Append to:` and the others) is List Files, as in 5.1.

### Tree, Sort/Setup and Print List

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | In List Files: **T** or **F8** Tree, **U** or **Shift-F1** Sort/Setup, **I** or **Shift-F7** Print List |
| 6.2 | In the File Manager: **F8** Tree, **Shift-F1** Sort/Setup, **8** or **Shift-F7** Print List |

In the 5.1 interface the three stand on a line of their own above the 5.1 menu: `Tree F8; Sort/Setup Shft-F1; Print List Shft-F7;`. They are hidden together with the other extras (**Shift-F1**, **2**, **X**). In the 5.1 interface **Space** leaves Tree (back to the list, as Esc) and Sort/Setup (back to the list with the choices made, as 0).

**Sort/Setup** sets the order of the list and what it shows. In the 5.1 interface it is a menu:

| Key | Choice |
|---|---|
| **1** Sort List by | 1 Filename, 2 Extension, 3 Date/Time, 4 Size, 5 Descriptive Name, 6 Descriptive Type, 7 No Sort (the order of the disk). |
| **2** Display List Mode | 1 File Names, or 2 Descriptive Names and Types: the name and type from the document summary, then the file name. |
| **3** Descending Sort | Yes turns the order round (newest or largest first). |
| **4** WordPerfect Documents Only | Yes lists only WordPerfect documents (5.x and 6.x). Folders stay. |
| **5** Compressed Print for List | Yes prints the list in small type, with more room for the names. |
| **6** Save as Defaults | Keeps the choices for next time (setting `file_manager`) and returns to the list. |

**F7** or **Enter** returns to the list with the choices; they then hold until you leave the program. **F1** leaves them as they were. The right end of the extras line names the order when it is not the usual one. Folders always come first, by name. A file without a summary sorts by its file name. Descriptive names and types are read from WordPerfect 5.x and 6.x documents and from the properties of .docx and .odt files (title; for .docx also the category), without opening the documents. A list of found files (QuickFinder) keeps its own two orders, by relevance or by name.

In the 6.2 interface the same choices are in the box **File Manager Sort/Setup**: **1** Sort List by and **2** Display List Mode as lists, **3** to **5** as check boxes, and **6** Short Display (Names Only), which is **5** Short/Long Display of the 5.1 list. **OK** keeps the choices until you leave the program; the button **Save Defaults to Setup File** keeps them for next time, Short Display too. In the settings file Short Display is the word `short` in `file_manager`.

**Tree** (**T** or **F8**) shows the folders of the drive as a tree, opened down to the folder of the list. **Up** and **Down** move, **Right** opens a folder, **Left** closes it or goes to its parent. Then:

| Key | Action |
|---|---|
| **1** or **S** Select | Lists that folder. **Enter** and a double click do the same. |
| **2** or **O** Other Drive | Type a drive letter or a folder; its tree is shown. |
| **3** or **R** Rescan | Reads the folders from the disk again. |
| **4** or **U** Use as Pattern | Puts the folder into the Dir prompt, so that you can change the pattern before Enter. |
| **N** Name Search (or **F2**) | Type the start of a folder name; the cursor goes there. |
| **Shift-F7** | Prints the tree as it stands. |
| **F1**, **Esc**, **F7** | Back without choosing. |

A folder is read from the disk when you open it, so the tree is quick on large and network drives too. After **=** at the Dir prompt, F8 chooses the new current (or home) folder.

**Print List** prints the list as it is shown: the folder and pattern, the date, the free and used space, the order, then one line for each entry with its mark, name (or descriptive name), size, date and time.

**Limits:** Print List and printing the tree were checked only in headless test runs, where nothing is printed.

## QuickList, QuickFinder and Templates

Three helpers from WordPerfect 6 have a page of their own, [QuickFinder, QuickList and Templates](QuickFinder-QuickList-and-Templates):

- **QuickList** (**Q** or **F6** in List Files): names of your own for the folders you use often.
- **QuickFinder** (**K** or **F4** in List Files): finds documents by the words in them, through an index, over as many folders as you like.
- **Templates** (menu bar, File, Template): model documents that open as new, unnamed documents.

## Formats at a glance

Shift-F10 and F5 open almost any word-processor file. The program recognises the format from the file's contents, not only from its name, so files without an extension or with the "wrong" extension also open.

The two tables say, for every format, whether it opens and saves, what is lost, and how well it was tested. "Files made for the tests" means the automatic tests build such files themselves from the published description of the format; that shows the program reads what the description says, but not that it reads every file a real program made. In the save columns, "F10 `.ext`" means: type a name with that extension at F10.

### Formats the program writes

| Format | Extensions | Opens | Save, 5.1 interface | Save, 6.2 interface | What is lost | How it was tested |
|---|---|---|---|---|---|---|
| Word 2007 and later | .docx, .dotx, .docm | Yes | **F10** (the standard), or **Ctrl-F5**, **3**, **1** | **F10**, Format Word (.docx) | Nothing here. Word sees an overstrike as one character or as an `EQ \o` field: see [Overstrike](Formatting#overstrike) | Files made for the tests, saved and opened again; files saved here were checked with LibreOffice; files edited as if in Word come back. Never tried in Microsoft Word. |
| WordPerfect 5.1 | .wp5 (also .wp, .wpd, none) | Yes | **Ctrl-F5**, **3**, **8**, or F10 `.wp5` | **F10**, Format WordPerfect 5.1 | Much of what came after 5.1: see [WordPerfect 5.1 files](#wordperfect-51-files-wp5) | Real 5.1 files read and written again (kept outside the repository); files written here were opened in WordPerfect 6.2 for DOS. WordPerfect 5.1 itself was never run. |
| WordPerfect 6.0 to 6.2 (also read: 7 and later) | .wpd, .wp6 | Yes | **Ctrl-F5**, **3**, **9**, **3**, or F10 `.wpd` | **F10**, Format WordPerfect 6 | Some things: see [WordPerfect 6 files](#wordperfect-6-files-wpd) | Real files made in WordPerfect 6.2 for DOS; files written here were opened in WordPerfect 6.2 for DOS and in LibreOffice. Not tried in WordPerfect for Windows. |
| OpenDocument | .odt | Yes | **Ctrl-F5**, **3**, **3**, or F10 `.odt` | **F10**, Format OpenDocument | Watermarks, overstrikes that are not one letter with marks (the last character is written) and some note and border options: see [OpenDocument and RTF files](#opendocument-and-rtf-files-odt-rtf) | Files made for the tests, saved and opened again; checked with LibreOffice. |
| Flat ODF, ODF Template | .fodt, .ott | Yes | **Ctrl-F5**, **3**, **9**, **1** or **2** | **F10**, Format Flat ODF or ODF Template | As OpenDocument | Files made for the tests, saved and opened again. |
| Rich Text Format | .rtf | Yes | **Ctrl-F5**, **3**, **4**, or F10 `.rtf` | **F10**, Format RTF | As OpenDocument | One file saved by LibreOffice and files made for the tests; checked with LibreOffice. |
| HTML | .htm, .html | Yes | **Ctrl-F5**, **3**, **5**, or F10 `.html` | **F10**, Format HTML | What a web page cannot hold (page layout, headers and footers and so on); overstrikes as in OpenDocument | One file saved by LibreOffice and files made for the tests. |
| Markdown | .md | Yes | F10 `.md` | **F10**, Format Markdown | Fonts, margins, tabs, columns, headers and footers, pictures, joined cells: see [Markdown documents](#markdown-documents-md) | Files made for the tests, saved and opened again. |
| Plain text | .txt and others | Yes | **Ctrl-F5**, **3**, **6** or **Ctrl-F5**, **1**, **1**, or F10 `.txt` | **F10**, Format Text (**F9** Code Page for the encoding) | All formatting | Files made for the tests. |
| Blue Screen Writer 51 code stream | .bsw | Yes | **Ctrl-F5**, **3**, **7**, or F10 `.bsw` | **F10**, Format BSW stream | Nothing | Files made for the tests. (Older versions used .wps, which Works uses too.) |
| PDF | .pdf | The text only | **Ctrl-F5**, **3**, **2** | **F10**, Format PDF | — (a PDF opens as text only) | See [Printing, View Document and PDF](Printing-View-Document-and-PDF); two PDF files saved by LibreOffice are read in the tests. |

### Formats the program only reads

A document from one of these formats is saved as a new `.docx` (or in your default save format); the old file is not changed.

| Format | Extensions | What comes in | How it was tested |
|---|---|---|---|
| Word 97–2003, Word 6 and Word 95 | .doc | Text, attributes, fonts, justification, page breaks, footnotes and endnotes, the main header and footer. Tables come in as text with tabs. A password-protected file is refused. | Several real files (some from the test collection of LibreOffice), and damaged files. |
| Word for DOS 4 to 6, Word for Windows 1 and 2 | .doc | Text and the formatting stored with it; styles are not used. | One Word 5.0 for DOS file, two Word for Windows files. |
| Word 2003 XML, Word flat XML | .xml | As a .docx; pictures are left out. | One file saved by LibreOffice. |
| WordPerfect 4.2 | .wp, none | Text, attributes, notes, headers and footers. | One real file. |
| WordPerfect for Macintosh 2 and 3 | .wpd and others | Text and the main format codes. | One real file (WordPerfect for Macintosh 2.1). |
| Microsoft Works 3 to 9 | .wps | Text, attributes, fonts, footnotes, headers and footers. | Real files of Works 3.0, 4.5, 5.0, 6.0 (empty) and three of the Works 7 word processor. |
| Windows Write | .wri | Text, attributes, fonts. | One Write 3.1 file and files made for the tests. |
| Ami Pro | .sam | Text, attributes, footnotes. Fonts, frames and fields are left out. | Only a file made for the tests (no description of the format exists). Never tried with a file from Ami Pro itself. |
| XyWrite III and III Plus | any | See [below](#xywrite). | Only files made for the tests. |
| WordStar 3 to 7 | .ws, .wsd, .ws7 and others | Text, bold, underline, italics, super- and subscript, page breaks, headers and footers. Other dot commands are left out. | Only files made for the tests. |
| AbiWord | .abw, .zabw | Text, attributes, tables, notes, headers and footers, styles, page size. | Three sample files. |
| Lotus 1-2-3, Quattro Pro | .wks, .wk1, .wk3, .wk4, .123, .wq1, .wq2, .wb1, .wb2 | Each sheet as a table: see [Spreadsheet files](#spreadsheet-files). | Only files made for the tests. |
| Excel 2 to 2003 | .xls | The same. | Files made for the tests, and one workbook saved by LibreOffice. |
| DIF, SYLK | .dif, .slk | The same (one sheet). | Only files made for the tests. |
| Excel 2007 and later, CSV | .xlsx, .csv | Only through **Ctrl-F5**, **5** Spreadsheet and as merge data: see [Spreadsheets](Spreadsheets). Shift-F10 opens them as text. | Only files made for the tests. |
| Outlook e-mails | .msg | The header lines and the text: see [below](#outlook-e-mails-pdf-and-text). | Two sample files of another project. |
| Anything else | | Opens as text: see [below](#anything-else). | |

Pictures in other formats (for graphics boxes) are listed in [Graphics](Graphics#older-picture-formats).

## Opening documents of other programs: the details

### Word documents (.docx)

This is what happens to a document that Word or LibreOffice made, or that was saved there after you wrote it here:

- **Indents** of a paragraph, its own or those of its style, become `[→Indent]` codes when they end at a tab stop (`[→Indent←]` when the right side is indented by the same amount). A first line that begins a half inch or more further left becomes `[←Mar Rel]`. Any other indent becomes `[L/R Mar]`, and the next paragraph gets its own margins back. A first line indent is `[First Ln Ind]`. Your own indents and margin changes come back as the codes they were: where the measures alone would not tell, a hidden bookmark (its name begins with `_bsw`) in front of the paragraph says so; Word lists it only with Hidden bookmarks switched on. List items keep the indents of the numbering.
- **Line spacing**, whether of the paragraph, its style, a table style or the document, becomes `[Ln Spacing]`: Word's single, 1.5 lines and double are 1, 1.5 and 2. Lines of an exact height become `[Ln Height]`; "at least" does too when it is more than the text needs, and is written back as an exact height. The space after a paragraph becomes `[Para Spacing]`, a multiple of our line height that gives the same room (8 points stay 8 points); in table cells it has no effect. The space before a paragraph is not read.
- **Sections** with another paper size, other margins, page numbers, headers or footers get the codes for them (`[Paper Sz/Typ]`, `[T/B Mar]`, `[L/R Mar]`, `[Pg Num]`, `[Header A]`, `[Footer A]`) where they begin; one that begins on an odd or even page gets `[Force:Odd]` or `[Force:Even]`.
- **A header or footer of its own on the first page** stands at the top of that page; the one for the other pages stands behind the first paragraph and begins on the next page. If the section starts with an even page and has headers for odd and even pages, that page prints neither.

The other way round, Word gets a new section where a page that begins with `[HPg]` has another header, footer or page number than the page before, or a `[Force]`, `[Suppress]`, `[Center Pg]` or `[Cntr Pgs]` code at its top. A header or footer code a few lines down the first page becomes a different first page. A header that changes on a page that the text itself runs on to, and margins at the top and bottom or a paper size that change inside the document, are kept for this program only: Word shows the first ones.

**Dates** (`[Date:…]`) are date fields in Word: Word works them out again in the language of the document. That is the language of its first `[Lang]` code; without one it is English, or German if the dates of this program are set to German. The same holds for OpenDocument files. A date or time field of Word that names no format of its own is shown the German way when the file is German.

### WordPerfect 5.1 files

A WordPerfect 4.2, 5.0 or 5.1 file comes in with all its codes. An overstrike comes in as its `[Ovrstk]` code, with the attribute codes inside it. Codes the program does not know are kept as they are and go back into the file unchanged when you save it as a 5.1 file again.

**Tables** come in as real tables, with their column widths, position, joined cells, line styles, shaded cells, and each cell's justification and attributes. Where 5.1 keeps two different lines on the same edge (the bottom line of one cell and the top line of the cell below), the line of the lower or right-hand cell is shown.

**Paragraph numbers and outlines** come in as `[Par Num Def]` and `[Par Num]` codes, an outline style of 5.1 as its open style codes (`[Open Style:Outline 1]` …) with the number inside. A definition can start a level at any number, or leave the numbers as they are (5.1 writes that when only the look of the numbers changes): then the numbers go on counting from the paragraph numbers before it, and a level starts at 1 again when the level above it counts. The Paragraph Number Definition screen shows the Starting Paragraph Number of such a definition as 1, as 5.1 does; a number typed there starts the numbers at that number.

**When you open a 5.1 file that WordPerfect 6 saved** (Save As, WordPerfect 5.1/5.2), the names of its fonts are read from the place where that program keeps them, and a `[Ftn Opt]` code stands at the top of a document with footnotes: WordPerfect 6 writes its footnote settings there.

### WordPerfect 6 files: what is read

A file of WordPerfect 6.0, 6.1 or 6.2 (and of the later versions, which use the same format) comes in with its text and its format:

- **Text and line format:** the four margins, line spacing, justification (full on all lines comes in as full), tab settings with every kind of tab and dot leaders, tabs and hard tabs, indent, centre, flush right and margin release, typeface and size changes, all attributes (bold to strikeout, redline, the relative sizes, superscript and subscript) and hidden text. The paragraph margins of 6.x (left and right margin adjustment) are added to the left and right margin; first line indent and paragraph spacing come in as codes of their own. Also a fixed line height, line numbering, hyphenation and its zone, the decimal/align character and the thousands separator, advance, language, overstrike, date codes, the file name code and the POSTNET bar code.
- **Page format:** the page number position, a new page number and the numbering method (numbers, letters, roman numerals), secondary page, chapter and volume numbers with their codes for a new number, one more, one less and the number in the text, the page number format and a formatted page number, force odd or even page, centre page and Center Pages, the room below headers and above footers, suppress for the current page (watermarks too), widow/orphan protection, conditional end of page, a paper size set further down in the text, subdivide page, double-sided printing, and Delay Codes with the codes they hold.
- **Headers, footers, watermarks, notes, comments:** headers A and B, footers A and B and watermarks A and B with their text, on every page, odd or even pages, and where one is switched off (a page number in them stays a page number); footnotes and endnotes with their text (their numbers are counted anew); comments; hard page breaks.
- **Columns and borders:** text columns (newspaper or parallel, the widths worked out from the margins) with their column breaks and column borders. Paragraph and page borders with the line style and colour of each side, the shadow of the border style, and the fill as a grey or as a shade of its colour.
- **Drop caps** with their height in lines and their options (number of characters or the first word, how far they stand in the margin, wrap, appearance).
- **Bookmarks** under their names (the QuickMark as a bookmark called QuickMark), and **hypertext links**: a jump to a bookmark in the same document points to that bookmark; a jump to another document names the file (and the bookmark in it).
- **Styles** keep their names: a paragraph or character style becomes `[Style On]` … `[Style Off]`, an open style `[Open Style]`, and the style list of the document names them with their descriptions. The codes a style gives stand in the text itself, as 6.x wrote them out, so the document looks as it did; the styles in the list are empty and can be filled in. An **outline** comes in as a paragraph number definition (the numbers of its eight levels) with a paragraph number at every numbered paragraph; a new paragraph number set in the outline (`[Para Num Set]` in 6.x) comes in as the number the definition starts with.
- **Counters** with their definitions (name, levels, numbering methods) and their codes (set, increase, decrease, method, display), for your own counters and for the five box counters.
- **Merge:** merge codes as merge commands of 6.x, and what the file is for a merge (form, data text, data table).
- **Document data:** the document summary (descriptive name, type, subject, author, typist, account, keywords, abstract), the redline method (all four) with its character, the initial font, and the document's initial codes, which become the initial format or stand as codes at the start of the text.
- **Graphics boxes:** figure, table, text, user and equation boxes (a button box as a user box with the Button style, an inline equation with its style, a watermark image box as a figure the text runs through), attached to a paragraph, a page, a character or a fixed place on the page, with their position, their width and height or an automatic size, how the text flows around them (which side, through, along the contour), where the contents sit in the box, and the caption options (side, position, inside or outside, width, rotation, offset). A text box keeps its text, an equation box the text of its equation, a caption its text with the box number, and a figure its picture: 6.x keeps pictures in its own graphics format of version 2, whose lines, polygons and curves are redrawn in their colours (a gradient becomes its first colour; pictures of dots and text inside a picture are not converted, and such a box shows its file name only).
- **Graphics lines**, horizontal and vertical, with their position, length, thickness, shading, line style and colour.
- **Tables:** column widths as they were set, fixed column widths, the table position (left, right, centre, full, or a set distance), header rows, row heights and the margins of single rows, cells joined across and down, and for each cell and column the justification, attributes and decimal alignment. Line styles come in side by side (single, double, dashed, dotted, thick, extra thick or none), together with the border and the default line of the whole table with their colours; a line style this program does not have is shown as the nearest one (two-line styles as double). Fill comes in as shading. As in the original program, the border of the table lies over the outer lines of the cells, and where two cells set different lines on the same edge, the line of the lower or right-hand cell is shown. The number type of a cell, a column or the whole table comes in with its options (digits, commas, negative numbers, currency symbol, rounding), and so do a locked cell, a cell that is ignored when calculating, and the vertical alignment of a cell. A formula comes in as a formula (cells, blocks, names, numbers, texts, the operators and those functions that take a few cells or numbers), with parentheses added where 6.x calculates in another order than plain left to right, so that it gives the same result here; the number that was typed into a cell with a number type is kept exactly. A table's own name and floating cells are read too. A table that has single lines everywhere is shown as an ordinary table, with the double frame.

**Not read from 6.x documents:**

- the border, fill and user box style of a single graphics box (the box options of its kind apply);
- the spacing and round corners of a paragraph or page border, and a shadow changed in the border code itself (the shadow of the border style is read); fill patterns and gradients (a fill comes in as a shade);
- in tables: cell margins, the colours of single cell lines and of fills (a fill comes in as grey), names of cells and blocks, the currency symbol and date format chosen for a number type, and formulas with one of the functions this program has not seen in a 6.2 file (lookup, financial functions with many arguments and some others): such a cell keeps the result it last showed;
- hypertext links that run a macro (the text stays);
- labels (the paper size comes in), block protect, kerning, word and letter spacing, and the underlining of spaces and tabs.

### Spreadsheet files

Lotus 1-2-3, Quattro Pro, Excel 2 to 2003, DIF and SYLK files open with Shift-F10 as a table, one table for every sheet that holds something, with the name of the sheet above it when there are several. A sheet with more than 32 columns comes in as text with tabs. .xlsx and CSV files open as text this way; bring them in with **Ctrl-F5**, **5**. To bring in only a part, or to keep a link to the file, also use **Ctrl-F5**, **5**: see [Spreadsheets](Spreadsheets).

### XyWrite

XyWrite files come in with their text, bold, underline, italic, superscript and subscript, centred, flush right and justified text, page breaks and footnotes. Other commands are left out, with what they hold.

### Other word processors

**The other word processors that WordPerfect 6.2 could convert** have no reader here: DisplayWrite and IBM DCA (RFT and FFT), MultiMate, Navy DIF, OfficeWriter, Professional Write, Sprint, Volkswriter, WordStar 2000 and WordPerfect Works. Such a file opens as text, as described under [Anything else](#anything-else). If you still have the program, save the file there as WordPerfect 5.1, RTF or plain text first.

### Outlook e-mails, PDF and text

**Outlook e-mails (.msg)** are shown with From, To, Date, Subject and the names of the attachments, followed by the message text.

**PDF files**: only the text is taken over, with its paragraphs and page breaks, not the layout. An encrypted PDF is refused.

**Plain text** is recognised in UTF-8, UTF-16, Windows-1252, DOS code pages 850/437, Windows-1251 (Cyrillic), and the Chinese, Japanese and Korean encodings GBK, Big5, Shift-JIS and EUC.

### Anything else

Any other file opens as text, like in Notepad. For program files or pictures you see the readable text inside them. Saving such a file always makes a new `.docx` next to it; the original is never changed.

Password-protected Word documents and WordPerfect 5.1 files ask for the password: see [2 Password](#2-password).

## Markdown documents (.md)

A Markdown file opens as a normal document and is saved back as Markdown:

- **Headings** (`#` to `######`) appear bold in six sizes; **lists** appear with bullets (•), numbers or check boxes (☐ ☒), nested by tabs; **block quotes** are indented; **code** is in Courier New; **links** keep their address (shown as `[Link:…]` in Reveal Codes); **tables** keep their column alignment; **footnotes** are real footnotes.
- A picture stays as the Markdown text `![description](file)`; it is not shown as a picture.
- Saving writes the file in one consistent Markdown style. The content stays the same, but the source text may look different from how it was typed by hand (bullets, spacing, line breaks).
- Markdown has no place for fonts, margins, tab settings, columns, headers and footers, pictures or joined table cells. When you save a document with such formatting as `.md`, the status line says so; keep a `.docx` copy if you need the formatting.
- Like Word documents, named `.md` files are saved automatically every few minutes.

## Ctrl-F5 Text In/Out

Press **Ctrl-F5**:

```
1 DOS Text; 2 Password; 3 Save As; 4 Comment; 5 Spreadsheet; 6 Revisions;
7 Document Info; 8 Link/Bookmark: 0
```

*6.2 interface: **Ctrl-F5** opens the same choices as the box Text In/Out, with the same numbers.*

### 1 DOS Text

1. **Save** — saves the document as plain text (Windows line ends), without any formatting. You are asked for the name; the current name with `.txt` is offered.
2. **Retrieve (CR/LF to [HRt])** — inserts a plain text file at the cursor; every line end becomes a hard return.
3. **Retrieve (CR/LF to [SRt] in HZone)** — inserts a plain text file and joins its lines into paragraphs, for text that was typed or saved with a line end at the end of every line (an e-mail, a text from an old program). A line end becomes a *soft* return, so the paragraph wraps to your margins, when the line reaches into the hyphenation zone: the last part of a line of your current margins (10 % of the line, or what Shift-F8, 1, 2 says). A line end stays a hard return when the line ends before that zone (the short last line of a paragraph, a heading, a line of a list), when a blank line follows, and for blank lines themselves. Lines are measured in characters at 10 per inch, as text files are.

### 2 Password

*6.2 interface: **F8** Password in the Save Document box (**F10**).*

1. **Add/Change** — type the password, then type it again at `Re-Enter Password:`. The next save writes the document **encrypted**, the same way Word does it. Word can open it with the same password, and so can Blue Screen Writer 51.
2. **Remove** — the next save writes the document without a password.

Word documents (.docx) and WordPerfect 5.1 files (.wp5) are saved with the password. When you open such a document, you are asked `Enter Password:`. A WordPerfect 6 file (.wpd) is written **without** the password, and the status line says so after saving. The other formats (OpenDocument, RTF, text and so on) are written without it.

**A password in a 5.1 file is weak.** A .wp5 file is protected the way WordPerfect 5.1 did it, so that WordPerfect can open it with the same password (capital and small letters count as the same; use plain letters and digits). Only the first 23 characters of the password count, as in WordPerfect. That method is from 1989 and easy to break: it keeps the file from casual readers only. For anything confidential, use a Word document. The protection was tried both ways with WordPerfect 6.2 for DOS: files protected here open there with their password, and 5.1 files that WordPerfect protected open here (short and long passwords, capitals, small letters and digits).

**Keep your passwords safe.** Without the password, nobody, including the program, can open an encrypted document.

### The default save format

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F1**, **3** Environment, **F** Default Save Format |
| 6.2 | **Shift-F1**, **3** Environment, **S** Default Save Format, or **Shift-F1** Setup in the Save Document box |

Normally a new document saved without an extension becomes a Word document. If you exchange files with people who use another program, choose another format: Word (.docx), WordPerfect 5.1 (.wp5), WordPerfect 6 (.wpd), OpenDocument (.odt), RTF (.rtf), Text (.txt) or Markdown (.md). That format is then used for names typed without an extension, and it is the name F10 offers for a document opened from a format the program does not write (for example an old .doc file). Keep in mind that only Word documents hold everything, and only Word and Markdown documents are saved automatically every few minutes; in the other formats the unsaved changes go to the recovery copy and the revision history instead (see [Safety](Safety-Undo-Recovery-and-Revisions)).

### 3 Save As

Saves a **copy** in another format. The document on the screen keeps its own name.

```
1 Word (.docx); 2 PDF; 3 OpenDocument (.odt); 4 RTF; 5 HTML (e-mail);
6 Text; 7 BSW stream (.bsw); 8 WordPerfect 5.1 (.wp5); 9 More: 0
```

*6.2 interface: **Ctrl-F5**, **3**, or **File**, **Save As**: the same list as the box Save As: Format. The Format list of the Save Document box (F10) offers the same formats.*

1. Choose the format. **9 More** shows three more formats: `1 Flat ODF (.fodt); 2 ODF Template (.ott); 3 WordPerfect 6 (.wpd)`.
2. For **6 Text**, choose the encoding: **1** UTF-8, **2** Windows-1252 (Western), **3** DOS 850, **4** Windows-1251 (Cyrillic). If some characters do not exist in the chosen encoding, they are written as `?` and the status line tells you how many.
3. Type the name at `Document to be saved:` (the current name with the new extension is offered) and press **Enter**.

Which format suits whom, and what each keeps, is in [Formats at a glance](#formats-at-a-glance). A PDF is made as described in [Printing, View Document and PDF](Printing-View-Document-and-PDF#making-a-pdf); HTML is meant for pasting into e-mails or web pages; the .bsw stream is a plain-text file with every code exactly, useful for troubleshooting.

#### OpenDocument and RTF files (.odt, .rtf)

Besides text, attributes, fonts, margins, tabs, headers, footers, notes and tables, these two formats keep, when saving and when opening:

- **print colour** (Ctrl-F8, 5);
- **headers and footers**, for every page or for odd and even pages, with the page number in them. There is one set for the whole document: a Header B on the same pages as Header A, headers that change in the text, page numbers that are set in the text, `[Force]`, `[Suppress]` and the centring of single pages are left out, and the status line names them after saving. A Word document keeps them;
- **line spacing**: from an RTF file in lines (single, 1.5, double) for the text and its tables; line heights in points, and line spacing inside its headers and notes, are not read;
- the **numbering of footnotes and endnotes**: numbers, letters or characters, the first number, and footnote numbers that start again on each page (RTF also footnotes right below the text). These settings hold for the whole document: the first `[Ftn Opt]` and `[End Opt]` code counts, and after opening they stand at the top;
- **paragraph borders** with their grey fill, and the **page border** (in OpenDocument one border for the whole document, with its fill; in RTF without a fill);
- **drop caps** (in OpenDocument always in the text, not in the margin);
- **paragraph numbers and outlines**: every `[Par Num Def]` is written as a list (its eight levels with their numbers, letters or roman numerals, what stands before and behind the number, the first number), every numbered paragraph as an item of it on its level. LibreOffice shows them as its own numbered lists and goes on numbering when you add items. When an OpenDocument file is opened, its lists (bullets too) come in as `[Par Num Def]` and `[Par Num:Auto]` codes, with a tab for each level before the number and an indent behind it, so the document can be edited as an outline and saved in any other format with its numbers. In an RTF file that is opened, the numbers of a list come in as the text they show. An OpenDocument list that continues an earlier one (`text:continue-list`, `text:continue-numbering`) goes on counting, also behind another list. So does a list of a Word document that is taken up again behind another list, text or a table (its lower levels start again where Word starts them), and the lists a paragraph style of Word brings (numbered headings, List Bullet) come in with their numbers, as do the lists in its footnotes, endnotes, headers and footers.
  The same holds for the part of a .docx that Word reads. What is no list item there is written as the text it shows, so nothing is lost: a number that stands behind text in its paragraph (`Article [Par Num]`), a second number in a paragraph, and the numbers in a footnote, endnote, header or footer. A definition that goes on counting (from a 5.1 file) becomes a list that starts with the number that comes next. Wherever the list written last would show another number than this program does (a number of a level above that the new list has not counted yet, a level that would start again in the wrong place, the number behind one written as text, an outline that skips a level), a further list begins in front of that number, starting with exactly the numbers it shows; so Word and LibreOffice show the numbers this program shows (checked in LibreOffice). An ordinary outline stays one list. A number of 65,535 or more that would need a list of its own is written as the text it shows.
  Three things these programs count differently, and the numbers then differ when their files are opened here: an outline that **skips a level** in the middle of a list, or an OpenDocument list that begins two or more levels below its first (a third-level number right under a first-level one: LibreOffice counts the missing level as an item, so its next second-level number is one higher there than here; Word was not tried; files saved here do not depend on it); an OpenDocument item whose number is set to **0** (it comes in as 1: paragraph numbers start at 1); and numbers **above 100,000**, which are read as 100,000.

Not kept: watermarks, the characters chosen for footnote marks (`*`, `*+`), the styles of note numbers, the separator line, the "continued" message, borders that are not on all four sides. This was checked with LibreOffice: it shows the colour, the note numbers, the borders and the drop cap of files saved here, and its own files come in with the same codes.

#### WordPerfect 5.1 files (.wp5)

Choice **8** writes a WordPerfect 5.1 document, the format of WordPerfect 5.1 for DOS, which WordPerfect for Windows and LibreOffice also read. The files were checked in WordPerfect itself: documents with every kind of code in the list below were opened in WordPerfect 6.2 for DOS, which reads 5.1 files, and its Reveal Codes showed the codes that were written; the same documents, saved again by WordPerfect in 5.1 format, came back with the same values. (WordPerfect 5.1 itself was not available to run. Please report a file that it does not open correctly.) Use it to give a document to somebody who works with one of these programs. Keep your own copy as a Word document (.docx), because a 5.1 file cannot hold everything, above all not the features that came with WordPerfect 6.

**Kept:**

- the text, with all characters of the WordPerfect character sets (accented letters, Greek, Cyrillic, symbols, box-drawing characters);
- hard returns, hard pages, tabs, indents, margin release, centre, flush right, hard spaces and hyphens;
- all Font attributes (bold, underline, italics, the sizes and so on) and fonts with their size;
- margins, justification, line spacing, tab settings, paper size, page numbering, suppress, centre page, widow/orphan protection, hyphenation, word and letter spacing, kerning, underlining of spaces and tabs, block protect, labels, printer commands and the other Format codes of 5.1;
- print colour (Ctrl-F8, 5);
- headers, footers, footnotes and endnotes, with the footnote and endnote options, new note numbers and endnote placement;
- tables: column widths, joined cells, the justification and attributes of cells and columns, decimal alignment, row heights, the table position, header rows, lines and shading;
- text columns, graphics lines, graphics boxes with their text and captions, WPG pictures;
- paragraph numbers and their definitions (`[Par Num]`, `[Par Num Def]`): the look of the eight levels, the number each level starts with, a definition that goes on counting. WordPerfect 5.1 shows the same numbers and counts on from them (checked in WordPerfect 5.1). A level of 5.1 has one character before its number and one behind it, and a level that hangs on the one before repeats that one whole: a list with a pattern 5.1 cannot hold (`Sec 1:`, `C1` with `1.1` below it; such lists come from Word and OpenDocument files) is written with its numbers as text, so the 5.1 file shows the right characters, and the list of what was not kept names it: `paragraph numbers of a list 5.1 cannot hold (written as text)`. The four formats of the Define screen are always held, with any starting number. Outline styles are written as the codes they contain, like other styles;
- comments, date codes, merge codes of 5.1, Mark Text codes (index, lists, table of contents, cross-references);
- overstrikes, with the attribute codes inside them (checked: WordPerfect 6.2 shows `[Ovrstk:[Subscpt On][Bold On].[Bold Off][Subscpt Off]H]` for the H with a dot below);
- the document summary, the document initial codes and the password;
- codes of an opened WordPerfect 5.1 file that the program does not know. They go back into the file unchanged.

**Changed:**

- **Styles** are written as the codes they contain. The style names are lost.
- **Tracked changes**: inserted text is written as redline, deleted text as strikeout.
- **Pictures** that are not WPG graphics (PNG, JPEG): the box and its caption are kept, with the file name. The picture itself is not in the file.
- **Equations**: the equation text is kept. WordPerfect shows the equation after you edit it there.
- **Fonts**: WordPerfect chooses the nearest font of its own printer.
- **Written as something near:** paragraph margin adjustments as left and right margins; Full, All Lines justification as Full; balanced newspaper columns as newspaper columns; a box at a fixed place on the page as a page box at a set position; the text flow of a box on one side, both sides, neither side or along the contour as plain wrapping; graphics lines with a line style, colour or spacing as plain lines; a decimal alignment set as a distance as two digits; counters and file name codes as the text they show; number types of table cells as the numbers they show; cross-references to secondary page, chapter and volume numbers as text.
- A character that WordPerfect does not have is written as its base letter, or as `?`.

**Not kept:**

- from WordPerfect 6: watermarks, hidden text, paragraph, page and column borders and border options, drop caps, first line indent, paragraph spacing, end of centring, the character of a dot leader, subdivided pages, delayed codes, double-sided printing, binding width, number forms (Num Form), Center Pages for every page (Center Page of one page is kept), suppress for watermarks, the distance between header or footer and text, page numbering in letters or capital roman numerals, increasing and decreasing the page number, secondary page, chapter and volume numbers, POSTNET bar codes, counter settings, box styles and the borders, fills, shadows, round corners, caption and content options and position offsets of single boxes, brightness, contrast and fill of pictures, merge commands 5.1 does not have;
- in tables: formulas and floating cells (the results stay), names of cells, locked and ignored cells, vertical alignment in cells, colours and styles of lines and fills, the default line, border and fill of a whole table, fixed column widths, margins of single rows;
- hyperlinks and bookmarks (the text stays), spreadsheet links (the text stays), math definitions;
- the redline method and the merge file kind (form, data file or data table). The status line names both among the things not kept.

After saving, the status line names what was not kept, for example `Saved LETTER.wp5 — not kept: hyperlinks (the text is kept) ×2`.

WordPerfect works out line ends and page ends again when it opens the file. They can fall in other places than here, because it uses the fonts of its own printer.

#### WordPerfect 6 files (.wpd)

**9 More**, then **3**, writes a WordPerfect 6 document: the format of WordPerfect 6.0, 6.1 and 6.2 for DOS, which WordPerfect for Windows 6 and all later versions and LibreOffice also read. A name typed with the extension `.wpd` or `.wp6` at F10 is saved in this format too. Keep your own copy as a Word document (.docx), because a WordPerfect 6 file cannot hold everything either.

The files were checked in WordPerfect 6.2 for DOS itself: every kind of code in the list below was opened there and looked at in Reveal Codes, and the files WordPerfect saved again were compared with the ones written here. Merge forms written here were merged in WordPerfect 6.2 and gave the same results as here. The files were also opened in LibreOffice. They were not tried in WordPerfect for Windows.

**Kept:**

- the text, with all characters of the WordPerfect character sets;
- hard returns, hard pages, tabs and hard tabs of every kind, indents, margin release, centre, flush right, hard spaces, hyphens and soft hyphens;
- all Font attributes, hidden text, and fonts with their size;
- margins, paragraph margins, first line indent, paragraph spacing, justification, line spacing, line height, tab settings, paper size, page numbering and new page numbers with their numbering method, secondary page, chapter and volume numbers, the page number format, the numbers in the text, suppress (watermarks too), centre page and Center Pages, the room below headers and above footers, force odd or even page, widow/orphan protection, conditional end of page, hyphenation and its zone, line numbering, advance, the decimal character, language, overstrike, double-sided printing, subdivided pages and delayed codes;
- headers, footers and watermarks, footnotes and endnotes, comments, bookmarks and hypertext links, date codes;
- tables: column widths, fixed column widths, the table position, header rows, row heights and the margins of single rows, cells joined across and down, the justification, attributes and decimal alignment of cells and columns, lines and shading, the default line and border of the table, number types of cells, columns and the table, numbers typed into cells, locked and ignored cells, vertical alignment, the name of the table, and formulas (cells, blocks, names, numbers, texts, the operators and the functions WordPerfect 6 has under the same name); floating cells;
- counters with their definitions and codes (your own and the five box counters), the file name code, the POSTNET bar code;
- merge codes, written as the merge commands of WordPerfect 6, and what the file is for a merge (form, data text, data table);
- text columns with their column breaks, paragraph and page borders (each side with its line style and colour, the shadow, a grey fill), drop caps with their options (the number of characters or the first word, the height, the percent in the margin, wrap, appearance), graphics lines with their line style and colour, graphics boxes of all five kinds with their position, size, text flow, contents position, text, caption and caption options, the Button, Inline Equation and Watermark styles, and equations as their text;
- the document summary, the redline method with its character, and the initial format (see Changed).

**Changed:**

- **Styles** are written as the codes they contain, **paragraph numbers** as plain text.
- The paper size, margins, justification, line spacing and tabs a document starts with are written into the document's initial codes style, where WordPerfect 6 keeps them. **Document initial codes** of your own are written as codes at the top of the text.
- **Tracked changes**: inserted text is written as redline, deleted text as strikeout.
- **Formulas**: WordPerfect 6 calculates powers first, then multiplication and division, then addition. Parentheses are written where a formula here groups its numbers otherwise, so it gives the same result there.
- **Lines of a table**: a line that was set for one cell is written for both cells it runs between. The table keeps its double border; if a line on the edge of the table was changed, the table is written without a border and the outer cells carry their outer lines. Colours of single cell lines and fills, and line and fill styles of your own, are written as the nearest line and a grey shading.
- **Borders**: fill patterns, gradients and fill colours are written as grey; column borders as one line style, without colours and shadows.
- **Pictures**: the box and its caption are kept, with the file name. The picture itself is not in the file. A box style of your own is written as the box style of its kind.
- **Text columns** start at the left margin in WordPerfect 6.
- **Labels**: the paper size is kept, the labels are not.
- **Fonts**: WordPerfect chooses the nearest font of its own printer. Without a printer selected, WordPerfect 6 for DOS ignores the paper size.
- A date code keeps its format; a cross-reference as the text it shows; a dot leader in front of flush right text is not kept; a hard hyphen is read back as an ordinary hyphen.
- A character that WordPerfect does not have is written as its base letter, or as `?`.

**Not kept:** the password (the file is not protected), Mark Text codes (tables of contents, lists, index), math columns, outline mode, spreadsheet links (the text stays), formulas with a function WordPerfect 6 does not have under that name and the 5.1 operators `+ = *` for totals (the results stay), names of table cells, box options and new box numbers, the border and fill of a single box, the counter and position offsets of boxes, brightness, contrast and fill of pictures, round corners and spacing of borders, round corners and shadow of a table border, fill patterns, gradients and colours of a whole table, the spacing of graphics lines, the font of a drop cap, number forms, footnote and endnote options and endnote placement, border options, word and letter spacing, kerning, leading and justification limits, baseline placement, underlining of spaces and tabs, printer commands, binding width, print colour, block protect, merge commands that WordPerfect 6 does not have (some 5.1 commands such as `{CASE}` and `{MID}`), page breaks inside a table, table columns beyond the 64th.

After saving, the status line names what was not kept, as for a 5.1 file.

WordPerfect works out line ends, page ends and the place of every tab again when it opens the file.

### 4 to 8

- **4 Comment** — see [Track Changes and Comments](Track-Changes-and-Comments).
- **5 Spreadsheet** — see [Spreadsheets](Spreadsheets).
- **6 Revisions** — see [Safety: Undo, Recovery and Revisions](Safety-Undo-Recovery-and-Revisions). *6.2 interface: also **File**, **Compare Documents**, **Revisions**; 5.1 menu bar: **File**, **Revisions**.*
- **7 Document Info** and **8 Link/Bookmark** — see [Document Information](Document-Information).

## Network drives

Documents on mapped drives (S:, T:…) and on `\\server\share\...` paths can be opened, saved and listed like local files. Saving writes a temporary file first and then replaces the old file, so an interrupted network connection cannot leave a half-written document. Some network shares do not allow this; the program then falls back to writing the file directly.

## Two programs, one file

If a document was changed by another program (for example in Word) since you last saved it here, the program notices when you open it, keeps the outside version as its own revision, and shows `Note: changed by another program since last saved here — revision kept`.

