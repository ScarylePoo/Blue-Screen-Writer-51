# Blue Screen Writer 51 — What Is New

This guide is for someone who has used WordPerfect 5.1 for DOS for years, most recently inside vDos or DOSBox.

Blue Screen Writer 51 works the way you are used to: the same blue screen, the same function keys, the same menus, and Reveal Codes. Your fingers do not have to learn anything new. Everything in this guide is **extra**. You can ignore all of it and simply keep working as before.

Version 2 added many things from the later WordPerfect 6. They show as extra choices on **letters** in some menus. No 5.1 key and no 5.1 number has changed, and section 12 tells you how to hide them if you want the menus exactly as they were.

It is a real Windows program, not an emulator. That means:

- no more vDos window, no more "drive C: is a folder somewhere";
- no more 8-character file names;
- printing goes straight to your Windows printer;
- copy and paste work with other Windows programs.

**Note on the keyboard:** the program uses the *Alternate keyboard* that you know: **F1 = Help**, **Esc = Cancel / Undelete**, **F3 = Repeat**. To change this, go to Shift-F1 Setup, 3 Environment, 9 Alternate Keyboard.

## 1. Starting the program

Double-click **bsw51.exe** in the folder *Blue Screen Writer 51*. Keep the folders *dict*, *thes*, *hyph* and *WPM* next to it. They hold the dictionaries, the thesaurus, hyphenation and your macros.

### Opening documents by double-clicking them in Windows

You can make Windows open documents in Blue Screen Writer 51 when you double-click them in Explorer or in an e-mail.

1. Press **Shift-F1** (Setup), then **7** (Windows: open .docx/.wpd… files), then **1** (Register and choose as default).
2. The Windows "Default apps" window opens. Choose *Blue Screen Writer 51* for .docx, .doc and any other types you want.

To undo this, use Shift-F1, 7, 2.

### The window

You can make the window as large as you like, or maximise it. The letters are large and clear, like the old full screen: 80 columns fill the window.

- **Ctrl + Shift + minus**: smaller letters. You see more of the line; the page gets margins and is centred.
- **Ctrl + =**: larger letters again.
- **Ctrl + 0**: back to normal.
- **Ctrl + mouse wheel**: does the same as these keys.

To choose a fixed screen size, go to Shift-F1, 2 Display, 5 Screen Size. The choices are large letters, whole page, or the classic 80 x 25.

## 2. Files and folders

### Long names, spaces and network drives

File names can be as long as you like and can contain spaces, umlauts and accents, for example *Übersetzung Vertrag Müller 2026.docx*.

Folders work the same way: *Documents*, *Desktop*, mapped network drives such as *S:*, and network paths such as *\\\\server\\share\\Translations* all work.

**F5 List Files** shows full names, with their dates and sizes. The keys are the ones you know (1 Retrieve, 3 Move/Rename, 6 Look, and so on). Long names are shown in full.

**Home directory:** set your usual folder in Shift-F1, 6 Location of Files, 7 Documents. F5 then always suggests that folder, even after you looked somewhere else. Edit the path to look elsewhere just this once; typing **=** in F5 changes the home directory.

### Retrieving recent documents

Press **Shift-F10** (Retrieve). At *Document to be retrieved:* press the **Up arrow**. It goes through the last 9 documents you used. Press Enter to open the one shown.

### Which documents can be opened

Shift-F10 and F5 open almost any word-processor file:

- **Word**: .docx, .doc, also old Word for DOS and Word 2 files;
- **your old WordPerfect files**: 4.2, 5.0, 5.1 and later versions (.wp, .wp5, .wpd and files without an extension);
- **OpenOffice / LibreOffice** (.odt), **RTF**, **HTML**, plain text in any encoding;
- WordStar, Works, Write, Ami Pro, AbiWord, Markdown, and the text of PDF files;
- **Outlook e-mails (.msg)**: shown with From, To, Date, Subject and the names of attachments, followed by the message.

And like Notepad, it opens **any other file** too: whatever it does not recognise is shown as plain text (for program files or pictures: the readable text inside them). Saving such a file always makes a new .docx next to it; the original is never changed.

### Saving: documents are now Word files

**F10** (Save) and **F7** (Exit) save your document as a **Word document (.docx)**. That has big advantages:

- your clients can open it directly in Word, LibreOffice or on a phone;
- you can open .docx files that clients send you, and send them back;
- everything you do here is kept: Reveal Codes, styles, tables, footnotes, headers, pictures and so on.

If you open an old Word file (for example *LETTER.DOC*) or a WordPerfect file without the ending .wp5 and press F10, the program offers the same name ending in **.docx** (*LETTER.docx*). The old file stays untouched next to it.

A file whose name ends in **.wp5** (WordPerfect 5.1) or **.wpd** (WordPerfect 6) is different: F10 keeps it as a WordPerfect file, so you can go on exchanging it with people who use WordPerfect. Before it replaces the file, the program tells you what such a file cannot keep.

### Saving in other formats

Press **Ctrl-F5** (Text In/Out), then **3 Save As**. Choose:

1. Word (.docx)
2. PDF, which is good for sending invoices and finished translations
3. OpenDocument (.odt)
4. RTF
5. HTML (for e-mail)
6. Text, with a choice of encoding: UTF-8, Windows-1252, DOS 850 or Windows-1251 Cyrillic
7. BSW stream, a text file with every code, for troubleshooting
8. **WordPerfect 5.1 (.wp5)**, for people who still work with WordPerfect
9. More: two OpenDocument variants and **WordPerfect 6 (.wpd)**

You can also simply type a name with the ending you want at F10, for example *Letter.wp5* or *Letter.rtf*. (A PDF is always made with choice 2.)

If you always exchange files with WordPerfect users, Shift-F1, 3 Environment, F Default Save Format makes WordPerfect 5.1 or 6 the format of every new document. Keep in mind that a WordPerfect file cannot hold everything, and that only Word documents are saved automatically.

Ctrl-F5, **1 DOS Text** still works as before.

### Password

Ctrl-F5, **2 Password** locks a document with a password. A Word file is then encrypted the same way Word does it. Word can open it too, with the same password.

A .wp5 file is locked the way WordPerfect 5.1 did it, so that WordPerfect opens it with the same password. That old method is weak: it keeps out casual readers only. (Version 1.7.0 wrote these passwords in a way WordPerfect did not accept. Such files still open here; save them again and they are right.) A WordPerfect 6 file is written without a password.

## 3. Nothing gets lost any more

### Undo and Redo

- **Ctrl-Z** takes back the last change. Press it again to go further back, many steps.
- **Ctrl-Y** puts it back again.

The classic **Esc** Undelete still works as before.

### Automatic recovery copy (power cut, crash)

While you work, the program quietly makes a safe copy of your unsaved work **every 30 seconds**. If the computer crashes or the power goes out, the next time you start the program it asks whether you want to recover the document. Answer **Y**, and you continue where you stopped (at most 30 seconds are lost).

### Automatic saving

A document that already has a name is saved to its own file automatically **every 5 minutes**. You can change the number of minutes, or set it to 0 to switch automatic saving off, in Shift-F1, 3 Environment, 1 Backup Options.

### Revisions: every saved version is kept

Every time a document is saved, by you or automatically, the previous version is kept.

Press **Ctrl-F5**, then **6 Revisions**. You see a list with the date, time and number of words of each saved version. Move with the arrow keys to the version you want, then:

1. **Look**: read that version.
2. **Retrieve as new document**: open it next to your current text, for example to copy a paragraph back.
3. **Compare with current**: shows what changed between that version and now.
4. **Restore**: puts that version on the screen in place of your current text (it asks first). Nothing is lost: all newer saved versions stay in the list, and Ctrl-Z undoes it.

This history is kept **even when the document is edited in Word in between**. The changes made outside are recorded as their own version.

## 4. Track changes (like in Word)

When a client sends a Word document with tracked changes, or wants to see your corrections, use Track Changes.

Press **Alt-F5** (Mark Text), then **7 Track Changes**:

1. **Track On/Off**: from now on, everything you type is marked as inserted and everything you delete is marked as deleted, instead of disappearing.
2. **Next Change**: jumps to the next change.
3. **Accept** / 4. **Reject**: decides one change.
5. **Accept All** / 6. **Reject All**.
7. **Compare with Disk Document**: marks everything that is different from the saved file.

While tracking is on, the status line shows **[Track]**. Inserted text is shown underlined in colour, and deleted text is struck through. In Reveal Codes you see codes like **[INS:name date]** and **[DEL:...]**.

Word shows these changes as normal Word tracked changes, and the changes clients make in Word appear here the same way.

## 5. Spelling and languages

### Spell check as you type

Misspelled words get a **red wavy underline** on the screen while you type. This is never printed.

The program **recognises the language of each paragraph by itself**: German, English, French, Italian, Spanish, Russian and Arabic. A Russian sentence in a German letter, or an English paragraph in a French document, is checked in its own language. All-capital abbreviations (ICAO, EU, OACI) are not marked.

**Ctrl-F2** (Spell) works as before. It also switches language paragraph by paragraph. If you choose a language yourself in its menu, it uses that language for the whole document.

Thesaurus (**Alt-F1**) also exists for these languages, and hyphenation for all except Arabic.

### Arabic (right to left)

Arabic text is shown the way it is read: from right to left, with the letters joined. A paragraph that starts in Arabic is set against the right margin; an Arabic name inside an English or German sentence simply reads right to left within the line. Numbers and Latin words inside Arabic text stay left to right. Type Arabic with the Windows Arabic keyboard (add it in Windows Settings, Time & Language, Language; switch with Windows key + Space).

Good to know:

- the cursor keys move through the text in the order it was typed: in Arabic, Right arrow moves to the next letter, which is on its left on the screen;
- **Reveal Codes** shows the text in typed order with the letters unjoined, just as it shows all other codes;
- Word, LibreOffice and printing show Arabic paragraphs right to left as well;
- Hebrew is shown right to left too; for Hebrew spelling, a Hebrew dictionary can be added to the *dict* folder.

### Chinese, Japanese and Korean

Chinese, Japanese and Korean documents open, show and print correctly. Each of these characters takes two columns on the blue screen, as on a real Asian DOS screen. Lines break between characters (there are no spaces), and never before a closing mark such as 。 or 」. Korean breaks at spaces.

- The fonts come from Windows: Microsoft YaHei for Chinese, Yu Gothic for Japanese, Malgun Gothic for Korean. A paragraph that contains Japanese kana is shown with the Japanese font.
- When a document contains these characters, the screen uses a few more columns so that whole lines stay visible; the letters get only a little smaller. Ctrl + = and Ctrl + Shift + minus still work as usual.
- To type Chinese or Japanese, add the language in Windows (Settings, Time & Language, Language) and switch with Windows key + Space. The input method's word list appears right next to the cursor; the text being composed is shown underlined until you confirm it.
- Document Info counts every Chinese or Japanese character as one word, as Word does.
- Old Chinese, Japanese and Korean text files (GBK, Big5, Shift-JIS, EUC) are recognised automatically.
- There is no spell checking for these languages; their words are never underlined.

### Typing aids

Shift-F1, 3 Environment, **T Typing Aids** has these settings, and each can be switched on or off:

- **Smart Quotes**: typing " gives the correct quotation marks for the language of the paragraph: „German", "English", « French », «Italian».
- **Spell Check As You Type**: the red underline.
- **Autocorrect**: fixes common typing errors automatically. You can add your own wrong word and its correction ("Add to Autocorrect List").

### Accents and Cyrillic

You can type with your normal Windows keyboard, including the German, Russian or any other Windows keyboard layout. The classic **Ctrl-2** / **Ctrl-V** Compose also still works (for example Ctrl-2, a, " gives ä).

## 6. Mouse (optional)

You never need the mouse. But if you want it:

- **Click** puts the cursor there.
- **Drag** marks a Block.
- **Double-click** selects a word.
- **Mouse wheel** scrolls.
- **Right mouse button** or **Alt + =** opens the **pull-down menu bar** at the top (File, Edit, Search, Layout, Mark, Tools, Font, Graphics, Help), just like the menus of WordPerfect 5.1. Choose with the mouse, or with the arrow keys and Enter.
- In **F5 List Files**: click selects a file, and double-click opens it.
- In menus: click a choice.

## 7. Working together with other Windows programs

### Copy and paste

- **Ctrl-Ins**: copies the marked Block to the Windows clipboard.
- **Shift-Del**: cuts it.
- **Shift-Ins**: pastes text from any Windows program, such as an e-mail, a web page or Word.
- **Ctrl-V** (or Shift-Ins) where a file name is asked for (F5, F10, Shift-F10): pastes a path copied in Windows Explorer.

The classic Ctrl-F4 Move/Copy still works inside the program.

### Two documents, or up to nine

**Shift-F3** switches between Doc 1 and Doc 2, as before. Doc 2 has its own screen colour, so you always know where you are.

New: if two are not enough, there are nine. Press **Home**, then a number **1** to **9**, to go to that document; **Home**, **Shift-F3** shows a list of all of them. Shift-F3 keeps switching between the document you are in and the one you were in before.

**Ctrl-F3, 1 Window** shows both at once, one above the other.

## 8. Printing and PDF

**Shift-F7** (Print) works as before, but it prints to **any Windows printer**. Choose the printer with **S Select Printer**.

**6 View Document** shows the page exactly as it will be printed, with real fonts and pictures. Choose 1 = 100 %, 2 = 200 %, 3 = Full Page or 4 = Facing Pages; it opens in the view you left it in, an enlarged page at the part you were working on. Ctrl-+ and Ctrl-- zoom in and out step by step, and Up and Down scroll on from one page to the next. When you leave, the cursor is on the page you were looking at, and the screen shows that page from its top (or, on an enlarged page, the part you were looking at).

To make a **PDF**, use Ctrl-F5, 3 Save As, 2 PDF, or choose "Microsoft Print to PDF" as the printer. If that Windows printer is missing, the program writes the PDF itself.

On **Linux**, Shift-F7 prints through the system's print queues (CUPS), and PDF files are written by the program itself. Printing on Linux has not yet been tried on a real print queue.

On a **Mac**, Shift-F7 prints to any printer set up in System Settings. The last entry under **S Select Printer** is **macOS: PDF to Desktop**: printing then saves a PDF on your Desktop, named after the document. It never replaces a file (a second copy is called "Letter 2.pdf"), and it writes one file whatever the Number of Copies. Ctrl-F5, 3 Save As, 2 PDF works too.

### Fonts

**Ctrl-F8** (Font) offers all the fonts installed in Windows, such as Times New Roman, Arial or Garamond. Your old WordPerfect font names are translated to the matching Windows font automatically.

### Pictures

**Alt-F9** (Graphics) works as before. Besides the old .WPG pictures you can now use **PNG, JPEG, BMP and GIF** pictures from your camera or from the internet.

## 9. New things for your work as a translator

### Document information: words, lines, invoice amount

Press **Ctrl-F5, 7 Document Info**. It shows:

- words;
- characters with and without spaces;
- **standard lines** (55 characters, which you can change);
- standard pages;
- when you enter your price per line, **the invoice amount**.

To count only a part, copy it into an empty document (Ctrl-Ins, Shift-F3, Shift-Ins) and count there.

### Spreadsheets: Excel, CSV and the old formats

**Ctrl-F5, 5 Spreadsheet** works as in 5.1, but now reads **Excel (.xlsx and .xls)** and **CSV** files, and the old Lotus 1-2-3, Quattro Pro and DIF files. Choose 1 Import (copy the numbers in once) or 2 Create Link (they can be refreshed later with 4 Link Options, Update All Links). At *Range* you can give cells such as *A1:D10* or a sheet name; leave it empty for the whole first sheet. The data arrives as a table.

### Comments

**Ctrl-F5, 4 Comment** still creates comments, as before. Comments are exchanged with Word: comments a client writes in Word appear here, and yours appear in Word.

### Links and bookmarks

**Ctrl-F5, 8 Link/Bookmark** creates hyperlinks (web addresses, e-mail) and bookmarks, and jumps to them.

## 10. Your macros and keyboards

Your old macros (.WPM files) work: **Alt-F10** and your **Alt-letter** macros run as before. Ctrl-F10 records new ones, and **Home, Ctrl-F10** opens the macro editor. The program also plays the macros of WordPerfect 6, which are written as commands; you only meet them if you ask for them (manual: *WordPerfect 6 Macros*).

Your keyboard files (.WPK) are chosen in Shift-F1, **5 Keyboard Layout**.

## 11. Where things are kept

- **Settings, recovery copies and revisions**: in the folder *%APPDATA%\Blue Screen Writer 51*. Type this into the Windows Explorer address bar to get there, or press Shift-F1, 6, 8, which opens the folder on any system.
- **Your documents**: wherever you save them.

## 12. Extras from WordPerfect 6

WordPerfect 6 for DOS had many things that 5.1 did not. Nearly all of them are here too. **None of them changes a 5.1 key or a 5.1 menu number.** In the 5.1 menus they sit on letters below the numbered choices, or as one more number at the end of a menu line (for example *6 Other* on the Font menu). If you never press them, everything is as before.

**If you would rather not see them:** press Shift-F1, 2 Display, **X**, **2** Hidden. The menus then show exactly what 5.1 showed. X, 1 brings the extras back.

Three things work without a menu and are therefore always there: **Shift with an arrow key** now starts a Block (before, it moved the cursor like the arrow alone), and the keys **Ctrl-Q**, **Ctrl-F** and **Ctrl-O**, which did nothing before, now do what the list below says.

**Writing and marking**

- **Shift with a cursor key** blocks text. A cursor key without Shift ends the block.
- **Ctrl-Q** sets a QuickMark where you are; **Ctrl-F** brings you back to it.
- **Double-click a code** in Reveal Codes to change it.
- Two options in Shift-F1, 3: typing can **replace the blocked text** (R), and Block can **stay on** after you format the text (L).

**Formatting**

- **Watermarks** (Shift-F8, 2, W): grey text behind the page, for example DRAFT.
- **Borders and fills** around paragraphs and pages (Alt-F9, 7).
- **Drop caps** and **hidden text** (Ctrl-F8, 6).
- **Make It Fit** (Shift-F8, M): squeeze or stretch the document to a number of pages.
- **QuickFormat** (Shift-F8, Q): copy the format of one piece of text to others.
- **Envelope** (Shift-F8, 2, E): an envelope for the letter on the screen.
- **Subdivide Page**, **Delay Codes**, **Double-sided Printing** (Shift-F8, 2, V, D, L) and **Booklet** (Shift-F7, O).
- **Paragraph margins** and spacing (Shift-F8, 1, P), **chapter and volume numbers** (Shift-F8, 2, 6), **counters**, a **bar code** and the **file name** in the text (Shift-F8, 4, N, R, F).
- **Balanced columns** (Alt-F7, 1, 3, 1, 4) and **borders between columns** (Alt-F9, 7, 3).

**Tables**

- More than a hundred **functions** in formulas (SUM, AVE, IF, PMT, DATE, LOOKUP …), **names** for cells, references to other tables, **Fill** (in Table Edit: 5 Math, then 7, 8, 9), and **floating cells** in ordinary text (Alt-F7, 3, 5).
- **Number types** (currency, percent, dates), locked cells, vertical alignment, attributes of cells and columns, row height (in Table Edit: 2 Format).
- Widening a column with Ctrl-Right takes the room from the columns to its right, as in WordPerfect.
- Formulas are still worked out from left to right, as in 5.1. Shift-F1, O, F changes that to "multiplication first", as in WordPerfect 6 and in spreadsheets.

**Files**

- **QuickFinder** in F5 List Files (F4): search for words in all documents of a folder at once, with an index or without one. **QuickList** (F6): names for the folders you use often.
- **Templates** (menu bar, File, Template): model documents that open as new, unnamed documents.
- **WordPerfect 6 files** are opened with nearly everything in them, and can be saved (see section 2).

**The screen**

- **Page Mode** (Ctrl-F3, 4): you write on the real page, with the real fonts, as it will print. Ctrl-F3, 4 again goes back to the blue screen.
- **Graphics Mode** (Ctrl-F3, 5): the real fonts, large, without the page around them. A line shows where a page ends. Ctrl-F3, 4 goes back.
- A **ruler**, **scroll bars**, **Button Bars** of your own and a **Ribbon** for the mouse (Shift-F1, 2).
- **Outline Edit** (Ctrl-O) and the **Outline Bar**: move whole sections of an outline up and down, change their level, and show only the headings. What is folded away is not deleted and is always saved and printed.

**Help for beginners** (menu bar, Alt + =, Help)

- **How Do I** lists everyday tasks and presses the keys for you.
- **Coaches** teach a task step by step in your own document: Ctrl-S shows a step, Ctrl-N goes on, Ctrl-E ends.

**Grammar checking** (Ctrl-F2, G) works if the free program LanguageTool is installed on the computer. It could not yet be tried with a real LanguageTool. See the manual, *Spelling, Thesaurus and Languages*.

**Merge.** Your 5.1 merges work as before. The merge of WordPerfect 6 is there too: named fields, data in a table, and a Run Merge screen with more choices (Ctrl-F9, R).

**The 6.2 interface** (Shift-F1, 2, I, 2): the menus appear as dialog boxes over the document, laid out and numbered as in WordPerfect 6.2, with its menu bar always on top. This is for people who learned 6.2. The 5.1 menus stay the standard; Shift-F1, 2, I, 1 brings them back. Macros that press menu numbers belong to the interface they were recorded in: your 5.1 macros need the 5.1 menus.

**Work Like** (Shift-F1, O): WordPerfect 5.1 and 6.2 do ten things in two different ways, for example what Ctrl-B means, how a macro is recorded, whether 1+2*2 is 6 or 5, and whether a header takes the margins in front of it. This screen has one line for each. The program starts with every line set the 5.1 way, so you need not go there. If something ever behaves like 6.2 and you want 5.1 back: Shift-F1, O, 1, Y.

Each of these is described in the manual. Start with the pages *What Is New in Version 2* and *Two Interfaces, One Program*.

## Quick reference: the new keys

- **Ctrl-Z / Ctrl-Y**: Undo / Redo
- **Ctrl-Ins / Shift-Del / Shift-Ins**: Copy / Cut / Paste with Windows
- **Ctrl + = / Ctrl + Shift + minus / Ctrl + 0**: larger / smaller / normal letters
- **Alt + =** or right mouse button: pull-down menu bar
- **Shift-F10, then Up arrow**: last documents used
- **Ctrl-F5, 2**: Password
- **Ctrl-F5, 3**: Save As (Word, PDF, ODT, RTF, HTML, text, WordPerfect 5.1 and 6)
- **Ctrl-F5, 4**: Comment
- **Ctrl-F5, 5**: Spreadsheet (Excel, CSV, Lotus 1-2-3, Quattro Pro)
- **Ctrl-F5, 6**: Revisions (every saved version)
- **Ctrl-F5, 7**: Document Info (words, lines, invoice amount)
- **Ctrl-F5, 8**: Links and bookmarks
- **Alt-F5, 7**: Track Changes
- **Shift-F1, 3, T**: Typing Aids (quotes, spelling underline, autocorrect)
- **Shift-F1, 7**: make Windows open documents with Blue Screen Writer 51
- **Shift + arrow keys**: Block
- **Ctrl-Q / Ctrl-F**: set the QuickMark / go to it
- **Ctrl-O**: Outline Edit
- **Ctrl-F3, 4**: Page Mode and back
- **Shift-F1, 2, X**: show or hide the extras from WordPerfect 6
- **Shift-F1, 2, I**: 5.1 menus or 6.2 dialog boxes
- **Shift-F1, O**: Work Like (O, 1, Y: everything like WordPerfect 5.1)
