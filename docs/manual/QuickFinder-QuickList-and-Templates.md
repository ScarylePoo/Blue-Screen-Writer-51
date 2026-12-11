# QuickFinder, QuickList and Templates

Three helpers for finding and starting documents. All three come from WordPerfect 6 and work in both interfaces. They sit in **F5** List Files (the File Manager of the 6.2 interface) and in the File menu. The rest of List Files is described in [Files and Formats](Files-and-Formats).

| You want | Use |
|---|---|
| To get to a folder you use often without typing its path | [QuickList](#quicklist) |
| To find the documents that contain a word, among hundreds or thousands | [QuickFinder](#quickfinder) |
| To search a folder and the folders below it without making an index, by date, or in the summaries only | [QuickFinder Search](#search) |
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

**9 Find** in List Files reads every file of one folder each time. QuickFinder is for many documents: it reads them once and keeps an **index** of their words, with the place of every word. A search in the index takes a moment, even over thousands of files, and it can ask for more than "these words somewhere": the words in one sentence, within five words of each other, in the summary only, in this order, with these capitals. The index covers every format the program can open. The documents themselves are never changed.

In the 6.2 interface the keys above open the box **QuickFinder Search** (as in 6.2), and **F4** (Indexer) in it opens the **QuickFinder File Indexer**, where indexes are made. In the 5.1 interface the keys show the list of your indexes; **7** Find Files there opens the search screen.

### The File Indexer (6.2 interface)

The box shows your indexes on the left (**Index Description**), the choices beside them, and below the **Index Details** of the highlighted index: its file, when it was generated, how many files and words it holds, its folders and its options.

**List Indexes from** at the top switches between two lists, as in 6.2: **P** Personal (your own indexes) and **S** Shared (indexes several people use from a network folder). Each list keeps its index files in its own folder, set with **6** Location of Files. The Personal list starts in the folder `quickfinder` of the settings folder; the Shared list has no folder until you give it one, and then its definitions are kept in that folder too (`quickfinder.txt`), so that everyone who sets the same folder sees the same indexes. A search finds the indexes of both lists by their description.

| Choice | What it does |
|---|---|
| **1** Create Index Definition | The box *Create Index Definition* (below), for an index of the list shown. |
| **2** Edit | The same box for the highlighted index. |
| **3** Generate Marked Indexes | Generates the indexes marked with **\*** and **+**; with none marked, the highlighted one. |
| **4** Delete | Removes the index. No document is touched. |
| **5** Rename | Gives the index another description. Its index file keeps its name. |
| **6** Location of Files | The box *QuickFinder Index Files*: **1** Personal Path and **2** Shared Path, the folders of the two lists. A folder that does not exist is made after `Create Directory …?` (Yes). When the Personal path changes, the index files of your Personal indexes move along; one whose name is already taken by a file in the new folder moves under another name (that file stays as it was), and a file that cannot be moved is named in the message with the reason. The Personal and the Shared path must be two different folders. Empty Personal Path: the standard folder; empty Shared Path: no Shared list. The same box is **9** QuickFinder Files in Setup, Location of Files. |
| **N** Name Search | Type the start of a description. |
| **\*** (Un)mark to Regenerate | Marks the index to be read again entirely. |
| **+** (Un)mark to Update | Marks the index to be brought up to date: only new and changed files are read. |
| **Generate** | Generates the highlighted index (or the marked ones). |
| **Enter** | Takes the highlighted index into the search box (Search In: Index). |
| **Close**, **F7**, **Esc** | Back to the search box. |

### Make an index

In the 6.2 interface (as in 6.2):

1. In the box QuickFinder Search press **F4** (Indexer), then **1** Create Index Definition. The box **Create Index Definition** appears and asks for the **Index Description**, for example `Letters`; Enter. The **Index Filename** follows, made from the description (`letters`); change it or press Enter.
2. The list **Directories and Files to Index** now has the focus, with its own choices: **1** Add, **2** Delete, **3** Edit, **N** Name Search. **1** Add opens *Add QuickFinder Index Directory Pattern*: type a folder or a pattern (`C:\Docs\Letters\*.wpd`), Enter, and **2** Include Subdirectories **Y** if the folders below it count too (the list shows such a line with ` /s` at its end). **F7** adds it. Add as many as you like.
3. **Esc** takes the focus out of the list; the box then shows its own numbers:

| Item | What it is |
|---|---|
| **1** Index Description | The name of the index, as it is listed. |
| **2** Index Filename | The file the index is kept in, shown with its folder (`…\quickfinder\letters.qfx`). |
| **3** Directories and Files to Index | The list above (**3** gives it the focus again). |
| **4** Options | The box **QuickFinder Index Options**, below. |

4. Press **F7** (or Enter on OK): the definition is kept. Nothing is kept before; **Esc** (Cancel) leaves a new definition out, or an edited one as it was.
5. Back in the File Indexer, press **3** (or **Generate**). The bottom line shows how far it is; **Esc** (Cancel) stops, and what has been read is kept.

In the 5.1 interface press **2** Create in the list of indexes, type a name, the folders, and answer **Y** or **N** for the subdirectories: the index is generated at once. **3** Edit shows the menu line `Name; Directories and Files; Subdirectories; Leave Out; Options`; **Options** opens the same items as the box below, as a menu.

A file that cannot be read is counted as "not readable". Files that are no documents are counted as "no documents" (see *Index Documents Only*).

### Index Options

In the 6.2 interface the box has the numbers of 6.2: **1** Level (a list: Enter, then the level), **2** Exclude Files, **3** to **7** what of a document is indexed (Entire Document, Entire Document: Summary Fields, Text Only, Summary Fields Only, Filename Only, as radio buttons), **8** Index Documents Only, **9** Include Numbers, **M** Manual Update Only (check boxes); OK keeps, Cancel puts back. A new index of the 6.2 interface starts with the settings of 6.2: Level **Document**, Exclude Files `*.exe; *.com`, **Entire Document**, Index Documents Only **off**, Include Numbers **on**, Manual Update Only **off**. Change the level to Sentence or finer before the first Generate if you want to search with `/Sentence`, `/Line` and the like. The 5.1 interface lists the same options as a menu, numbered 1 to 6, and a new index there starts as described in the table.

| Option | Choices | What it means |
|---|---|---|
| **1** Level | Line, Sentence, Paragraph, Page, Hard Page, Document | The smallest unit the index can narrow a search to. An index at **Sentence** level can answer `/Sentence`, `/Paragraph`, `/Page`, `/HardPage` and `/Document`; one at **Document** level only finds documents that contain the words somewhere. **Line** and **Page** lay every document out as it prints, which makes generating slower (see the numbers below). A new index has **Sentence**. |
| **2** Exclude Files | patterns with `;` | Files left out of the index by name. The list starts with programs, pictures, sounds, films, archives and fonts: `*.exe; *.com; *.dll; *.sys; *.bin; *.zip; *.7z; *.rar; *.iso; *.jpg; *.jpeg; *.png; *.gif; *.bmp; *.tif; *.tiff; *.ico; *.wpg; *.mp3; *.mp4; *.wav; *.avi; *.mov; *.ttf; *.otf; *.tmp; *.lnk; *.bk!`. Change it like any text; `*.bak` adds backup files. |
| **3** Document Component | Entire Document; Entire Document: Summary Fields; Text Only; Summary Fields Only; Filename Only | What of each document goes into the index. **Entire Document**: the text with headers, footers, footnotes and endnotes. **Entire Document: Summary Fields**: that and the document summary (the standard of a new index). **Text Only**: the text without headers, footers and notes. **Summary Fields Only**: the summary alone. **Filename Only**: no document is read at all, only the file names count; very fast. |
| **4** Index Documents Only | Yes, No | **Yes**: a file that is no document (a program, a picture, an unknown file of bytes) is left out without trying to read it. 6.2 calls this *Index WP Documents Only*; here it means every format the program opens: WordPerfect, Word (.docx, .doc), RTF, OpenDocument, text, HTML, Markdown and the others listed in [Files and Formats](Files-and-Formats). |
| **5** Include Numbers | Yes, No | **No**: words of digits only (`2026`, `42`) are not indexed; a search for them finds nothing. Words of digits and letters (`2nd`, `A4`) always are. |
| **6** Manual Update Only | Yes, No | **Yes**: **Update Index** in the search box passes this index by. Generate it yourself in the File Indexer. Good for archives that never change. |

A change of Level, Document Component, Index Documents Only or Include Numbers needs the index read again: the next Generate does it by itself (the message ends with `generated anew (its options changed)`), and the Index Details say so until then.

**What counts as a unit:** a **sentence** ends at `.`, `!` or `?` followed by a space or the end of the paragraph (so `e.g. this` also ends one, and `3.14` does not). A **paragraph** ends at a hard return, a table cell is a paragraph of its own. A **hard page** ends at a hard page break. A **page** and a **line** are those of the printed document; an index at Sentence or Paragraph level does not lay documents out, and there a page is a hard page (the Index Details say `pages: hard page breaks only`). A **field** and a **record** are those of a merge data file (`{END FIELD}`, `{END RECORD}`); in other files the whole document is one. Headers, notes, each summary field and the file name are units of their own: no sentence runs from the text into the summary.

### Keep it up to date

The index does not follow your work by itself. An **update** reads only the files that are new or have changed and takes out the files that are gone; regenerating reads everything again.

| Interface | Update | Regenerate |
|---|---|---|
| 6.2 | File Indexer: mark with **+**, then **3**; or **Generate**; or **Update Index** in the search box (all indexes but those for Manual Update Only) | mark with **\***, then **3** |
| 5.1 | **4** Update in the list of indexes | **5** Regenerate |

**Indexes of version 2.0.5** open as before and answer searches for words, phrases and the Boolean operators. They have no units and no parts: `/Sentence` and the other units count the whole document, and `/Text_Only` or `/Summary` find nothing in them. The first update reads all their files again (the message says `generated anew (made by an older version)`), and from then on they have everything.

### Search

The box **QuickFinder Search** (6.2 interface; 5.1 interface: **7** Find Files in the list of indexes, the same lines as a screen):

| Item | What it is |
|---|---|
| **F** Search For | The words, with the operators below. Left empty, the search lists every file that fits the pattern and the dates. **F2** opens the Operators box. |
| **I** Search In | **Directory**, **Subtree** (the directory and all below it), **Drive** (the whole drive of the directory you type), **QuickList Entry** (its description), **Index** (an index, several with `;`, or an index group), **Search Results** (the files the last search found). |
| **P** File Pattern | `*.wpd`, or several: `*.wpd; *.docx`. |
| **D** File Date Range | All Dates, On, Before, After, Between: the date the file was last saved, typed month-day-year (`3-15-2024`) or year-month-day (`2024-03-15`). |
| **C** Document Component | Entire Document, Text Only, Summary Fields Only, First Page Only, Filename Only: the same as the operators `/Text_Only`, `/Summary`, `/FirstPage`, `/Filename` put before the whole search. |
| **G** Index Groups | A name, then the indexes that belong to it (`Letters; Reports`). Searching the group searches them all. No indexes deletes the group. (This program's own.) |

The buttons, as in 6.2:

| Button | Key | What it does |
|---|---|---|
| Setup | **Shift-F1** | The box *QuickFinder Search Setup*, below. |
| Indexer | **F4** | The File Indexer. |
| File List | **F5** | Not here (dim): the File Manager is where QuickFinder starts. |
| Clear | **L** | Empties the box. |
| Redo | **R** | Shows the last list of found files again. |
| Operators | **F2** | The Operators box. |
| Update Index | **U** | Updates every index but those for Manual Update Only. |
| QuickList | **F6** | The QuickList. |
| OK | **Enter**, **F7** | Searches. |
| Cancel | **Esc** | Leaves. |

In the 5.1 interface the screen has the six numbered lines; **F2** opens the same Operators box, **F4** goes back to the list of indexes, **F6** shows the QuickList, **L** clears. Setup, Redo and Update Index are in the 6.2 interface only; Drive and Search Results are in both, under **2** Search In.

The files found appear in the normal list of files, the best match first: many hits in a short document count more than the same number in a long one. The number in front of each name tells how often the words of the search occur in it. Everything in the list works as usual: **6** Look, **1** Retrieve, **8** Copy, marking with **\***; **5** switches between the order by relevance and by name. If nothing is found, the message is `* Not found *`. The box keeps the last search until the program ends.

### The operators

Put a space or `&` between words that must all be there. The operators with `/` stand **before** the words they are for and hold to the end of the search, or of the parentheses they are in.

| Operator | Type | Example | Finds documents with |
|---|---|---|---|
| And | `&` or a space | `mountain & bike` | both words, anywhere |
| Or | `\|` | `mountain \| hill` | one of the words, or both |
| Not | `!` (or `-` before a word) | `mountain ! bike`, `mountain -bike` | the first word, but not the second |
| Followed By | `..` | `invoice .. paid` | `invoice` somewhere before `paid` |
| Group | `( )` | `(tram \| bus) ! city` | `tram` or `bus`, and not `city` |
| Phrase | `" "` | `"mountain bike"` | the two words next to each other, in this order |
| Match Single Character | `?` | `t?n` | tin, ten, ton |
| Match Multiple Characters | `*` | `mountain*` | mountain, mountains, mountainous |
| Entire | `/Entire` | `/Entire tide` | the word anywhere: text, headers, notes, summary, file name (as with no component) |
| Text Only | `/Text_Only` | `/Text_Only tide` | the word in the text, not in headers, notes, summary or file name |
| First Page | `/FirstPage` | `/FirstPage confidential` | the word on the first page (see below) |
| Summary Only | `/Summary` | `/Summary budget` | the word in one of the summary fields |
| Summary field | `/Descriptive_Name`, `/Descriptive_Type`, `/Author`, `/Typist`, `/Subject`, `/Account`, `/Keywords`, `/Abstract` | `/Author Maria` | the word in this field of the summary |
| Filename Only | `/Filename` | `/Filename report` | the word in the file name (`Report 2026.docx`) |
| Case Sensitivity | `/Case` | `/Case Bonn` | `Bonn` with this capital, not `bonn`; accents count too: `/Case Café` does not find `Cafe` |
| No Case Sensitivity | `/NoCase` | `/Case Bonn /NoCase river` | `Bonn` as typed, `river` in any case |
| Document | `/Document` | `/Document mountain bike` | both words in the document (as without it) |
| Hard Page | `/HardPage` | `/HardPage total invoice` | both words between the same two hard page breaks |
| Page | `/Page` | `/Page figure caption` | both words on the same printed page |
| Paragraph | `/Paragraph` | `/Paragraph rent increase` | both words in one paragraph |
| Sentence | `/Sentence` | `/Sentence mountain bike` | both words in one sentence |
| Line | `/Line` | `/Line Maria Bonn` | both words on one printed line |
| Field | `/Field` | `/Field Maria` | (merge data files) the words in one field |
| Record | `/Record` | `/Record Maria Bonn` | (merge data files) the words in one record: Maria who lives in Bonn |
| Within # Words | `/` and a number | `/5 rent increase` | both words within five words of each other |

They can be combined: `/Sentence (rent | lease) increase ! /Summary draft` looks for `rent` or `lease` together with `increase` in one sentence; `(/Paragraph mountain bike) | "bike tour"` either. A second component operator ends the first: `/Text_Only boats /Author Maria` wants `boats` in the text and `Maria` as author. An operator the program does not know says so (`ERROR: There is no operator /Colour`).

**The Operators box** (**F2** in the search box, also while typing Search For) lists them as 6.2 does: **1** Operators, **2** Document Component, **3** Case Sensitivity, **4** Closeness of Words. Choose a list with its number, move with the arrows, and press **Enter** (or **I**, Insert): the operator is added to Search For and you type on behind it. For Phrase and Group the cursor stands between the quotation marks or parentheses. The box Syntax shows what will be inserted. 6.2 lists the summary fields in a box of their own; here they are in the list Document Component.

**Capital letters and accents:** without `/Case` they do not count: `cafe` finds `Café`, `strasse` finds `Straße`, `ZOË` finds `zoe`. With `/Case` both count exactly as typed. An index keeps the words without capitals; a search with `/Case` finds the documents in the index first and then reads them once more to check the letters, so it is slower than other searches (still only the documents with the words are read).

**First Page** is the first printed page in an index at Line or Page level. Elsewhere it is the text up to the first hard page break, and at most about 3,000 characters.

**A level finer than the index:** an index at Paragraph level cannot tell sentences apart. A search for `/Sentence` in it says `ERROR: The index Letters has the level Paragraph: /Sentence needs a finer one (Index Options, Level)`. Change the level and generate the index again, or search the directory without the index.

### Search Setup

**Shift-F1** in the search box (6.2 interface):

| Item | What it does |
|---|---|
| **1** Previous Results Levels | How many lists of found files are kept, 1 to 9 (standard 3, as in 6.2). With more than one kept, **Redo** shows them in a box, the newest first: choose one with the arrows or its number and Enter. Search In Search Results and Add Matching Files take the newest. |
| **2** Documents Only | **Yes**: a search without words lists only documents, no pictures or programs. (A search for words always reads documents only.) Standard: No. |
| **3** Document Summary | **Yes**: the search box gets the line **7** Document Summary Fields (**S**). It opens a box with the fields of the summary: type words at a field, and only documents whose summary has those words in that field are found (`Author: Maria` is the same as the operator `/Author Maria`). Clear empties them. |
| **4** Default Document Summary | **Yes**: those fields in the order of the document summary (Descriptive Name, Descriptive Type, Author, …); **No**: in alphabetical order, as 6.2 lists all its fields. The creation and revision dates of 6.2 are not among them: use File Date Range. |
| **5** Add Matching Files to Search Results | **Yes**: the files the next search finds are added to those of the last search, so that the list grows search by search. |

The setup holds until the program ends.

### Search without an index

A directory, a subtree, a drive, a QuickList entry and the last search results are searched **without an index**: each file is read at that moment, with every operator above (a search with `/Line`, `/Page` or `/FirstPage` lays the documents out, which takes longer). Narrow it with a pattern or a date range. Pictures, programs, archives and other files that are no documents are left out, and so is a file over 16 MB. The search stops after 5,000 files, 256 MB or 20 seconds; the title of the list then says `stopped at the limit`. A file that is in two indexes of one search is listed once.

### Speed

Measured on a generated set of 3,000 text documents of 400 words each, on an ordinary desktop computer:

| What | Time |
|---|---|
| Generate the index, level Sentence (5.6 MB index file) | about 1 second |
| Generate the index, level Line (every document laid out as it prints) | about 2.4 seconds |
| Open the index and search, as the Search box does it | about 10 ms |
| One search in an open index: one word, two words, `nu*`, `/Sentence`, `/5`, `..`, `!` | 1 to 6 ms |
| Update, no file changed | about 40 ms |
| Update, 10 files changed (only those 10 are read again) | about 100 ms |

A search with `/Case` reads again the files the index found, so it takes longer when many files have the words.

**Limits:** The index is this program's own; it does not read indexes made by WordPerfect 6.2, and it is not updated by itself. 6.2 keeps a personal and a shared list of indexes in folders you choose; here there is one list, kept in the settings folder. The Previous Results Levels and the summary fields of the search box are not here (see Search Setup). A sentence is found by its punctuation, so an abbreviation with a full stop followed by a space (`Mr. Smith`) ends one. A search without an index leaves out files in some older binary formats that an index does read (a WordStar file was seen to be left out); for those, make an index.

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
