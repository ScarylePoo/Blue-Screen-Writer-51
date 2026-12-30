# Mark Text

**Alt-F5** (Mark Text) builds tables of contents, lists, indexes and tables of authorities, keeps cross-references up to date, combines master documents, compares documents, and gives access to Track Changes. It works as in WordPerfect 5.1, in three steps:

1. **Mark** the text that should appear (headings, index words…).
2. **Define** where the table, list or index goes and how it looks.
3. **Generate**: the program collects the entries with their page numbers.

The keys on this page are those of the 5.1 interface. Where the 6.2 interface differs, its keys are given as *6.2 interface: …*; the complete list is in [The 6.2 Interface](The-6.2-Interface).

Without a Block, **Alt-F5** shows:

```
1 Cross-Ref; 2 Subdoc; 3 Index; 4 ToA Short Form; 5 Define; 6 Generate;
7 Track Changes; 8 Bookmark/Link: 0
```

Two choices are not from 5.1:

- **7 Track Changes** is this program's own addition. See [Track Changes and Comments](Track-Changes-and-Comments).
- **8 Bookmark/Link** is an extra from WordPerfect 6, which has Bookmark and Hypertext on this key. It opens the same menu as Ctrl-F5, 8: `1 Hyperlink; 2 Bookmark; 3 Go to Bookmark; 4 Open Link at Cursor; 5 Bookmark List; 6 Hypertext` (see [Document Information](Document-Information#links-and-bookmarks-ctrl-f5-8)). It disappears when **Shift-F1**, **2**, **X** (WordPerfect 6 Extras) is set to **2** Hidden; Ctrl-F5, 8 stays.

With a **Block** on, **Alt-F5** shows:

```
Mark for: 1 ToC; 2 List; 3 Index; 4 ToA; 5 Track Changes; 6 Bookmark/Link: 0
```

The first four are 5.1's. **5** and **6** are this program's: they open the Track Changes menu and the Bookmark/Link menu with the Block still on, so that **Accept** and **Reject** decide the changes inside the Block and **Hyperlink** makes a link of the blocked words. They disappear when **Shift-F1**, **2**, **X** (WordPerfect 6 Extras) is set to **2** Hidden.

### Alt-F5 in the 6.2 interface

The 6.2 interface numbers Alt-F5 completely differently, as WordPerfect 6.2 did. **Alt-F5** without a Block opens the box *Mark*:

| Choice | What follows |
|---|---|
| **1** Mark Text... | The box *Mark Text*: **1** Index, **2** ToA Short Form, **3** Cross-Reference |
| **2** Define... | The box *Define*: **1** to **5** as in the 5.1 Define menu (see below) |
| **3** Master Document... | **1** Expand, **2** Condense, **3** Subdocument |
| **4** Generate... | The question `Existing tables, lists, and indexes will be replaced.  Continue?` |
| **5** Bookmark... | The Bookmark box: see [Document Information](Document-Information#5-bookmark-list) |
| **6** Hypertext... | The Hypertext box: see [Document Information](Document-Information#6-hypertext) |
| **7** Hidden Text... | The Hidden Text box: see [Formatting](Formatting#hidden-text) |
| **8** Add Markings... | Asks for the other document and marks the differences (compare) |
| **9** Remove Markings... | Asks `Delete redline markings and strikeout text?` |
| **C** Track Changes... | The Track Changes box, with the same seven choices as in the 5.1 interface |

With Block on, Alt-F5 opens the box *Mark for* with the same six choices as in the 5.1 interface (ToC, List, Index, ToA, and Track Changes and Bookmark/Link for the Block). The prompts and definition screens that follow are the ones described on this page. The 5.1 keys and the 6.2 keys side by side are in [The 6.2 Interface](The-6.2-Interface#mark-alt-f5); this page gives the 6.2 keys at each section.

## Table of contents

### Marking headings

1. Mark the heading as a Block (Alt-F4 or F12, then move to the end of the heading).
2. Press **Alt-F5**, **1** (ToC).
3. Type the level at `ToC Level:` (1 to 5; 1 for main headings, 2 for sub-headings…) and press **Enter**.

The heading is enclosed in **[Mark:ToC,1]** … **[End Mark:ToC,1]**.

*6.2 interface: the same keys (Block, **Alt-F5**, **1** ToC).*

Tip: a heading style can contain the marks, so every heading is marked automatically.

### Defining the table of contents

1. Put the cursor where the table of contents should appear (usually on its own page at the beginning; end that page with Ctrl-Enter).
2. Press **Alt-F5**, **5** (Define), **1** (Define Table of Contents). The *Table of Contents Definition* screen appears:
   - **1 Number of Levels**: 1 to 5;
   - **2 Display Last Level in Wrapped Format**: Yes puts the entries of the last level one after another in a paragraph instead of one per line;
   - **3 Page Numbering**: for each level: 1 No page numbers, 2 Page numbers follow entries, 3 (Page numbers) follow entries, 4 Flush right page numbers, 5 Flush right page numbers with leaders (dots). A new definition has one level, flush right with leaders.
3. Press **F7**. A **[Def Mark:ToC,…]** code is inserted.
4. Generate (see [Generate](#generate-alt-f5-6)) to fill the table.

*6.2 interface: **Alt-F5**, **2** Define, **1** Define Table of Contents. The definition screens of Mark Text look and are numbered as in 5.1.*

## Lists

Lists collect other marked items, for example a list of figures or of examples. Up to 10 different lists are possible.

1. Mark each item as a Block and press **Alt-F5**, **2** (List). Type the list number (1–10) at `List Number:` and press **Enter**.
2. Put the cursor where the list should appear and press **Alt-F5**, **5** (Define), **2** (Define List). Type the list number at `List Number (1-10):`, press **Enter**, then choose the page number style (1–5 as above).

*6.2 interface: marking is the same; defining is **Alt-F5**, **2** Define, **2** Define List.*

## Index

### Marking index entries

- **One word:** put the cursor on the word, press **Alt-F5**, **3** (Index).
- **Several words:** mark them as a Block, press **Alt-F5**, **3** (Index).

Then:

1. At `Index heading:` the word or Block is offered. Press **Enter** to accept it, or type another heading.
2. At `Subheading:` type a subheading if you want one (the entry then appears below the heading), or just press **Enter**.

Code: **[Index:Heading;Subheading]**.

*6.2 interface: **Alt-F5**, **1** Mark Text, **1** Index. With Block on: Alt-F5, 3, as in 5.1.*

### Concordance file

Instead of marking each occurrence, you can make a **concordance file**: an ordinary document with one word or phrase per line. Every occurrence of these words in your document becomes an index entry when you generate.

### Defining the index

1. Put the cursor where the index should appear (usually at the end of the document, on a new page).
2. Press **Alt-F5**, **5** (Define), **3** (Define Index).
3. At `Concordance Filename (Enter=none):` type the name of the concordance file, or press **Enter** for none.
4. Choose the page number style (1–5).

*6.2 interface: **Alt-F5**, **2** Define, **3** Define Index.*

## Table of authorities

A table of authorities lists the cases, laws and other sources cited in a legal document, grouped in up to 16 sections (for example 1 Cases, 2 Statutes).

### Marking the first occurrence (full form)

1. Mark the citation as a Block.
2. Press **Alt-F5**, **4** (ToA).
3. Type the section number (1–16) at `ToA Section Number (Press Enter for Short Form only):`.
4. An editing screen *ToA Full Form* opens with the citation as it will appear in the table. Edit it if needed and press **F7**. Underlining, bold, italics, tabs and indents in it are kept.
5. At `Short Form:` type a short name for this authority (for example *Smith v. Jones*) and press **Enter**.

### Marking later occurrences (short form)

Put the cursor at the later citation and press **Alt-F5**, **4** (ToA Short Form). At `Short Form:` the last short form is offered; press **Enter** or type another.

*6.2 interface: **Alt-F5**, **1** Mark Text, **2** ToA Short Form. Marking the full form with Block on is the same as in 5.1.*

### Defining the table

Press **Alt-F5**, **5** (Define), **4** (Define Table of Authorities), type the section number, and choose **1 Dot Leaders**, **2 Underlining Allowed**, **3 Blank Line Between Authorities** (Yes/No each). Press **F7**. Do this once for each section.

Without *Underlining Allowed*, underlining in the full forms is left out of the table. Marks in footnotes and endnotes count too. A short form that belongs to no full form is listed with an asterisk (`*Smith`) in the first table, as in 5.1, so that you can find and correct it. Three or more pages in a row are written as a range (`1-3, 5`), as in 5.1; this goes for the index too.

To change the full form later: **Alt-F5**, **5**, **5** (Edit Table of Authorities Full Form) edits the nearest full form before the cursor. If there is none, `* Not found *` appears.

*6.2 interface: **Alt-F5**, **2** Define, **4** Define Table of Authorities or **5** Edit Table of Authorities Full Form.*

## Cross-references

A cross-reference is text such as "see page 12" or "see figure 3" that is kept correct automatically.

1. Press **Alt-F5**, **1** (Cross-Ref). The screen *Mark Text: Cross-Reference* offers:
   1. **Mark Reference**: the place where the number should be printed ("see page _");
   2. **Mark Target**: the place the reference points to;
   3. **Mark Both Reference and Target**.
2. For a reference, choose at *Tie Reference to* what to tie it to: **1** Page Number, **2** Paragraph/Outline Number, **3** Footnote Number, **4** Endnote Number, **5** Graphics Box Number (then the box type: 1 Figure, 2 Table Box, 3 Text Box, 4 User Box, 5 Equation), and **6** to **8** (see [below](#secondary-page-chapter-and-volume-number)).
3. Type the **Target Name** at `Target Name:` and press **Enter**. It can be any name you like, the same for the reference and its target.

For **Mark Both**: put the cursor where the reference goes before you start. After choosing what to tie it to, the screen says `Cross-Ref:  Move to target; Press Enter.` Move the cursor to the target and press **Enter**, then type the target name.

*6.2 interface: **Alt-F5**, **1** Mark Text, **3** Cross-Reference; the screens are boxes with the same numbers.*

Codes: **[Ref(name):…]** and **[Target(name)]**. Until you generate, an unresolved reference shows `?`, for example **[Ref(name):Chap ?]**.

What a reference shows after Generate, as in 5.1:

| Tied to | Shows |
|---|---|
| Page Number | The number of the page the target is on. |
| Paragraph/Outline Number | The last paragraph number at or before the target, with the numbers of the levels above it: `I.A.1` for the third level of an outline, `1.a.i.(1)` for the fourth level of the Paragraph definition, `2.3` in the Legal one. A target with no paragraph number before it, or inside a note, leaves `?`. |
| Footnote or Endnote Number | The number of the note the target is in, or of the last note before the target. |
| Graphics Box Number | The number of the last box of that kind at or before the target, in its caption number style: `Figure 1`. |

### Secondary page, chapter and volume number

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Alt-F5**, **1** Cross-Ref, **1** (or **3**), then **6** Secondary Page Number, **7** Chapter Number or **8** Volume Number |
| 6.2 | **Alt-F5**, **1** Mark Text, **3** Cross-Reference, **1** (or **3**), then **6**, **7** or **8** |

A reference can also be tied to the secondary page number, the chapter number or the volume number at the target ("see chapter 4").

1. Start a reference as above.
2. At *Tie Reference to*, press **6**, **7** or **8**.
3. Type the target name and press **Enter**, and mark the target with the same name.
4. Generate.

The reference shows the number as it is written at the target, for example `IV`. Codes: **[Ref(name):Chap 4]**, **[Ref(name):Vol 2]**, **[Ref(name):Sec Pg 12]**. See [Formatting](Formatting#numbering-methods-secondary-page-chapter-and-volume-numbers) for these numbers.

**In other programs and files:** a WordPerfect 5.1 or 6 file gets such a reference as plain text.

**Limits:** in the 5.1 interface the three choices are hidden with the other extras (**Shift-F1**, **2**, **X**). WordPerfect 6.2 can also tie a reference to a counter of your own (Layout, Other, Counters); here a reference can be tied only to the numbers in the list above.

## Master documents

A master document combines several documents (for example the chapters of a book) so you can number pages, make one table of contents and print them together.

1. In the master document, put the cursor where a chapter belongs and press **Alt-F5**, **2** (Subdoc). Type its file name at `Subdoc Filename:`. A **[Subdoc:name]** code is inserted, and the screen shows a box `Subdoc: name` in its place, as in 5.1. Repeat for each chapter.
2. **Expand**: **Alt-F5**, **6** (Generate), **3** (Expand Master Document). The text of each subdocument is brought in between **[Subdoc Start]** and **[Subdoc End]** codes, shown as boxes `Subdoc Start: name` and `Subdoc End: name` (*Subdoc Begin* in the 6.2 interface). For a file that is not there you are asked `Subdoc not found (Press Enter to skip):` with its name, as in 5.1: **Enter** leaves it out, another name takes its place in the document, **F1** ends Expand there (what was found before it is expanded).
3. Work with the whole book: generate, print, check.
4. **Condense**: **Alt-F5**, **6**, **4** (Condense Master Document). Answer `Save Subdocs?` with **Y** to save your changes back to the chapter files, or **N** to discard them. The text is replaced by the [Subdoc] codes again. A chapter whose file cannot be saved (a read-only file, or one that cannot be read, such as a file with a password) stays expanded, and the error is shown.

The boxes are on the editing screen only: they are not printed, and Page Mode and Print Preview do not show them. Setup, **Comments Display** *No* hides them together with the comment boxes.

File names without a folder are looked for in the master document's folder.

*6.2 interface: **Alt-F5**, **3** Master Document, then **1** Expand, **2** Condense or **3** Subdocument.*

## Generate (Alt-F5, 6)

The *Mark Text: Generate* screen offers:

1. **Remove Redline Markings and Strikeout Text from Document**: after asking `Delete redline markings and strikeout text? No (Yes)`, removes all redline marks (the text stays) and all text marked as strikeout (the text goes). Use this when corrections are final.
2. **Compare Screen and Disk Documents and Add Redline and Strikeout**: type the name of the other document at `Other Document:` (the current file name is offered). Differences are marked as tracked changes, which you can accept or reject with **Alt-F5**, **7**. See [Track Changes and Comments](Track-Changes-and-Comments). Documents of any length are compared, word by word; two documents of several hundred pages take a second or two. Where two long documents differ in thousands of places, they are first compared paragraph by paragraph and then word by word inside the paragraphs that changed.
3. **Expand Master Document**: see above.
4. **Condense Master Document**: see above.
5. **Generate Tables, Indexes, Cross-References, etc.**: asks `Existing tables, lists, and indexes will be replaced.  Continue? Yes (No)`. Press **Y**.

*6.2 interface: there is no Generate screen with five choices. **Alt-F5**, **4** Generate asks the question of choice 5 at once; choice 1 is **Alt-F5**, **9** Remove Markings; choice 2 is **Alt-F5**, **8** Add Markings; Expand and Condense are **Alt-F5**, **3**, **1** and **2**.*

When generating, the program fills every [Def Mark] … [End Def] area with the entries and their real page numbers, and updates every cross-reference. Because the inserted text can move pages, it repeats the work until everything is correct.

The entries are written with the codes 5.1 writes, so they stand as they do there:

- **Table of contents and lists.** An entry begins with **[→Indent←]**, one **[→Indent]** for each level below the first, and **[←Mar Rel]**. Its first line stands at its level, the lines a long entry runs over to stand one tab stop further in, and no line of the text comes nearer to the right margin than one tab stop, which leaves the page numbers a column of their own. A flush right page number stands at the right margin itself; with leaders, the number is set at the right of three columns, so the dots end in one line down the page for numbers up to 999 (`  1`, ` 10`, `100`). A page number that follows the entry comes after two spaces, one in parentheses after one. A table of contents has an empty line before every entry of the first level. The last level in wrapped format is one paragraph for the entries that follow each other, with `; ` between them.
- **Index.** A heading stands at the margin, a subheading at the first tab stop; the lines either runs over to stand at the second. In the style with parentheses every page or range has its own: `(1), (2), (4-6)`.
- **Table of authorities.** The full form stands as you marked it, with its own codes; nothing is put in front of it. For a hanging indent, begin the full form with **[→Indent]** and **[←Mar Rel]** (**F4**, **Shift-Tab**) in the full form's editing screen.

Pages numbered in roman numerals (**Shift-F8**, **2**, **6** with `iv` typed) show so in every table and in references to a page. Three or more arabic page numbers in a row are written as a range (`1000-1002`); roman numbers are written one by one (`iv, v, vi`), as in 5.1.

A 5.1 file that was generated in 5.1 shows its tables the same way here. A table of contents whose last level is in wrapped format keeps that setting when it is saved as a 5.1 file and when a 5.1 file is retrieved.

Generate is one step for **Undo**: Undo takes the generated tables back and leaves what you typed before.

**Generate again** whenever you have changed the text, before printing.

## Track Changes (Alt-F5, 7)

Choice 7 opens the Track Changes menu:

```
Track (off, 0 changes): 1 Track On/Off; 2 Next Change; 3 Accept; 4 Reject;
5 Accept All; 6 Reject All (Undo); 7 Compare with Disk Document: 0
```

See [Track Changes and Comments](Track-Changes-and-Comments).

*6.2 interface: **Alt-F5**, **C** Track Changes, with the same seven choices.*

## In other programs and files

- This program's own .docx files keep the marks, definitions and generated tables. A WordPerfect 5.1 file (.wp5) keeps the Mark Text codes as well.
- A WordPerfect 6 file (.wpd) does not keep the Mark Text codes (tables of contents, lists, index); the generated text stays, and the program lists what the file could not keep. So generate before saving in that format.

More about the formats: [Files and Formats](Files-and-Formats).

## The pull-down menu

In the 5.1 interface, **Alt-=**, **M** (Mark) offers the same functions:

| Menu item | Under it |
|---|---|
| Index | |
| Table of Contents, List | Shown in brackets until Block is on |
| Cross-Reference | Reference, Target, Both |
| Table of Authorities | Mark Short (with or without Block, as Alt-F5, 4), Mark Full (in brackets until Block is on), Edit Full |
| Define | |
| Generate | |
| Master Documents | Expand, Condense |
| Subdocument | |
| Track Changes | |
| Document Compare | Compare with Disk Document, Accept All Changes, Reject All Changes |

Bookmark/Link is not on this menu; use Alt-F5, 8 or Ctrl-F5, 8.

*6.2 interface: the menu bar has no Mark menu. As in 6.2, **Tools** has Index, Table of Contents and List (each with Mark... and Define...), Cross-Reference, Table of Authorities (Mark Short, Mark Full, Short Form, Define...), Generate... and Hypertext...; Bookmark is **Edit**, **Bookmark...**, Hidden Text is **Font**, **Hidden Text...**, and Track Changes is **File**, **Compare Documents**, **Track Changes...**. Master documents and comparing are on the **File** menu: **File**, **Master Document** (Expand, Condense, Subdocument...) and **File**, **Compare Documents** (Add Markings..., Remove Markings..., Compare with Disk Document, Accept All Changes, Reject All Changes, Revisions...).*
