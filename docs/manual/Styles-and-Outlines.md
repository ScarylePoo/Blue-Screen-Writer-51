# Styles and Outlines

The keys on this page are those of the 5.1 interface. Where the 6.2 interface differs, its keys are given as *6.2 interface: …*; the complete list is in [The 6.2 Interface](The-6.2-Interface).

## Styles (Alt-F8)

A **style** is a named set of formatting codes, for example "Heading" (bold, large, centred) or "Quote" (indented from both sides, italics). Instead of putting the same codes in by hand each time, you switch the style on. If you later change the style, every place that uses it changes too.

Styles are saved inside the document. They are also exchanged with Word: they appear as Word styles.

### The style list

Press **Alt-F8**. The *Styles* screen lists the document's styles with their **Name**, **Type** and **Description**. If the document has no styles yet and a style library is set up (see below), the library's styles are brought in first. With the extras shown, the top line also reads `L List from: Document   P Copy` (see [Styles of WordPerfect 6](#styles-of-wordperfect-6)).

Move with the **arrow keys** (or click). The bottom line shows:

```
1 On; 2 Off; 3 Create; 4 Edit; 5 Delete; 6 Save; 7 Retrieve; 8 Update: 1
```

| Choice | What it does |
|---|---|
| **1 On** | Switches the highlighted style on at the cursor. With a Block on, a paired style is put around the Block. |
| **2 Off** | Switches the current paired style off (moves the cursor past its [Style Off] code). |
| **3 Create** | Creates a new style and opens the edit screen. |
| **4 Edit** | Edits the highlighted style. |
| **5 Delete** (or the **Delete** key) | Deletes the highlighted style: 1 Leaving Codes (its codes stay in the text where it was used), 2 Including Codes (the style codes are removed from the text), 3 Definition Only. |
| **6 Save** | Saves the document's styles to a style file. |
| **7 Retrieve** | Brings in the styles of a style file (or of any document). If names clash, you are asked `Replace Existing Styles?`. |
| **8 Update** | Brings in the styles of the style library set up in Setup. |
| **N** | Name search: type the start of a style name. |

In the 5.1 interface, as in 5.1: **Home**, **Home**, **Up** / **Down** goes to the first / last style; **Home**, **Up** / **Down** to the first / last style on the screen, and pressed again a screen further.

**F7**, **Esc**, **Space** or **0** leave the list.

#### The Style List in the 6.2 interface

In the 6.2 interface **Alt-F8** (or **Layout**, **Styles**) opens the box **Style List**. The top line chooses where the styles come from (`Styles from: (■) Document ( ) Personal Library ( ) Shared Library`). The styles stand in a list with Name, Type and Description, and the choices under it:

```
 1.→Select    3. Edit...   5. Copy...     7. Save...      9. Mark
 2. Create... 4. Delete... 6. Options...  8. Retrieve...  N. Name Search
 F. Off  U. Update   • library or system  ◦ shared library      Close
```

| Choice | 5.1 keys in Styles | 6.2 keys in the Style List |
|---|---|---|
| Select (switch the style on) | **1** or Enter | **1**, **S** or Enter |
| Create | **3** | **2** or **C** |
| Edit | **4** | **3** or **E** |
| Delete | **5** | **4** or **D** |
| Copy (to the document, a library, or under another name) | **P** (an extra) | **5** or **P** |
| Options (libraries, system styles) | — | **6** or **O** |
| Save | **6** | **7** or **V** |
| Retrieve | **7** | **8** or **R** |
| Mark (for Copy and Delete) | — | **9** or **M** |
| List the document's styles / the personal library / the shared library | **L** (an extra: the next one) | **T** / **L** / **H** |
| Off | **2** | **F** |
| Update | **8** | **U** |
| Name Search | **N** | **N** |

A mark between name and type says where a style of the document comes from: **•** the personal library or the system styles, **◦** the shared library (it is the same as there). A style without a mark was made or changed in the document. (The 5.1 Styles screen shows no marks.) An empty list says `No styles yet: 2 Create, 8 Retrieve`. Copy, the libraries, Options and Mark are described under [Styles of WordPerfect 6](#styles-of-wordperfect-6) below.

### Types of style

| Type | How it works | Codes |
|---|---|---|
| **Paired** | Has a start and an end: switch it on, type, switch it off. Good for headings and quotations. | [Style On:Name] … [Style Off:Name] |
| **Open** | Switched on once and stays in effect, like a format code. Good for a document's basic layout (margins, font). | [Open Style:Name] |
| **Outline** | Holds a paragraph number definition: an outline style (see [Outline styles](#outline-styles)). | |
| **Paragraph** (from WordPerfect 6: in the 6.2 interface, and in 5.1 as an extra) | Always covers whole paragraphs: switched on, it goes around the paragraph at the cursor (or every paragraph a Block touches) and takes the place of another paragraph style there. | [Para Style:Name] … [Para Style End:Name] |
| **Character** (6.2 interface) | The paired style under the name 6.x gives it. | [Char Style On:Name] … [Char Style Off:Name] |

Reveal Codes names the code by the type of the style: a paired style of 5.1 keeps [Style On:Name] and [Style Off:Name]. In the Create Style box of the 6.2 interface the types are Paragraph, Character and Open; an Outline style is made with [Outline styles](#outline-styles).

### Creating or editing a style

On the Styles screen press **3** (Create) or **4** (Edit). The *Styles: Edit* screen shows:

1. **Name** — type a name and press Enter.
2. **Type** — 1 Paired, 2 Open, 3 Outline; with the extras shown also 4 Paragraph.
3. **Description** — a short explanation shown in the list.
4. **Codes** — opens an editing screen with Reveal Codes. Put in the codes you want, using the normal keys (for example **F6** for bold, **Shift-F8** for margins). For a paired style there is a **[Comment]** code: codes **before** it are applied when the style is switched on, codes **after** it when it is switched off. An attribute key pressed before the [Comment] (**F6**, **F8**, a size) is meant for the text of the style: its off code is put after the [Comment] when you leave. Press **F7** when done. In this screen the Style list cannot be changed: Alt-F8 does nothing there in the 5.1 interface (as in 5.1); in the 6.2 interface the list opens, but Create, Edit, Delete, Save, Retrieve, Update and Copy do nothing (the same in Initial Codes). The codes go back into the style of that name.
5. **Enter** (paired styles only) — what the Enter key does while the style is on: 1 **Hrt** (a normal new line; the screen then shows `HRt`), 2 **Off** (switches the style off), 3 **Off/On** (switches it off and on again, so each paragraph gets the style).

Press **F7** to go back to the list.

*6.2 interface: Create opens the box **Create Style** first (**1** Style Name, **2** Style Type: Paragraph, Character or Open, **3** From the Current Paragraph, a check box; type the name and press Enter for OK, or Tab to reach the other choices). Then, and for Edit, the box **Edit Style** opens with **1** Style Name, **2** Description, **3** Style Type, **B** Based On, **4** Style Contents, **5** Show Style Off Codes (the contents box shows the off codes too) and **6** Enter Key Action. Choose **OK** (F7) to go back to the list.*

With the extras on, the 5.1 screen *Styles: Edit* has **B** Based On, and **5** Enter has a fourth choice, **4** Link. Both are described below.

### Using a style

- **Paired:** press **Alt-F8**, highlight the style, press **1** (On). Type the text. Press **Alt-F8**, **2** (Off) — or press **Enter** if the style's Enter key is set to Off.
- **With a Block:** mark the text, press **Alt-F8**, highlight the style, **1** (On).
- **Open:** press **Alt-F8**, highlight the style, **1** (On).

### Style libraries

A style library is a file of styles you use in many documents.

- Set its folder and name in **Shift-F1**, **6** Location of Files, **5** Style Files (directory, and Library Filename). If none is set, the program uses `STYLE\LIBRARY.STY` in its own folder, if that file exists. *6.2 interface: **Shift-F1**, **5** Location of Files, **5** Style Files.*
- **6 Save** writes a style file; **7 Retrieve** reads one; **8 Update** reads the library.
- Style files from WordPerfect 5.x (`.STY`) can be retrieved. Any document the program can open can also serve as a style source: its styles are taken.

### Styles of WordPerfect 6

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Alt-F8**; extras: **L** lists the document, the personal or the shared library (each press the next one), **P** Copy; in *Styles: Edit* **B** Based On and **5** Enter, **4** Link |
| 6.2 | **Alt-F8** or **Layout**, **Styles**: **T** / **L** / **H** list the document / personal / shared library; **5** Copy, **6** Options, **9** Mark; in Edit Style **B** Based On and **6** Enter Key Action |

**The personal and the shared library.** Two style files can be named in Setup: the personal library (Library Filename) and the shared library (Shared Library Filename), for example one of your own and one on a server for a whole office. Set them in **Shift-F1**, Location of Files, **5** Style Files, or in the Style List with **6** Options, **1**. A name without a folder is looked for in the style folder. A library whose file does not exist yet is empty; the first style put into it makes the file.

To work on a library, switch the list to it (6.2: **L** or **H**, and **T** back to the document; 5.1: **L**, which goes from Document to Personal Library to Shared Library and back, as the top line shows). Create, Edit and Delete then change the library file at once; the document is not changed. **Select** (1) takes a library's style into the document (with the styles it is based on) and switches it on. A library that has no file cannot be listed: the program says so and the list stays where it is. The personal library is `STYLE\LIBRARY.STY` next to the program until you name another; the shared library must be named first (see [Setup](Setup)).

**Copy** (6.2: **5**, the box `Copy the Style to`; 5.1: **P**, the prompt `Copy to: 1 Document; 2 Personal Library; 3 Shared Library`) asks where to: Document, Personal Library or Shared Library. If that place has a style of the same name, you are asked whether to replace it. Copied to the place it comes from, it asks for a new name and makes a second style with the same contents. Styles it is based on or links to come along.

**Mark** (6.2: **9**) marks the highlighted style (a `*` in front of it) and goes to the next one; press it again to take the mark away. While styles are marked, Copy and Delete act on all of them.

**Options** (6.2: **6**, the box `Style Options`): **1** Library Files (Personal and Shared), **2** List the Styles Made by the User, **3** List the System Styles. 2 and 3 hold while the list is open. With 3 on, the system styles the document has not got are listed too, with the mark **•**.

**System styles.** These styles come with the program and need no file: `Heading 1` to `Heading 8` (paragraph styles: large, bold, italic and so on, getting smaller), `InitialCodes`, and `HeaderA`, `HeaderB`, `FooterA`, `FooterB`, `WatermarkA`, `WatermarkB`, `Footnote`, `Endnote` and `Caption`. Selecting or editing one copies it into the document; from then on the copy in the document counts. Deleting it asks `Reset … to the system style?` and takes the copy away (the codes in the text stay). `InitialCodes` opens the document's initial codes. The styles named for a place are empty at first; once the document has one with codes, those codes are put in front of the text of every header, footer, watermark, footnote, endnote or box caption of that kind.

**Based On.** A style can be based on another one: the codes of that style come first, then its own; at the end its own off codes come first, then those of the other style. Change the base style and every style based on it changes too. In Edit Style press **B** and type the name (empty: none). A system style named there is taken into the list. A style cannot be based on itself, not even through others: the program says so and keeps the old setting. Renaming a style keeps what is based on it; deleting it leaves the others without a base.

**Enter key action and link.** For a paired, paragraph or character style, Enter can 1 insert a hard return, 2 switch the style off, 3 switch it off and on again, or 4 switch it off and **link to** another style (6.2 box: `Insert a Hard Return`, `Style Off`, `Off, Then On Again`, `Off, Then Link to...`). For 4 type the name of the style that Enter switches on next (for example a heading followed by body text). The box shows `Link: name`. Choosing 1 to 3 takes the link away.

**Create from the current paragraph** (Create Style, **3**): the new style gets the codes in effect at the cursor's paragraph that differ from the document's defaults: font, attributes that are on, justification, line spacing, left and right margins, tab set and the paragraph margins (left, right, first line, spacing between paragraphs). For a character style only the font and the attributes are taken. A new paragraph style switches off and on again at Enter.

**What files keep:**

| File | Types, Based On, link | Library |
|---|---|---|
| The program's own .docx | Paragraph and character styles and "based on" as Word has them; the rest as the program's own data | — |
| WordPerfect 6 (.wpd) | Written as the codes the styles stand for. Read: the types of the styles; their contents are not read | — |
| RTF, OpenDocument, WordPerfect 5.1 | The codes the styles stand for | — |
| Style files (Save, libraries) | Everything | Personal and shared library are such files |

**Limits:** the (Auto) style types of 6.2 are not there. Based On is a choice of the Edit Style box, not a code in the style's contents. Options 2 and 3 are not saved. There is no list of style names to pick from for Based On and Link: type the name.

## Outlines and paragraph numbering (Shift-F5)

Press **Shift-F5** (Date/Outline):

```
1 Date Text; 2 Date Code; 3 Date Format; 4 Outline; 5 Para Num; 6 Define: 0
```

Choices 1 to 3 are described in [Formatting](Formatting#date-shift-f5).

*6.2 interface: outlines have a box of their own, **Ctrl-F5**: see [The Outline box of the 6.2 interface](#the-outline-box-of-the-62-interface). **Shift-F5** opens the Date box; there **O** opens the Outline box, **P** is Para Num and **D** is Define (these letters work but are not shown). Para Num and Define have the same numbers as in 5.1.*

### 4 Outline

```
Outline: 1 On; 2 Off; 3 Move Family; 4 Copy Family; 5 Delete Family
```

With the extras on there is a **6** Outline Style: see [Outline styles](#outline-styles).

**1 On** switches **outline mode** on ([Outline On]); the status line shows *Outline*. In outline mode:

- **Enter** starts a new numbered paragraph at the same level.
- **Tab**, right after the number, moves the paragraph one level **down** (I. becomes A.).
- **Shift-Tab**, right after the number, moves it one level **up**.
- Pressing **Enter** on an empty numbered line moves the number down, so you can add blank lines.

Numbers are adjusted automatically when you add, delete or move paragraphs.

**2 Off** switches outline mode off ([Outline Off]).

A **family** is a numbered paragraph together with all the paragraphs below it at deeper levels (for example section II. with its A., B., 1., 2.). Put the cursor on the paragraph number, then:

- **3 Move Family** — cuts the family out; move the cursor and press **Enter** to put it back elsewhere.
- **4 Copy Family** — copies it; move the cursor and press **Enter**.
- **5 Delete Family** — deletes it after asking `Delete Outline Family?`.

The numbers are corrected automatically.

### The Outline box of the 6.2 interface

**Ctrl-F5**, or **Tools**, **Outline**, **Outline Options**:

| Choice | What it does |
|---|---|
| **1 Begin New Outline** | Pick a style in the list; the first item starts at the cursor. Text before the cursor keeps its line, text behind it becomes the item. The numbers start again at 1 |
| **2 Insert Outline Level (1-8)** | Type the level: the paragraph becomes an item on it at once. **Enter** takes the level shown |
| **3 Outline Style** | Pick a style in the list: the whole outline the cursor is in changes to it |
| **4 Set Paragraph Number** | Type a number (`5`, or `2.3` for level 2) and press **Enter**: the numbering goes on from there |
| **5 End Outline** | The outline ends at the cursor; what follows is ordinary text |
| **6 Adjust Levels** | Next Level, Previous Level, Change to Body Text, Change to Outline Level. They change the paragraph at the cursor alone, not the items under it; with Block on, every paragraph in the block |
| **7 Display Outline Bar** | The Outline Bar on or off |
| **8 Edit in Outline Mode** | Outline Edit, the same as **Ctrl-O** |
| **9 Hide/Show** | **-** Hide Family, **+** Show Family, Show Levels (1 to 8 or All), Hide Outline (only the body text stays on the screen), Hide or Show Body Text |
| **M Move/Copy** | Move, Copy or Cut the family at the cursor, or Paste. After Move and Copy go to the new place and press **Enter**. With Block on it is the block that is moved |

**6**, **9** and **M** open their group in the box, and its entries get numbers. **Esc** closes the whole box. What cannot be used at the cursor is dimmed. The menu **Tools**, **Outline** has the same choices.

In this interface a new item has an indent behind its number. **Enter** at the end of an item starts the next one on the same level; **Enter** in body text starts another paragraph of body text. **Ctrl-T** (when the Ctrl-letter keys work as in 6.2) changes between the two.

### 5 Para Num

Inserts a single paragraph number outside outline mode.

At `Paragraph Level (Press Enter for Automatic):`

- press **Enter** for an automatic number, whose level follows the tab position where it stands ([Par Num:Auto]);
- or type a level from **1** to **8** for a fixed level ([Par Num:2]).

### 6 Define

The *Paragraph Number Definition* screen sets how numbers look, from the cursor on:

| Option | What it does |
|---|---|
| **1 Starting Paragraph Number** | The number to start with (for example `3` or `1.4` for several levels); `0` counts as `1`. A definition from a WordPerfect 5.1 file that changes only the look of the numbers goes on counting where the numbers are: the screen shows `1` for it, as 5.1 does, and a number typed here makes it start there. |
| **2 Paragraph** | The style 1. a. i. (1) (a) (i) 1) a) |
| **3 Outline** | The style I. A. 1. a. (1) (a) i) a) |
| **4 Legal (1.1.1)** | The style 1 .1 .1 .1 … (1.1, 1.1.1 …) |
| **5 Bullets** | Bullet characters at every level |
| **6 User-defined** | Type your own: levels 1–8 separated by spaces. `1` = Arabic numbers, `a`/`A` = lower/upper letters, `i`/`I` = lower/upper Roman numerals, with any punctuation around them, for example `1. a) (i)`; any other character is used as a bullet. |
| **Attach Previous Level** | For each level 2–8: Yes means the number includes the higher levels (1.1, 1.1.1). |
| **7 Enter Inserts Paragraph Number** | Yes: in outline mode, Enter inserts a number. |
| **8 Automatically Adjust to Current Level** | Yes: the level follows the tab position. |
| **9 Outline Style Name** | The name of an Outline style to use for the levels. |

Press **F7** (or Enter) when done. A **[Par Num Def]** code is inserted. This screen looks the same in the 6.2 interface.

### Outline styles

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F5**, **4** Outline, **6** Outline Style (an extra) |
| 6.2 | **Ctrl-F5**, **3** Outline Style (or **1** Begin New Outline); or **Tools**, **Outline**, **Outline Style** |

An outline style is a named numbering definition. Use one to switch a whole outline to another numbering in one step, or to keep a numbering of your own under a name. The list (5.1 interface: the screen `Outline Styles`; 6.2 interface: the box `Outline Style List`) holds the predefined ones, marked `*` (6.2 interface: **•**): Bullets, Headings, Legal (1 1.1 1.1.1), Legal 2 (1 1.01 1.01.01), Numbers, Outline (I. A. 1. a.) and Paragraph (1. a. i.), and those of the document. The line above the list names the one in effect at the cursor (`In use:`).

1. **1 Select** (or Enter) puts a **[Par Num Def]** code of that style at the cursor. In the 6.2 interface the whole outline the cursor is in changes, from its first item on.
2. **2 Create** asks for a name (`Outline Style Name:`) and opens the Paragraph Number Definition screen (titled `Outline Style: name`), starting from the numbers in effect at the cursor. Set the numbers and press **F7**: the style is kept in the document's style list as a style of type Outline.
3. **3 Edit** opens the same screen for a style. Editing a predefined one puts a copy of it into the document.
4. **4 Delete** takes an outline style of the document away (a predefined one cannot be deleted).

The codes of each level can be set with paragraph styles named after the outline style and the level, for example `Mine 1` to `Mine 8`; Headings uses `Heading 1` to `Heading 8`.

**What files keep:** outline styles are styles of the document: the program's own files and style files keep them; other formats get the [Par Num Def] codes.

**Limits:** A file in a WordPerfect format cannot hold the definition of Legal 2: the numbers are written there as text; Word (.docx), RTF and OpenDocument files keep it. The outline style list shows only the document's outline styles, not those of the libraries; it has no Copy, Options, Save, Retrieve or Mark.

### Outline Edit and the Outline Bar

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | Outline Edit: **Ctrl-O**, or **Tools**, **Outline**, **Edit Outline** on the menu bar. Outline Bar: **Tools**, **Outline**, **Outline Bar**, or **Shift-F1**, **2** Display, **O** Outline Bar |
| 6.2 | Outline Edit: **Ctrl-O**, or **Ctrl-F5**, **8**. Outline Bar: **View**, **Outline Bar**, or **Ctrl-F5**, **7**. Also **Tools**, **Outline**, **Change to Body Text** or **Change to Outline Level** (**Ctrl-T** when the Ctrl-letter keys work as in 6.2), the same as **T** and **#** in Outline Edit |

Outline Edit and the Outline Bar are two ways to rearrange an outline without retyping it: move a section with everything under it, change its level, or show only the headings. They work on any paragraph numbers, in outline mode or not.

1. Put the cursor in the outline.
2. Press **Ctrl-O** (a key 5.1 does not use). The bottom line starts with `Outline Edit:` and names the keys.
3. Use the keys of the table below. While Outline Edit is on, nothing can be typed.
4. Press **F7** (or **Enter**, **Esc**, **Ctrl-O**) to end it.

| Key in Outline Edit | What it does |
|---|---|
| **Up**, **Down** | To the outline item before / after (items that are shown) |
| **PgUp**, **PgDn** | To the item before / after on the same level or a higher one |
| **Tab** or **Ctrl-Right** | The family at the cursor goes one level down (I. becomes A.) |
| **Shift-Tab** or **Ctrl-Left** | The family goes one level up |
| **Ctrl-Up**, **Ctrl-Down** | The family changes places with the family above / below it on the same level |
| **1** to **8** | Show the outline down to that level |
| **A** (or 0) | Show all levels |
| **B** | Hide the body text, or show it again |
| **-** | Hide Family: hide the sub-levels of the item at the cursor |
| **+** | Show Family: show it again |
| **#** | The paragraph at the cursor becomes an outline item (a number and an indent) |
| **T** | The outline item at the cursor becomes body text (its number is taken away) |
| **Ctrl-Z** | Undo; **Alt-F3** Reveal Codes |

**The Outline Bar** has the same functions as buttons for the mouse. It is a line at the top of the screen and can stay there while you write:

```
  #   T   ◄   ►   ▲   ▼   -   +  Show 12345678  All   Hide Body   Edit
```

The arrows are level up, level down, move family up, move family down; **-** and **+** are Hide Family and Show Family. A click on a digit shows the outline down to that level. **Edit** starts Outline Edit. Switch the bar on and off with the keys in the table at the top of this section. The menu bar also has **Show Levels**, **Hide/Show Body Text**, **Hide Family** and **Show Family** under **Tools**, **Outline** (6.2 interface: Show Levels is in the Outline box, **Ctrl-F5**, **9**).

What the words mean here:

- An **outline item** is a paragraph with a paragraph number. Its **level** is that of the number: for an automatic number, one more than the tabs in front of it; for a number with a fixed level, that level. Changing the level puts a tab in or takes one out (or changes the fixed level).
- A **family** is an item with everything under it: the items of deeper levels and the text in between. Level changes and moves always take the whole family. A family never leaves the family it is in: it does not move past a number of a higher level.
- **Body text** is every paragraph without a number from the first outline item on, up to an [Outline Off] code if there is one. Text above the first item (a title) is not body text and always stays on the screen. Tables are never hidden.

**Showing less: the collapsed outline.** Show levels 1 to 8 hides the items below that level, with the body text under them. Hide Body hides all body text. Use them to see the structure, or to move a long section by moving its one heading line.

- What is hidden is **not deleted**. It is only not shown on the edit screen (text screen, Page Mode and Graphics Mode alike). The status line says what is shown (`Levels 1-2`, `Body hidden`), and the bar marks the level in use.
- **Saving, exporting and printing always take the whole document**, whatever is shown (a hidden family is the exception: see below).
- The collapsed view belongs to the open document and is **not saved**: a document always opens with everything shown. Each of the nine documents has its own.
- The cursor skips hidden text, as it skips hidden codes: no arrow key and no mouse click ends inside it, so nothing can be typed into it or deleted from it by accident. Backspace and Del remove only what is on the screen. If you delete the return at the end of a shown line, the hidden paragraph that followed joins that line and so becomes visible.
- What you type is always seen: a paragraph you are writing stays on the screen even if it counts as hidden (new body text while Hide Body is on, an item you moved to a hidden level). It is folded away when you go on to another paragraph and change something there.
- If a search, Go To or a bookmark lands in hidden text, that paragraph is shown.
- A **Block** that runs across hidden text contains it: deleting, moving or copying the block takes the hidden text along. That is how a whole family is moved by its heading. Ctrl-Z and Undelete bring it back.
- Reveal Codes shows all codes, hidden ones too, and the cursor can go anywhere in it.

**Hiding one family.** Put the cursor on an outline item (or in the text under it) and press **-** in Outline Edit, click **-** on the Outline Bar, or choose **Tools**, **Outline**, **Hide Family**. The items under it are hidden with their body text; the item itself and the text right under it stay on the screen, as in 6.2. **+** (Show Family) with the cursor on that item shows them again. Unlike the collapsed view, a hidden family **belongs to the document**:

- It is saved with the document (in the program's own .docx and in .bsw files) and is still hidden when the document is opened again. Reveal Codes shows a `[Hidden Family]` code behind the number of the item; deleting that code shows the family again.
- A hidden family **does not print** (and is not in the print preview). Exported to other formats (Word for other programs, RTF, ODT, HTML, WordPerfect 5.1 and 6) the text is written whole and the hiding is lost.
- It stays hidden whatever levels you show; Show All does not show it.

**In other programs and files:** Outline Edit changes ordinary paragraph numbers, tabs and text, so a saved file holds the outline as you arranged it. The collapsed view is not part of any file: saving, exporting and printing always take the whole document (but see hidden families above).

**Limits:**

- The status line counts pages and lines of what is shown. Use Show All before you rely on `Pg` and `Ln` or generate cross-references.
- A document with Delay Codes or a binding width cannot be shown collapsed.
- The bottom line of Outline Edit names the keys in short (`Outline Edit: Tab; Ctrl-Up/Dn; - +; 1-8 A B; F7`). The table above lists all keys.
