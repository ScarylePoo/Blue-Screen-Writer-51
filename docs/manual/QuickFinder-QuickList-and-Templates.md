# QuickFinder, QuickList and Templates

Three helpers for finding and starting documents. All three come from WordPerfect 6 and work in both interfaces. They sit in **F5** List Files (the File Manager of the 6.2 interface) and in the File menu. The rest of List Files is described in [Files and Formats](Files-and-Formats).

| You want | Use |
|---|---|
| To get to a folder you use often without typing its path | [QuickList](#quicklist) |
| To find the documents that contain a word, among hundreds or thousands | [QuickFinder](#quickfinder) |
| To search a folder and the folders below it without making an index, by date, or in the summaries only | [QuickFinder Search](#search-without-an-index-dates-and-parts) |
| To find a word in the files of one folder, once | **9** Find in List Files (see [Files and Formats](Files-and-Formats)) |
| To start a letter or a form from a model | [Templates](#templates) |

## QuickList

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **F5**, then **F6** at the `Dir` prompt; or **Q** (or **F6**) in the list of files |
| 6.2 | **F5**, then **F6** in the box *Specify File Manager List*; or **Q** (or **F6**) in the File Manager |

The QuickList is a list of the folders and files you use most. Each entry has a description of your own, for example `Letters` for `C:\Docs\Letters\*.docx`.

1. Press **F5**, then **F6** at the `Dir` prompt. Or press **Q** (or **F6**) in the list of files.
2. Move to an entry and choose:

| Key | Action |
|---|---|
| **1** or **Enter** Select | Lists the files of the entry. If the entry is one file, that file is opened. |
| **2** Create | Type a description, then the folder, the pattern or the file. The folder on screen is suggested. |
| **3** Edit | Changes the description or the folder of the entry. |
| **4** Delete | Takes the entry out of the list. No file is deleted. |
| **5** Use as Pattern | Puts the folder of the entry at the `Dir` prompt, so that you can change it before you press Enter. |
| **N** Name Search | Type the start of a description. |

**Esc** (Cancel) or **F7** goes back.

## QuickFinder

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **F5**, then **F4** at the `Dir` prompt; or **K** (or **F4**) in the list of files |
| 6.2 | **F5**, then **F4** in the box *Specify File Manager List*; or **F** (or **F4**) in the File Manager |

In the 5.1 interface these keys show the list of your indexes; **7** Find Files there opens the search screen described [below](#search-without-an-index-dates-and-parts). In the 6.2 interface they open the box **QuickFinder Search** first, as in 6.2, and **F4** (Indexer) in the box shows the list of indexes. The numbers **1** to **6** in the list of indexes are the same in both.

**9 Find** in List Files reads every file of one folder each time. QuickFinder is for many documents: it reads them once and keeps an **index** of their words. A search in the index takes a moment, even over thousands of files. The index covers the text of the documents and their file names, in every format the program can open. The documents themselves are never changed.

### Make an index

1. Press **F5**, then **F4** at the `Dir` prompt. Or press **K** (or **F4**) in the list of files. The list of your indexes appears.
2. Press **2** Create. Type a name for the index, for example `Letters`.
3. Type the folder to index. The folder you were looking at is suggested. A pattern limits the index to some files (`C:\Docs\*.docx`). For several folders, put `;` between them.
4. Answer **Y** to include the folders below it, or **N**.

The index is made at once. The bottom line shows how far it is. **Esc** (Cancel) stops it; what has been read is kept, and the next update reads the rest. A file that cannot be read is left out and counted as "not readable". Pictures, programs and archives are left out from the start.

### Keep it up to date

The index does not follow your work by itself. Press **4** Update from time to time. An update reads only the files that are new or have changed, and takes out the files that are gone. **5** Regenerate reads everything again. **3** Edit changes the name, the folders, the answer for sub-folders, or the file patterns to leave out; press **4** Update afterwards. **6** Delete removes the index, never a document.

### Search

1. Move to the index and press **1** (or **Enter**).
2. Type what to look for and press **Enter**.

| You type | It finds documents with |
|---|---|
| `mountain bike` or `mountain & bike` | both words, anywhere |
| `mountain \| bike` | one of the words, or both |
| `mountain ! bike` or `mountain -bike` | the first word but not the second |
| `"mountain bike"` | the two words next to each other, in this order |
| `mountain .. bike` | the first word somewhere before the second |
| `mountain*` | words that begin this way (mountains, mountainous) |
| `t?n` | `?` stands for exactly one letter (tin, ten, ton) |
| `(tram \| bus) ! city` | parentheses group a part of the search |

Capital and small letters are the same, and so are letters with and without accents: `cafe` finds `Café`, `strasse` finds `Straße`. A word in the file name counts like a word in the text.

The files found appear in the normal list of files, the best match first. The number in front of each name tells how often the words occur in it; behind the name is its folder. Everything in the list works as usual: **6** Look, **1** Retrieve, **8** Copy, marking with **\***. **5** switches between the order by relevance and by name. If nothing is found, you stay in the list of indexes with the message `* Not found *`.

### Search without an index, dates and parts

The search screen (5.1 interface: **7** in the list of indexes; 6.2 interface: the box **QuickFinder Search**) searches with or without an index.

| Choice | Meaning |
|---|---|
| **1** or **F** Search For | The words, with the same operators as above. Left empty, the search lists every file that fits the pattern and the dates. |
| **2** or **I** Search In | **D** Directory: the files of one directory. **S** Subtree: the directory and everything below it. **Q** QuickList Entry: type the description of the entry. **I** Index: type the name of an index, several names with `;` between them, or the name of an index group. |
| **3** or **P** File Pattern | For example `*.wpd`, or several: `*.wpd; *.docx`. |
| **4** or **D** File Date Range | All Dates, On, Before, After, or Between two dates. It is the date the file was last saved. Type a date as month-day-year (`3-15-2024`) or year-month-day (`2024-03-15`). |
| **5** or **C** Document Component | Entire Document (text and summary), Text Only, Summary Fields Only, or First Page Only. |
| **6** or **G** Index Groups | Type a name for the group, then the indexes that belong to it (`Letters; Reports`). They must exist already; otherwise `ERROR: There is no index named …`. Searching the group searches them all. No indexes deletes the group. |

The 5.1 interface shows a screen with the six numbered lines; each choice asks on the bottom line (for example `Search In: 1 Directory; 2 Subtree; 3 QuickList Entry; 4 Index`). The 6.2 interface shows the same in the box, and the letters choose the fields.

**Enter** or **F7** searches. **F4** shows the indexes, **F6** the QuickList, **L** clears the screen, **Esc** (or **0**) leaves. The found files appear in the list of files, as after an index search. The screen keeps the last search until the program ends.

A directory, a subtree and a QuickList entry are searched **without an index**: each file is read at that moment. That takes longer than an index, so narrow it with a pattern or a date range. Pictures, programs, archives and other files that are no documents are left out, and so is a file over 16 MB. The search stops after 5,000 files, 256 MB or 20 seconds; the title of the list then says `stopped at the limit`.

An index answers a search in the entire document at once. With another component, or with no words, the index only names the files, and they are read again one by one. A file that is in two of the indexes is listed once.

**Limits:** The index is this program's own. It does not read indexes made by WordPerfect 6.2. It is not updated by itself: see *Keep it up to date*. An index made by an older version of the program does not hold the summaries; press **5** Regenerate once. First Page Only looks at the text up to the first page break you set, and at most at the first 3,000 characters; it does not lay the page out. 6.2 also searches a whole drive and the last results again, has a Setup box and a box of operators; here type the root directory of the drive as a subtree, and type the operators. A search without an index leaves out files in some older binary formats that an index does read (a WordStar file was seen to be left out); for those, make an index.

## Templates

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Alt-=**, **File**, **Template** |
| 6.2 | **File**, **Template** |

A template is a model document: a letterhead, a memo form, an invoice. Using a template makes a **new, unnamed document** from it, so the template itself is never changed by accident.

1. Save your model documents into the template folder. It is shown in **Shift-F1**, **6** Location of Files, **T** Template Files (standard: the folder `Templates` in the settings folder); you can choose another folder there. (6.2 interface: Shift-F1, 5, T.)
2. Open the menu bar (**Alt-=**), File, **Template**. The list holds your templates, the three that come with the program and Personal Information, for example `Template: 1 Letter; 2 Memo; 3 Fax Cover Sheet; 4 Personal Information` (6.2 interface: the box Template). Press the number. With more than nine entries, the program asks for the name instead: type it or its beginning.
3. The new document appears in the first document that is not in use.

A template can ask questions. Put merge codes into it (Shift-F9): `{INPUT}Name of the client~` stops and shows the message, you type the text and press F9; `{DATE}` puts in today's date. A template without merge codes is simply copied.

**Limits:** The page format and initial codes of the template file are not taken over, only its text and codes. A template is an ordinary document in any format the program opens.

### The templates that come with the program

Three templates need no file: **Letter**, **Memo** and **Fax Cover Sheet** (a plain page to send with a fax; the program does not fax). They are in the list of **File**, **Template** behind your own templates. A file of the same name in the template folder takes the place of one of them.

They fill in your name and address. The first time you choose one, the screen **Personal Information** asks for them once: Name, Title, Organization, Address, City/State/ZIP, Telephone, Fax, E-mail. Move with Up, Down or Enter, press **F7** to keep, **Esc** (Cancel) to leave without keeping. Fields you leave empty are left out of the documents. The answers are kept in the settings (`personal`). To change them later choose **Personal Information**, the last entry of the template list.

The new document has the date of today, and the cursor waits where you begin to type: at the address in the letter, behind `To:` in the memo and the fax cover sheet.
