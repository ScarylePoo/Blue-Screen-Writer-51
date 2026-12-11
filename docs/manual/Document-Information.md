# Document Information

This page covers **Ctrl-F5, 7 Document Info** (counts for invoices, including standard lines and the invoice amount), **Ctrl-F5, 8 Link/Bookmark** (hyperlinks, bookmarks, the Bookmark box and Hypertext), and the **document summary**.

The keys on this page are those of the 5.1 interface. Where the 6.2 interface differs, its keys are given as *6.2 interface: …*; the complete list is in [The 6.2 Interface](The-6.2-Interface).

## Document Info (Ctrl-F5, 7)

*From WordPerfect 6; the standard lines, the price and the Block column are this program's own.*

| Interface | Keys |
|---|---|
| 5.1 | **Ctrl-F5**, **7** Document Info |
| 6.2 | **Ctrl-F5**, **7**; or **Alt-F1**, **4**; or **Tools**, **Writing Tools**, **4** Document Information |

Document Info counts the words, characters, lines and pages of your document, and works out what a translation or a typing job costs by the standard line.

Press **Ctrl-F5** (Text In/Out), then **7** (Document Info). A screen like this appears:

```
Document Information

                                                Text  +Notes/Headers

     Words                                       812             845
     Characters (with spaces)                  5,123           5,330
     Characters (without spaces)               4,301           4,476
     Paragraphs                                   24              28
     Standard lines (55 characters)            93.15           96.91
     Standard pages (1800 characters)           2.85            2.96
     Amount at 1,20 per line                  111.78          116.29
     Lines (as printed)                          160
     Pages                                         3
     Footnotes/endnotes                            4

1 Price per Line; 2 Characters per Line; 3 Copy to Clipboard: 0
```

The screen is the same in the 6.2 interface. The **Amount** row appears only when a price is set (see *Options* below).

### The columns

| Column | Counts |
|---|---|
| **Text** | The main text of the document only. |
| **+Notes/Headers** | The main text plus footnotes, endnotes, headers and footers. |
| **Block** | Only the marked Block. The column appears when a Block is on: see [Counting part of a document](#counting-part-of-a-document). |

### The rows

| Row | Meaning |
|---|---|
| **Words** | Number of words. Every Chinese or Japanese character counts as one word, as in Word. |
| **Characters (with spaces)** | All characters, including spaces (line ends and soft hyphens are not counted). |
| **Characters (without spaces)** | All characters except spaces, tabs and line ends. |
| **Paragraphs** | Paragraphs that contain text (empty lines are not counted; table cells count as paragraphs). |
| **Standard lines** | Characters with spaces divided by the characters per standard line (55 unless you change it). Translators in many countries are paid per standard line ("Normzeile"). |
| **Standard pages** | Characters with spaces divided by 1800. |
| **Amount at … per line** | The invoice amount: standard lines (rounded up to two decimals) multiplied by your price per line. Shown only when a price is set. |
| **Lines (as printed)** | The number of lines as laid out on the pages. |
| **Pages** | Number of pages. |
| **Footnotes/endnotes** | Number of notes. |

Numbers are shown with a decimal comma and thousands points (German style) unless the speller language is English, in which case a decimal point is used.

### Options

| Choice | What it does |
|---|---|
| **1 Price per Line** | Type your price per standard line, for example `1,20` or `1.20` (both are understood; a currency sign may be added). Leave it empty to hide the amount. The price is kept for next time. |
| **2 Characters per Line** | Change the size of a standard line (20–200; standard 55). Kept for next time. |
| **3 Copy to Clipboard** | Copies all figures as a small tab-separated table to the Windows clipboard, so you can paste them into an invoice, an e-mail or Excel. |

**Esc**, **F7**, **Enter**, **Space** or **0** close the screen.

### Counting part of a document

1. Mark the part as a Block (Alt-F4 or F12, or drag with the mouse).
2. Press **Ctrl-F5**. As in 5.1, the program first asks `Create a comment? No (Yes)`. Press **N** (or **Enter**): the Text In/Out menu follows, and the Block stays on.
3. Press **7**. The screen has a **Block** column with the figures of the part.

*6.2 interface: with Block on, **Ctrl-F5** opens the Text In/Out box at once; press **7**. (The question about the comment is asked under **4** Comment.)*

In WordPerfect 5.1, No at `Create a comment?` simply leaves. It does so here too when **Shift-F1**, **2**, **X** (WordPerfect 6 Extras) is set to **2** Hidden; then count the part in the 6.2 interface, or copy it to an empty document (**Ctrl-Ins**, **Shift-F3**, **Shift-Ins**) and count it there.

For a quick word count, the speller also counts: **Ctrl-F2**, **6** (Count).

**In other programs and files:** **3** Copy to Clipboard gives the figures to any program as a tab-separated table.

**Limits:** WordPerfect 6.2 also shows sentences, average word length, average and maximum words per sentence and the approximate size of the document; this screen does not.

## Links and bookmarks (Ctrl-F5, 8)

Press **Ctrl-F5**, **8** (Link/Bookmark):

```
1 Hyperlink; 2 Bookmark; 3 Go to Bookmark; 4 Open Link at Cursor; 5 Bookmark List; 6 Hypertext: 0
```

(**6** Hypertext is an extra and goes away with the other extras; **5** Bookmark List stays.)

**Alt-F5** (Mark Text), **8** Bookmark/Link opens the same menu. It stands there because WordPerfect 6 has Bookmark and Hypertext on that key. That choice is one of the WordPerfect 6 extras and can be hidden (see [Two Interfaces, One Program](Two-Interfaces-One-Program)); Ctrl-F5, 8 is always there.

| Choice | 5.1 keys | 6.2 keys |
|---|---|---|
| Hyperlink | **Ctrl-F5**, **8**, **1** or **Alt-F5**, **8**, **1** | **Alt-F5**, **6** Hypertext, **1** Create Link (see *6 Hypertext* below) |
| Bookmark | **Ctrl-F5**, **8**, **2** or **Alt-F5**, **8**, **2** | **Alt-F5**, **5** Bookmark, **3** Create |
| Go to Bookmark | **Ctrl-F5**, **8**, **3** or **Alt-F5**, **8**, **3** | **Alt-F5**, **5** Bookmark, **1** Find |
| Open Link at Cursor | **Ctrl-F5**, **8**, **4** or **Alt-F5**, **8**, **4** | **Alt-F5**, **6** Hypertext, **4** Jump/Run |
| Bookmark List (the Bookmark box) | **Ctrl-F5**, **8**, **5** or **Alt-F5**, **8**, **5** | **Alt-F5**, **5** Bookmark |
| Hypertext (all choices) | **Ctrl-F5**, **8**, **6** or **Alt-F5**, **8**, **6** | **Alt-F5**, **6** |

In the 6.2 interface **Ctrl-F5**, **8** works too: it opens the box *Link/Bookmark* with the same six numbers. The menu bar has **Edit**, **Bookmark...** and **Tools**, **Hypertext...**.

### 1 Hyperlink

Makes a clickable link to a web page, an e-mail address or a bookmark in the document.

1. Put the cursor where the link should go.
2. Press **Ctrl-F5**, **8**, **1**.
3. At `Address (URL, e-mail or #bookmark):` type the address, for example:
   - `www.example.com` (`https://` is put in front if needed),
   - an e-mail address (it becomes an e-mail link; `mailto:` is put in front),
   - `#Chapter2` (a bookmark in this document).
4. Press **Enter**.

The address itself is inserted as the link text, between the codes **[Link:address]** and **[Link End]**; for a bookmark the name without the `#`. To have other words as the link text, open [Reveal Codes](Reveal-Codes), type the words between the two codes and delete the address there.

Links are saved as real hyperlinks in Word, PDF and HTML files.

**Words of your own as the link:** type the words, mark them as a Block, then press **Ctrl-F5**, **N** (at `Create a comment?`), **8**, **1** and type the address. The blocked words become the link. **Alt-F5**, **6** (Bookmark/Link), **1** does the same. *6.2 interface: with Block on, **Ctrl-F5**, **8**, **1**, or **Alt-F5**, **6**, **1**.* If the Block is itself an address (it has a full stop and no space), it is offered as the address.

### 2 Bookmark

Marks a place in the document with a name. Type the name at `Bookmark name:` and press **Enter**. Code: **[Bookmark:name]**.

### 3 Go to Bookmark

Type the bookmark name at `Go to bookmark:` (the first bookmark is offered) and press **Enter**. The cursor jumps there. If there is no bookmark of that name: `ERROR: Bookmark not found`.

The **QuickMark** is a bookmark that is set and found with one key each (**Ctrl-Q**, **Ctrl-F**): see [Editing Basics](Editing-Basics).

### 4 Open Link at Cursor

Opens the link the cursor is in: a web address opens in your web browser, an e-mail address in your e-mail program, a bookmark link jumps to the bookmark. If there is no link at the cursor: `No link at the cursor`.

Other ways to open a link:

- **Ctrl + click** on the link with the mouse;
- in Reveal Codes, put the cursor on the **[Link:…]** code and press **Enter**.

### 5 Bookmark List

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Ctrl-F5**, **8**, **5** Bookmark List (or **Alt-F5**, **8**, **5**) |
| 6.2 | **Alt-F5**, **5** Bookmark, or **Edit**, **Bookmark...** |

The box **Bookmark** lists all bookmarks of the document with their type: *Place* (a point in the text) or *Block* (a marked piece of text). Use it to jump to a bookmark, or to rename, move or delete bookmarks without looking for their codes.

1. Open the box. The bookmarks are listed by name.
2. Move to a bookmark with the arrows, or press **N** (Name Search) and type the beginning of its name.
3. Press the number of what you want to do:

| Key | Action |
|---|---|
| **1** Find | The cursor goes to the bookmark. **Enter** on a bookmark and a double click do the same. |
| **2** Find and Block | For a bookmark of the type Block: goes there and turns Block on over the marked text. |
| **3** Create | Asks for a name; the words after the cursor are offered. With Block on, the bookmark marks the Block: a code in front of it and one of the same name behind it. |
| **4** Rename | A new name for the bookmark (the old one is offered). |
| **5** Delete | Removes the bookmark; the text stays. |
| **6** Move | Brings the bookmark to where the cursor is in the document. |
| **N** Name Search | Type the beginning of a name. |
| **S** Set QuickMark in Document on Save | When checked, every save puts the QuickMark where the cursor is, so that **Ctrl-F** finds the place you left. |

The box also names the two QuickMark keys, **Ctrl-Q** and **Ctrl-F** (see [Editing Basics](Editing-Basics#quickmark-ctrl-q-ctrl-f)). If the document has no bookmark, the status line says `No bookmark in this document: 3 creates one`.

**In other programs and files:** Word files and WordPerfect 6 files (.wpd) keep the bookmarks, the QuickMark included; a WordPerfect 5.1 file (.wp5) does not. See [Files and Formats](Files-and-Formats).

**Limits:** in the 5.1 interface choice 5 stays when the extras are hidden.

### 6 Hypertext

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Ctrl-F5**, **8**, **6** Hypertext (or **Alt-F5**, **8**, **6**) |
| 6.2 | **Alt-F5**, **6** Hypertext, or **Tools**, **Hypertext...** |

Hypertext links jump to a bookmark in this document or in another document, or run a macro. Use them for a document that people read on the screen, for example a list of contents whose entries take you to the chapters.

In the 6.2 interface the choices are the box **Hypertext**; in the 5.1 interface they stand on the bottom line, `1 Create; 2 Edit; 3 Delete; 4 Jump; 5 Return; 6 Next; 7 Previous; 9 Active: 0`, with `Hypertext is Active: No` (or Yes) on the line above. After **9** the menu stays open; leave it with **Enter** or **Esc**.

| Choice | What it does |
|---|---|
| **1** Create Link | The box **Create Hypertext Link** (below). With Block on, the Block becomes the text of the link; without one, the target is put in as the text. |
| **2** Edit Link | The same box for the link at the cursor: another target or another look. |
| **3** Delete Link(s) | Takes away the link codes at the cursor (with Block on: of every link in the Block); the text stays. |
| **4** Jump/Run | Follows the link at the cursor: jumps to the bookmark or the other document, runs the macro, or opens the address. |
| **5** Return from Jump | Goes back to where the last jump started, also into the other document. Several jumps are gone back one by one. |
| **6** Go to Next Link, **7** Go to Previous Link | The cursor goes into the next or the previous link. |
| **8** Edit Hypertext Style | In the 6.2 box only, dim: there is no hypertext style to edit. |
| **9** Hypertext is Active | While it is checked, **Enter** in the text of a link and a plain click on it follow the link (instead of starting a new line). It is on until you switch it off or leave the program. In the 6.2 box **Cancel** puts it back as it was. |

**Create Hypertext Link** has two groups:

- *Hypertext Action*: **1** Go to Bookmark (a bookmark of this document), **2** Go to Other Document with **B** Bookmark (a bookmark in that document; empty: its start), **3** Run Macro (the name of a macro, of 5.1 or of 6.x, as at Alt-F10), and the extra **4** Web or E-mail Address.
- *Hypertext Appearance*: **5** Highlighted Text (the text is underlined) or **6** Button (Graphic) (the text is bold and shadowed, and so it prints). The 5.1 interface calls it **6** Button.

To make a link:

1. Mark the words of the link as a Block (without a Block, the target itself is put in as the text of the link).
2. Choose **1** Create. The box opens with the cursor in the field of **1** Go to Bookmark: type the bookmark name there.
3. For another action, first press **Enter** to end the field, then press the number of the action (**2**, **3** or **4**) and type its field. For **2**, press **B** afterwards for the bookmark in the other document.
4. Press **Enter** to end the field, then **5** or **6** for the look.
5. Press **F7**, or **Enter** when no field is being typed. **Esc** cancels.

In the 5.1 interface the same box is drawn in the lower part of the screen.

The targets are kept in the `[Link:…]` code: `#name` for a bookmark, `doc:file#name` for another document, `macro:name` for a macro. Reveal Codes shows a button as `[Hypertext Button]` behind the `[Link:…]` code.

**In other programs and files:** in a Word file a link to another document or to a macro is written as an ordinary hyperlink and does not work there.

**Limits:** 6.2's **8** Edit Hypertext Style is not here: the look of a link is one of the two fixed looks above.


## Document summary (Shift-F8, 3, 5)

*6.2 interface: **Shift-F8**, **4** Document, **4** Summary, or **File**, **Summary...**; see [The summary in the 6.2 interface](#the-summary-in-the-62-interface).*

**Shift-F8** (Format), **3** (Document), **5** (Summary) holds information about the document:

1. Descriptive Name
2. Subject/Account
3. Author
4. Typist
5. Comments

Press the number, type the text, and press **Enter**. **F7** returns to the document. The summary is saved with the document and appears in Word under *File, Info, Properties*. The pull-down menu has it under **File**, **Summary**.

As in 5.1, **Shift-F10** (Retrieve) fills the summary from the document (see *Extract* below), and **Del** removes the summary after the question `Delete Document Summary? No (Yes)`. The bottom line names both: `(Retrieve to capture; Del to remove summary)`.

### More fields, Extract, Print, Save and Setup

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F8**, **3**, **5**, then the letters below |
| 6.2 | The buttons of the box Document Summary (see [below](#the-summary-in-the-62-interface)) |

WordPerfect 6 gives the summary more fields, and lets you fill it from the text, print it or save it as a file of its own. In the 5.1 interface these extras stand below the five choices on letters of their own. They are not shown when Setup hides the extras (**Shift-F1**, **2**, **X**).

| Key | What it does |
|---|---|
| **Y** Descriptive Type | A word for the kind of document: Letter, Memo, Invoice. |
| **O** Account | The account, apart from the subject. |
| **K** Keywords | Words to find the document by. |
| **X** Extract from the Document (or **Shift-F10**) | Fills the summary from the document. |
| **P** Print the Summary (or **Shift-F7**) | Prints the summary. |
| **F** Save the Summary to a File (or **F10**) | Asks `Save summary as:` and writes the summary into a file of its own. If the file exists, choose **1** Replace or **2** Append. |
| **U** Summary Setup (or **Shift-F1**) | The screen Document Summary Setup (below). |

**Extract** takes from the document what it can:

- **Subject**: the text behind the subject search text (`RE:` unless Setup says otherwise), up to the end of that line. Capital and small letters are the same.
- **Abstract** (Comments): the first 400 characters of the document.
- **Author** and **Typist**: those of the summary you made last.
- **Descriptive Type**: the default type from Setup, if the summary has none.

What you had typed in the other fields stays.

**Document Summary Setup** has three choices:

| Choice | Meaning | Standard |
|---|---|---|
| **1** Subject Search Text | The text a subject line begins with. | `RE:` |
| **2** Default Descriptive Type | The type a new summary starts with. | empty |
| **3** Create Summary on Exit/Save | **Yes**: when you save or leave a document that has no summary, the summary appears first. Fill it in (or not) and press **F7**; the save goes on. | No |

The printed and the saved summary are the same text: the file name, the date of the last save, the fields, and the abstract.

### The summary in the 6.2 interface

**Shift-F8**, **4** Document, **4** Summary (or **File**, **Summary...**) opens the box **Document Summary**. It lists the Revision Date and the eight fields: Descriptive Name, Descriptive Type, Author, Typist, Subject, Account, Keywords, Abstract. Move the bar with the arrows and type; **Enter** takes the text and goes to the next field.

| Button | Key |
|---|---|
| Setup | **Shift-F1** |
| Extract | **Shift-F10** |
| Print | **Shift-F7** |
| Save | **F10** |
| Delete | **F9** |
| OK | **F7** |
| Cancel | **Esc**: puts back the summary as it was when the box opened |

**Limits:** The fields are the eight above; 6.2 lets you choose further fields and their order, this program does not. A 5.1 file keeps the five fields of 5.1 and the type. The Revision Date is the date of the file on disk.
