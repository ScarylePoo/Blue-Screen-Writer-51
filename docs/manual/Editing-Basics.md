# Editing Basics

This page covers everyday typing and editing: moving around, deleting, Undo, Block, Move and Copy, Search and Replace, and working with several documents.

Keys are given for the standard **Alternate keyboard** (Esc = Cancel, F1 = Help, F3 = Repeat). See [The Screen and Keyboard](The-Screen-and-Keyboard) if you use the original keyboard.

The keys on this page are those of the 5.1 interface. Almost all of them are the same in the 6.2 interface: there a menu on the bottom line appears as a box in the middle of the screen, with the same numbers. Where the 6.2 interface differs, its keys are given as *6.2 interface: …*; the complete list is in [The 6.2 Interface](The-6.2-Interface).

Some things on this page come from WordPerfect 6: QuickMark, the QuickMenu, dragging a Block, blocking with Shift, two Setup options for Block, Append to Clipboard, Initial Caps, the search options and code lists, the table of characters, and File New and Open as Copy. Each is marked *From WordPerfect 6.* None of them changes a 5.1 key. In the 5.1 interface they belong to the WordPerfect 6 extras: **Shift-F1**, **2**, **X** hides them (see [Two Interfaces, One Program](Two-Interfaces-One-Program)).

## Typing

Just type. Text wraps to the next line by itself at the right margin; press **Enter** only at the end of a paragraph. Enter inserts a hard return code **[HRt]**; the automatic line ends are soft returns **[SRt]**.

| Key | Effect | Code |
|---|---|---|
| **Enter** | End of paragraph | [HRt] |
| **Ctrl-Enter** | New page (hard page break) | [HPg] |
| **Tab** | Move to the next tab stop | [Tab] |
| **Shift-Tab** | Margin release (move left one tab stop) | [←Mar Rel] |
| **Home**, **Space** | Hard space: the two words are never split at a line end, and the space keeps its width when a fully justified line is stretched | [ ] |
| **Home**, **-** (minus) | Hard hyphen: a hyphen where the line is never broken | |
| **Ctrl-minus** | Soft hyphen: a place where a word may be hyphenated | |
| **Home**, **/** | Do not hyphenate the next word | [/] |
| **Home**, **Enter** | Invisible soft return: a line break point without a hyphen | [ISRt] |

**Insert and Typeover.** Normally, typed text is inserted and the rest of the line moves to the right. Press **Ins** to switch to **Typeover**: typed text replaces what is there. The word *Typeover* is shown on the status line. Press **Ins** again to go back.

**Repeat.** Press **F3** (Repeat; Esc on the original keyboard). The status line shows `Repeat Value = 8`. Type a number if you want a different count, then press a key or type a character: it is repeated that many times. Examples:

- **F3**, **20**, **Down arrow** moves the cursor down 20 lines;
- **F3**, **40**, **-** types 40 hyphens;
- **F3**, **Del** deletes 8 characters.

A very large number counts as in 5.1: from 65,536 on the count starts again at 0 (65,540 repeats 4 times). **Cancel** stops a long Repeat; the message shows how many are left. Keys pressed while it runs are carried out behind it; the mouse and dropped files do nothing until it has ended.

The standard value 8 can be changed in **Shift-F1**, **4** Initial Settings, **6** Repeat Value.

*6.2 interface: **Shift-F1**, **I** Initial Settings, **6** Repeat Value.*

## Moving the cursor

| Key | Moves the cursor |
|---|---|
| **Left** / **Right arrow** | One character |
| **Up** / **Down arrow** | One line |
| **Ctrl-Left** / **Ctrl-Right** | One word left / right |
| **Ctrl-Up** / **Ctrl-Down** | One paragraph up / down |
| **End** | To the end of the line |
| **Home**, **Left** | To the start of the line |
| **Home**, **Right** | To the end of the line |
| **Home**, **Up** | To the top of the screen; again: up one more screen |
| **Home**, **Down** | To the bottom of the screen; again: down one more screen |
| grey **-** (on the number pad) | Screen up (same as Home, Up) |
| grey **+** (on the number pad) | Screen down (same as Home, Down) |
| **Page Up** / **Page Down** | To the top of the previous / next page |
| **Home**, **Home**, **Up** | To the beginning of the document |
| **Home**, **Home**, **Down** | To the end of the document |
| **Home**, **Home**, **Home**, **Up** | To the very beginning, before all codes |
| **Home**, **Home**, **Home**, **Left** | To the start of the line, before all codes |
| **Alt-Left/Right/Up/Down** | In a table: to the neighbouring cell. Elsewhere: word left/right, paragraph up/down. |

### Go To (Ctrl-Home)

Press **Ctrl-Home**, or choose **Alt-=**, **Search**, **Go to**. The status line shows `Go to`. Then:

| Then press | Effect |
|---|---|
| a page number and **Enter** | Jumps to the top of that page. The number is the one the status line shows: in a document that starts with page 30, type `31` for its second page. As in 5.1 the search goes from the page of the cursor up (to a lower number) or down (to a higher one) and stops at the first page that has the number, or passes it; a number past the last page goes to the last page, one before the first to the first. |
| a character (for example **.**) | Jumps to just after the next occurrence of that character |
| **Up arrow** | Top of the current page |
| **Down arrow** | Bottom of the current page |
| **Right** / **Left arrow** | In text columns: the next / previous column |
| **Home**, then **Right** or **Left** | In text columns: the last / first column |

*6.2 interface: the same keys, or **Edit**, **Go to...** on the menu bar. The prompt is the same.*

### QuickMark (Ctrl-Q, Ctrl-F)

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Ctrl-Q** sets the QuickMark, **Ctrl-F** goes to it |
| 6.2 | The same keys, or the buttons **Set QuickMark** and **Find QuickMark** of the box Bookmark (**Edit**, **Bookmark**, or **Shift-F12**) |

A QuickMark is a place marker: you leave it where you are working, look something up elsewhere in the document, and jump back with one key.

1. Put the cursor where you want to come back to and press **Ctrl-Q**. The status line says `QuickMark set — Ctrl-F comes back here`.
2. Move anywhere in the document.
3. Press **Ctrl-F**. The cursor returns to the mark.

There is one QuickMark in a document: Ctrl-Q in a new place moves it. It is a bookmark with the name QuickMark, shown in Reveal Codes as **[Bookmark:QuickMark]**, so it is saved with the document and still there when you open it again. For bookmarks with names of your own, see [Document Information](Document-Information).

The Bookmark box (**Ctrl-F5**, **8**, **5**; 6.2 interface **Alt-F5**, **5**) can also set the QuickMark each time you save: see [Document Information](Document-Information#5-bookmark-list).

**In other programs and files:** the QuickMark is saved like any other bookmark. In a WordPerfect 6 file (.wpd) it is written as WordPerfect's own QuickMark.

**Limits:** if the document has no QuickMark, Ctrl-F only shows `No QuickMark in this document (Ctrl-Q sets one)`. The Ctrl-letter keys of 6.2 (Work Like row **C**) do not change Ctrl-Q and Ctrl-F.

### Mouse

Click to put the cursor anywhere. The mouse wheel scrolls. Drag across text to mark it as a Block; double-click a word to mark that word, click three times for its sentence and four times for its paragraph (as in 6.2). A click in the margin to the left of the text counts as a click at the start of that line, so two, three or four clicks there mark its first word, its sentence or its paragraph. A Block can be dragged to another place: see [Dragging a Block](#dragging-a-block). The right mouse button opens the menu bar, as in 5.1, or the QuickMenu (below).

### QuickMenu

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | Right mouse button, after **Shift-F1**, **O** Work Like, **R** Right Mouse Button, **2** 6.2 QuickMenu |
| 6.2 | The same (the right button opens the menu bar until you change this row) |

A QuickMenu is a short menu that opens where the mouse pointer is, with the things you do most often at that place. Use it if you like to work with the mouse.

1. Set the right button to the QuickMenu once: **Shift-F1**, **O**, **R**, then **2** (6.2 QuickMenu). Press **F7**.
2. Click with the right button on the text. A click outside a Block moves the cursor there first.
3. Choose with a click, with the arrows and **Enter**, or with the highlighted letter. Any other key (for example **Esc**) closes the menu without doing anything.

| Where you click | The QuickMenu offers |
|---|---|
| In the text | Paste, Block, Move..., Font..., Layout..., Table Edit (only in a table), Speller..., Reveal Codes, Bookmark..., Characters..., Go to... |
| On a Block | Cut, Copy, Paste, Append to Clipboard, Delete, Font..., Convert Case..., Speller..., Block Off |

The choices do the same as their keys: Move is **Ctrl-F4**, Font is **Ctrl-F8**, Layout is **Shift-F8**, Characters opens the [table of characters](#the-table-of-characters), Convert Case is **Shift-F3**, Table Edit is Table Edit itself (**Alt-F11** in the 6.2 interface). This is one of the rows of Work Like: see [Setup](Setup#o-work-like). The setting line is `like_rightclick=62`.

**Limits:** WordPerfect 6.2 has QuickMenus in the margins, on graphics boxes and lines, in headers and footers and on the Ruler as well; here there are only the two menus above. Cut, Copy and Paste use the clipboard of your system (see [The Windows clipboard](#the-windows-clipboard)).

## Deleting

| Key | Deletes |
|---|---|
| **Backspace** | The character to the left of the cursor |
| **Del** | The character at the cursor |
| **Ctrl-Backspace** | The word at the cursor |
| **Home**, **Backspace** | From the cursor to the start of the word |
| **Home**, **Del** | From the cursor to the end of the word |
| **Ctrl-End** | From the cursor to the end of the line |
| **Ctrl-Page Down** | From the cursor to the end of the page (asks first: `Delete Remainder of page?`) |
| **Block** then **Del** or **Backspace** | The marked Block (asks `Delete Block?`) |

**Hidden codes.** When Backspace or Del reaches a hidden code (for example a bold code) in the normal view, the program asks, for example `Delete [BOLD]? No (Yes)`. Press **Y** to delete it, or any other key to step over it. In Reveal Codes the code is deleted without asking, because you can see it. There you can also double-click a code to change it. See [Reveal Codes](Reveal-Codes).

*6.2 interface: for attribute codes (bold, underline…) there is no question, as in 6.2. Del deletes the character behind the code, Backspace the one in front of it; the codes themselves are deleted in Reveal Codes.*

## Undelete (Esc)

The program remembers your **last three deletions**. When no menu is open and no Block is on, press **Esc** (Cancel). The most recently deleted text appears at the cursor, highlighted, and the menu shows:

```
Undelete: 1 Restore; 2 Previous Deletion: 0
```

- **1** (or **R**) puts the highlighted text back at the cursor.
- **2** (or **P**, or **Up arrow**) shows the deletion before it; **Down arrow** goes forward again.
- Any other key closes Undelete without changing anything.

It works the same on the editing screen of a footnote, endnote, header, footer or the Initial Codes (and of a comment in the 6.2 interface; in the 5.1 interface Cancel asks `Cancel changes?` there, as in 5.1), and a code deleted on its own (such as the note number at the start of a footnote) comes back too. The three deletions are shared: text deleted in the document can be restored in a footnote, and the other way.

Tip: Undelete can be used to move text: delete it, move the cursor, press Esc, 1.

## Undo and Redo (Ctrl-Z, Ctrl-Y)

**Ctrl-Z** takes back the last change, step by step; **Ctrl-Y** puts back what Ctrl-Z took away. With the Ctrl-letter keys of 6.2 switched on (Work Like row **C**), Ctrl-Y is the next document and Redo is on the menu bar. The details are in [Safety: Undo, Recovery and Revisions](Safety-Undo-Recovery-and-Revisions#undo-and-redo).

Undo and Undelete work side by side: Undelete brings back deleted text at the cursor; Undo returns the whole document to how it was.

## Block (Alt-F4 or F12)

A **Block** is a piece of marked text. Many keys work on the Block instead of on the whole document.

1. Put the cursor at one end of the text.
2. Press **Alt-F4** or **F12**. *Block on* blinks on the status line.
3. Move the cursor to the other end. The marked text is highlighted. Shortcuts while Block is on:
   - type a character to extend the Block to its next occurrence (for example **.** extends to the end of the sentence);
   - **Enter** extends the Block to the end of the paragraph;
   - all cursor keys, Page Down, Ctrl-Home and so on work as usual.
4. Press the key for what you want to do.

With the mouse: **drag** across the text, **double-click** a word, click **three times** for a sentence or **four times** for a paragraph (also in the margin left of the text).

*6.2 interface: the same keys; also **Edit**, **Block** on the menu bar.*

To switch Block off without doing anything, press **Alt-F4** (or **F12**) again, or **Esc** (Cancel).

In Reveal Codes, the place where the Block starts is shown as **[Block]**.

A Block takes the bold, underline and other attributes of its text along, also when only one code of a pair is inside it: moved, copied, saved or undeleted text looks as it did, and so does the text it was taken from. Plain text put into bold or underlined text gets that attribute as well. The same holds for sorted lines and for outline families that are moved. Pairs that are not attributes (styles, columns, outline) are not completed: for them put both codes into the Block.

### Block with Shift and the cursor keys

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift** with a cursor key |
| 6.2 | The same |

A quicker way to mark a short piece of text, as in most Windows programs: you do not press Alt-F4 first.

1. Put the cursor at one end of the text.
2. Hold **Shift** and press **Left**, **Right**, **Up**, **Down**, **End**, **Page Up** or **Page Down**. With **Ctrl** held as well, Left and Right go a word at a time. *Block on* appears and the Block follows the cursor.
3. Press the key for what you want to do with the Block.

A cursor key without Shift switches such a Block off again. (A Block started with Alt-F4 or F12 stays on when you move, as in 5.1.)

**Limits:** Shift with **Home** does not start a Block, because Home is the first key of a cursor movement (Home, Left and so on) and not a movement by itself.

### Dragging a Block

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | Left mouse button inside the Block, drag, let go; **Ctrl** held down copies |
| 6.2 | The same |

You can move a marked piece of text with the mouse instead of with Ctrl-F4.

1. Mark the text as a Block.
2. Press the left button inside the Block and hold it.
3. Move the pointer to the new place and let go. The blocked text is moved there. Hold **Ctrl** down while you let go to copy it instead.

One **Ctrl-Z** takes the move back. A click inside the Block that does not leave it turns Block off, as always.

### What you can do with a Block

| Key | Effect on the Block |
|---|---|
| **F6** / **F8** | Bold / Underline |
| **Ctrl-F8** | 1 Size, 2 Appearance (italics, double underline, small caps, redline, strikeout…) or 3 Hidden Text (from WordPerfect 6; see [Formatting](Formatting)) |
| **Del** or **Backspace** | Delete (asks first) |
| **Ctrl-F4** | Move, copy, delete or append (see below) |
| **Ctrl-Ins** / **Shift-Del** | Copy / cut to the Windows clipboard |
| **Shift-F3** | 1 Uppercase / 2 Lowercase |
| **Shift-F6** | Center the lines (asks `[Just:Center]?`) |
| **Alt-F6** | Align the lines at the right margin (asks `[Just:Right]?`) |
| **Shift-F8** | Protect the Block from being split by a page break (asks `Protect block?`; 6.2 interface: Shift-F8, 7, 1) |
| **F10** | Save only the Block to a file (asks `Block name:`) |
| **Shift-F7** | Print only the Block |
| **Ctrl-F2** | Spell check only the Block |
| **Ctrl-F5** | Turn the Block into a comment (asks `Create a comment?`); after No, the Text In/Out menu with the Block kept |
| **Alt-F5** | Mark the Block for a table of contents, list, index or table of authorities; **5** Track Changes and **6** Bookmark/Link for the Block |
| **Alt-F8** | Put a style around the Block |
| **Ctrl-F9** | Sort the Block |
| **Shift-Ins** | Replace the Block with the text on the Windows clipboard |

In WordPerfect 5.1, **Ctrl-F5** with Block on only asks about a comment, and **Alt-F5** only offers the four kinds of marking. Here both go further, because three things work on a Block: answer **N** at `Create a comment?` and the Text In/Out menu follows with the Block still on (**7** Document Info counts the Block, **8** Link/Bookmark makes a link or a bookmark of it); **Alt-F5** has **5** Track Changes (Accept and Reject inside the Block) and **6** Bookmark/Link behind the four marks. With **Shift-F1**, **2**, **X** (WordPerfect 6 Extras) set to **2** Hidden, both keys are exactly as in 5.1. In the 6.2 interface Ctrl-F5 with Block on opens the Text In/Out box at once, and asks about the comment under **4** Comment; Alt-F5 with Block on shows the same six choices as a box *Mark for*.

### Block stays on after formatting

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F1**, **3** Environment, **L** Leave Block On After Formatting |
| 6.2 | **Shift-F1**, **3** Environment, **V** Leave Block On After Block Operation |

Normally Block goes off as soon as you have formatted the blocked text, as in 5.1. Set this option to **Yes** when you often give the same text two attributes, for example bold and italics.

1. Press **Shift-F1**, **3**, **L**, then **Y**. Press **F7**.
2. Mark a Block and press, for example, **F6**. The text becomes bold and Block stays on.
3. Give the next attribute, for example **Ctrl-F8**, **2**, **4** Italc.
4. Move the cursor to switch Block off.

Block stays on after an attribute (F6, F8, Ctrl-F8), after Hidden Text and after Shift-F3 Uppercase or Lowercase.

**Limits:** after Center, Flush Right, Move, Copy and the other Block commands, Block goes off as always.

### Typing replaces the Block

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F1**, **3** Environment, **R** Typing Replaces Blocked Text |
| 6.2 | **Shift-F1**, **3** Environment, **Y** Typing Replaces Blocked Text |

Normally a character typed with Block on extends the Block to the next place where that character stands, as in 5.1. With this option set to **Yes**, what you type takes the place of the blocked text, as in WordPerfect 6 and in Windows programs.

1. Press **Shift-F1**, **3**, **R**, then **Y**. Press **F7**.
2. Mark a Block and type. The blocked text is removed and your typing stands in its place.

The replaced text can be brought back with Undelete (**Esc**) or **Ctrl-Z**.

Both options are standard **No**. They are not shown in the Environment menu when the WordPerfect 6 extras are hidden (see [Two Interfaces, One Program](Two-Interfaces-One-Program)); a setting made before stays in force. See also [Setup](Setup).

## Move and Copy (Ctrl-F4)

### Without a Block: sentence, paragraph or page

1. Put the cursor anywhere in the sentence, paragraph or page.
2. Press **Ctrl-F4**. The menu shows `1 Sentence; 2 Paragraph; 3 Page; 4 Retrieve`.
3. Choose **1**, **2** or **3**. The text is highlighted.
4. Choose **1 Move** (cut it out), **2 Copy**, or **3 Delete**.
5. For Move and Copy, the status line says `Move cursor; press Enter to retrieve.` Move the cursor to the new place and press **Enter**. (**Esc** cancels; the text then stays in memory, see [Retrieving the moved text again](#retrieving-the-moved-text-again).) As in 5.1 every key keeps working while the message is shown: switch to another document (**Shift-F3**), open a footnote (**Ctrl-F7**), a header or the Initial Codes (**Shift-F8**), leave such a screen with **F7**, and press **Enter** where the text belongs. A tabular column or a rectangle waits the same way.

### With a Block

1. Mark the Block (Alt-F4 or F12).
2. Press **Ctrl-F4**, then **1 Block**.
3. Choose **1 Move**, **2 Copy**, **3 Delete** or **4 Append**.
4. For Move and Copy, move the cursor and press **Enter**.

**Append** adds the Block to the end of another document on disk, as in 5.1. Type the file name at `Append to:`. If the file does not exist yet, it is created; a name without an extension gets the default format's (`.docx`). The text stays in your document, and the status line says `Appended to` and the file's name. Append is also the fourth choice after **1 Sentence**, **2 Paragraph** or **3 Page** without a Block.

### Append to Clipboard

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Ctrl-F4**, **1** Block (or 1 Sentence, 2 Paragraph, 3 Page), **5** Append to Clipboard; or the QuickMenu on a Block |
| 6.2 | The same (the Move menus are boxes with the same numbers) |

Collects several pieces of text so that you can paste them together.

1. Mark the first piece as a Block and press **Ctrl-F4**, **1**, **5**. The status line says `Block appended to the clipboard`. The text stays where it is.
2. Do the same with the next pieces.
3. Put the cursor where they all belong and press **Shift-Ins** (from the clipboard) or **Ctrl-F4**, **4**, **1** (Retrieve Block).

Each piece is put behind what the clipboard and the Retrieve Block memory already hold.

**Limits:** with the extras hidden (**Shift-F1**, **2**, **X**) the choice is not in the 5.1 menu. In the 5.1 interface **Edit**, **Append** on the menu bar has only *To File*.

*6.2 interface:* the menu bar's **Edit**, **Append** has **To File...** and **To Clipboard**, as in WordPerfect 6.2. Both take the Block or, with no Block on, the whole document. To File asks for the file in the `Append to` box.

### A tabular column (Ctrl-F4, 2)

A *tabular column* is a column of text set with tabs: on every line, the text between two tabs.

```
Name[Tab]Town[Tab]Phone
Miller[Tab]Boston[Tab]555-0101
Smith[Tab]Denver[Tab]555-0199
```

1. Put the cursor on the first letter of the column in its first line (here the `T` of Town) and press **Alt-F4**.
2. Move the cursor into the same column on the last line (anywhere in `Denver`, or just behind it).
3. Press **Ctrl-F4**, **2 Tabular Column**. The column is highlighted on every line, together with the tab that goes with it.
4. Choose **1 Move**, **2 Copy**, **3 Delete** or **4 Append**.
5. For Move and Copy: put the cursor on the first letter of the column the moved one should stand **in front of**, in the first line, and press **Enter**. To put it behind the last column, put the cursor at the end of the first line.

The column is put in line by line, with a tab behind it (in front of it at the end of a line), so the other columns keep their places. When the document has fewer lines than the column, lines are added. If the block starts in one column and ends in another, all columns from the first to the second are taken. Lines here are the lines between hard returns. Cells of a table are moved in Table Edit, not with this.

### A rectangle (Ctrl-F4, 3)

A *rectangle* is a block of characters that stand below each other on the screen, whatever is to the left and right of them, for example a column of figures typed with spaces, or part of a line drawing.

1. Put the cursor on the upper left corner and press **Alt-F4**.
2. Move the cursor to the position just behind the lower right corner.
3. Press **Ctrl-F4**, **3 Rectangle**. The rectangle is highlighted.
4. Choose **1 Move**, **2 Copy**, **3 Delete** or **4 Append**.
5. For Move and Copy, put the cursor where the upper left corner should go and press **Enter**. Each line of the rectangle is put into one line of the screen at that column; a shorter line is filled with spaces first, and lines are added at the end of the document if needed.

A rectangle is counted in screen columns, so it suits text in a fixed-width font (the edit screen always is one). A rectangle whose lines run through a table is refused, as a tabular column is (`ERROR: A table has cells, not rectangles (Table Edit moves them)`): it would cut the codes of the table apart.

A table cannot go into a table. Text put into a table cell (retrieved, pasted, moved there) brings its tables as text: cells become tabs, rows hard returns. The same happens to a part of a table that comes without the codes that begin or end it.

### Retrieving the moved text again

**Ctrl-F4**, **4 Retrieve** shows `Retrieve: 1 Block; 2 Tabular Column; 3 Rectangle`. Each choice inserts the last text of that kind that was moved or copied, again at the cursor: use it to make several copies. As in 5.1, the three are kept separately. All three are shared by all open documents, as in 5.1: move or copy a Block in one document, switch to another document (**Shift-F3**) and press **Enter** there, or **Ctrl-F4**, **4**, **1** later.

Moved and copied text also goes onto the Windows clipboard, so you can paste it into other programs.

In the 6.2 interface the Move menus are boxes with the same numbers.

## The Windows clipboard

| Key | Effect |
|---|---|
| **Ctrl-Ins** | Copy the Block to the Windows clipboard |
| **Shift-Del** | Cut the Block (copy it, then delete it) |
| **Shift-Ins** | Paste text from the clipboard at the cursor (from an e-mail, a web page, Word…). With a Block on, the Block is replaced. |

Formatting such as bold and italics is kept when copying between Blue Screen Writer 51 documents, and as far as possible with other programs.

With the Ctrl-letter keys of 6.2 switched on (**Shift-F1**, **O** Work Like, **C**), **Ctrl-X**, **Ctrl-C** and **Ctrl-V** cut, copy and paste as well; see [Setup](Setup#o-work-like). The menu bar has the same under **Edit** (Move (Cut), Copy, Paste; 6.2 interface: Cut, Copy, Paste).

This **Ctrl-V** and **Edit**, **Paste** take what was copied last, here or in another program. **Ctrl-F4**, **4 Retrieve**, **1 Block** (6.2 interface: the Paste Block button of the Move box, **Ctrl-F4**, **P**) always takes the Block last moved or copied in this program.

## Changing upper and lower case

1. Mark a Block.
2. Press **Shift-F3** (Switch). The menu shows `1 Uppercase; 2 Lowercase; 3 Initial Caps`.
3. Press **1** (Uppercase) or **2** (Lowercase), or **3** (Initial Caps): every word then begins with a capital and goes on in small letters.

*6.2 interface: the same keys open the box Convert Case with the same three numbers; also **Edit**, **Convert Case** on the menu bar.*

Initial Caps comes from WordPerfect 6; with the extras hidden (**Shift-F1**, **2**, **X**) the 5.1 menu has only 1 and 2, as in 5.1.

## Special characters (Compose)

Press **Ctrl-V** (or **Ctrl-2**). The status line shows `Key =`. Type two characters that make up the one you want, for example **a** and **"** for ä, or a WordPerfect character number such as `4,23` and **Enter**. The list of pairs is in [The Screen and Keyboard](The-Screen-and-Keyboard#typing-special-characters-and-other-languages).

**Any Unicode character by its number** (not in 5.1). At `Key =` type `U+` and the number in hexadecimal, then **Enter**: `U+1E62` gives Ṣ (S with dot below), `U+1E6E` gives Ṯ (T with line below). The number may also follow a comma, like the `set,number` of the WordPerfect characters: `U,1E62` is the same as `U+1E62`. `u1e62`, `u,1e62` and `x1E62` work too: **u** or **x** and two to six hexadecimal digits (small or capital letters). The number is the one Word shows in *Insert Symbol* (*Character code*, from *Unicode (hex)*). A pair of two characters still comes first: **x** and **\*** is ×. A number that is no character (a surrogate, a non-character, a control character) gives `ERROR: Invalid entry`.

With the Ctrl-letter keys of 6.2 switched on (Work Like row **C**), Ctrl-V is Paste; Compose is then **Ctrl-2**, **Ctrl-W** or **Ctrl-A**. See [Setup](Setup#o-work-like).

**Alt and the number pad**, as in DOS and 5.1: hold **Alt**, type a number from 1 to 255 on the number pad, let Alt go. The character with that number in the DOS character set (code page 437) is typed: **Alt-130** é, **Alt-164** ñ, **Alt-168** ¿, **Alt-173** ¡, **Alt-225** ß, **Alt-21** §, **Alt-1** ☺. Num Lock may be on or off. A zero in front changes nothing (as in DOS; it does not switch to the Windows character set). It works in the document, in notes and headers, at prompts and in the macro editor.

### The table of characters

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Ctrl-V**, **Ctrl-V** (Compose pressed twice) |
| 6.2 | **Ctrl-V** or **Ctrl-2** (once; **Ctrl-W** with the Ctrl-letter keys of 6.2), or **Font**, **Characters...** |

A table of all WordPerfect characters, set by set, for when you do not know the two keys of a character. After the WordPerfect sets the list goes on with Unicode blocks (not in 6.2): Latin-1 Supplement, Latin Extended-A and -B, Latin Extended Additional (Ṣ, Ṯ and the other letters with dots and lines below), the letters of phonetics (IPA Extensions, Phonetic Extensions and their Supplement, Latin Extended-C, -D and -E: small capitals such as ʙ, ᴍ and ꜱ are there), Greek, Cyrillic, Armenian, Hebrew, Arabic, punctuation, currency, arrows, mathematical operators, box drawing, shapes, dingbats, Hiragana, Katakana and more: 37 blocks in all.

1. Press **Ctrl-V**, and at `Key =` press **Ctrl-V** again. The box *Characters* opens (6.2 interface: *WordPerfect Characters*, at once).
2. Find the character: the arrows move in the table, **PgUp** and **PgDn** change the character set, **1** Set opens the list of the sets. In the list, a line `— Unicode —` divides the thirteen WordPerfect sets from the Unicode blocks; the arrows or a letter choose, **Enter** goes to the table. **2** Number takes a number such as `4,23` or a Unicode number such as `U+1E62` or `U,1E62`. The Number field shows the set and number of the character under the cursor (in a Unicode block: its `U+` number). The bottom line shows the Unicode number of that character.
3. Press **Enter**, or double-click the character, to put it in the text. **Esc** closes the box without a character.

The box opens where it was left last, until the program ends. In a Unicode block, places that Unicode leaves unassigned are blank and insert nothing. A combining accent is shown on a dotted circle (◌́); it goes on the letter before it in the text. A character the screen font cannot draw is shown as the font draws it elsewhere, often as an empty box; it is still the right character, and Word shows it.

The steps above are those of the 5.1 interface. In the 6.2 interface the box is laid out as in 6.2, and opens with the cursor in Number:

- **1 Number**: type a set and number such as `4,23` (two characters work too, as at `Key =`); **Enter** inserts the character, **Tab** shows it in the table. The field right of it (not in 6.2; key **U**) has the Unicode number, such as `U,1E62`, and takes one the same way.
- **2 Set**: **Enter** or **S** drops the list of sets down, with the name first and the number behind it. The marked letter of a set takes it at once; the arrows move the bar, and **Enter** or **Tab** takes the set and goes to its characters. **Esc** closes only the list. The Unicode blocks follow the sets, below a line `Unicode`.
- **3 Characters**: the arrows move in the table, **PgUp** and **PgDn** by a page of it. **Enter** or a double-click inserts the character.
- **Tab** goes on through Insert, Cancel and Help. The numbers 1, 2 and 3 show, and choose, while the cursor is on Set or on a button.

The QuickMenu has the same box under **Characters...**.

**Limits:** with the extras hidden (**Shift-F1**, **2**, **X**) the second Ctrl-V does nothing special. The box shows no character names. The Unicode blocks are the common ones; any other character can be typed by its number at `Key =`. Saved as `.wp5` or `.wpd`, a character that the WordPerfect sets do not have is written as `?` and the save names it under "not kept" (`characters (written as ?)`); `.docx` keeps every character.

## Search (F2, Shift-F2)

1. Press **F2** to search forward, or **Shift-F2** to search backward.
2. Type the text after `-> Srch:`. The last search text is offered; just start typing to replace it. While the extras from WordPerfect 6 are shown, the right end of the line names their keys: `(Shift-F1 Options; F5 Codes; Shift-F5 Specific)`.
3. Press **F2** again (or **Esc**) to start the search.

The cursor stops just after the text found (searching forward) or at its start (searching backward). If nothing is found, `* Not found *` is shown for a moment, as in 5.1 (three quarters of a second; 6.2 interface: three seconds), or until the next key. To find the next occurrence, press **F2**, **F2**. With Block on, the Block is extended to the text found, as in 5.1.

- **Lowercase** letters find both lower- and uppercase. **Uppercase** letters find only uppercase.
- **Codes** can be searched for by pressing their keys at the prompt: **Enter** gives [HRt], **Tab** [Tab], **F6** [BOLD] (press again for [bold]), **F8** [UND], **F4** [→Indent], **Shift-F6** [Center], **Ctrl-Enter** [HPg]. You can also type a code name in brackets, for example `[HRt]` (5.1 interface with the extras hidden: what you type is text, as in 5.1, and only these keys and the menus below put in codes).
- **Menus of codes** (5.1 interface): the menu keys show the codes of their menu at the prompt, as in 5.1: **Shift-F8** Format (**3**, **6** gives [Ovrstk], which finds every overstrike), **Ctrl-F8** Font, **Alt-F8** Style, **Alt-F5** Mark Text, **Alt-F7** Columns, Tables and Math, **Ctrl-F7** notes, **Alt-F9** Graphics, **Ctrl-F5** Comment and Link, **Shift-F9** merge codes. **Shift-F5** has the date and outline codes only while the extras are hidden (otherwise it is Specific, below). A key that is no choice of the menu takes the menu away. So a macro that goes through the menus of the document, for example one that makes an overstrike, cannot make it at the prompt, in 5.1 neither; search for [Ovrstk] instead.
- **Special characters**: press **Ctrl-V** (Compose) at the prompt, as in the document: two characters (`e'` gives é), a set and number (`1,41`), a code (`U+1E62` or `U,1E62`), or **Ctrl-V** again for the table of characters. The character goes into the prompt. This works at `Replace with:` too, so a character can be replaced with another (for example an overstrike with the single Unicode character).
- **Your own keys** for special characters work there too: a key of your keyboard layout that types a character, a key macro that types one, or (5.1 interface) an Alt-letter macro.
- **Paste**: **Shift-Ins** puts the text of the clipboard into the prompt (its first line; with no text on the clipboard, that of the block last moved or copied). So you can copy a word from the document (**Ctrl-Ins** with Block on: the Block is copied and nothing more is asked) and search for it. **Ctrl-F4**, **1**, **2** (Copy) is another thing: it leaves `Move cursor; press Enter to retrieve` waiting, and the text goes in where you press **Enter**; finish it, or press **F1**, before you search. **Shift-Ins** works at the other one-line prompts too.

### Options, the list of codes and codes with a value

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | At the `-> Srch:` and `Replace with:` prompts: **Shift-F1** Options, **F5** Codes, **Shift-F5** Specific codes |
| 6.2 | Check boxes in the boxes Search and Search and Replace; **F5** Codes..., **Shift-F5** Specific Codes... |

They make a search more exact: only whole words, only the same capitals, only a code with a certain value. At the prompts of the 5.1 interface they are on three keys, which do nothing when the extras are hidden (**Shift-F1**, **2**, **X**):

| Key at the prompt | What it does |
|---|---|
| **Shift-F1** | The options, on the bottom line: **1** Case Sensitive, **2** Whole Words Only (each number switches Yes and No), **3** Limit Number of Matches (type the number). **Enter** returns to the prompt. |
| **F5** | The box *Search Codes* with all codes. Move with the arrows or type the first letter, press **Enter**: the code is put into the search text as its name in brackets, for example `[Footnote]`. |
| **Shift-F5** | The box *Specific Codes*: the codes that can be searched for with a certain value. Choose one, type the value in the small box that follows, press **Enter**. |

- **Case Sensitive**: every letter finds only itself. While it is off, the rule of 5.1 above holds.
- **Whole Words Only**: `cat` does not find `category`.
- **Limit Number of Matches** is for Replace: it stops after that many matches. With confirmation the matches you skip count too.
- The options stay as set until you change them or leave the program.

**Codes with a value** are written as the name, a colon and the value: `[Lft Mar:1.5"]`, `[Rgt Mar:1"]`, `[Top Mar:1"]`, `[Bot Mar:1"]`, `[Lft Mar Adj:0.5"]`, `[Rgt Mar Adj:0.5"]`, `[Font:Courier New]`, `[Font Size:12pt]`, `[Just:Center]`, `[Ln Spacing:2]`, `[Ovrstk:…]` with its characters, `[Style:Heading]` (the 6.2 interface; it finds the style switched on or opened there, and cannot be a replacement), and the Advance codes with their distance (`[AdvLft:0.5"]`; 6.2 writes `[HAdvLft:…]`). An overstrike is found only if all of it is the same; write its attribute codes as Reveal Codes shows them, for example `[Ovrstk:[SUBSCPT].[subscpt]H]` (in the small box **F6** and **F8** type the bold and underline codes). `[Ovrstk]` alone, from the **F5** list, finds any overstrike. You can also type them yourself. Such a text finds only a code with that value. In **Replace with** a code with a value changes the value of the code that was found: search for `[Lft Mar:1.5"]`, replace with `[Lft Mar:2"]`, and every left margin of 1.5 inches becomes 2 inches while the right margin stays. A code of the plain list (without a value) can be searched for but not put in as a replacement: Replace then says `Replace With: a code of the list needs a value (Shift-F5)`.

**In the 6.2 interface** **F2** and **Shift-F2** open the box **Search**:

1. Type the text in Search For. **Down** in this field brings back earlier search texts.
2. Press **Enter** or **Tab** to leave the field, then mark the check boxes with their letters: **B** Backward Search, **C** Case Sensitive Search, **W** Find Whole Words Only, **X** Extended Search.
3. **F5** opens the list *Search Codes*, **Shift-F5** the list *Specific Codes* (the codes with a value). Both stand at the right over the Search box, which turns grey, as in 6.2: an edit row at the top for a name search (type the first letters, the bar goes to the first code that starts so), the list with a scroll bar, and the buttons **→ Select** (Enter, F7) and **Close** (Esc); Search Codes also has **Add F9**, which puts the code in and keeps the list open for another one.
4. Specific Codes lists the fourteen codes of 6.2: Bot Mar, Font, Font Size, HAdv, Just, Lft Mar, Lft Mar Adj, Ln Spacing, Ovrstk, Rgt Mar, Rgt Mar Adj, Style, Top Mar, VAdv (in Search and Replace thirteen: no Style). Choosing one takes the list away and opens a small box for the value, with the Search box grey behind it: a field with the value in force at the cursor (*Bottom Margin Search*, *Font Size Search* `Search for Point Size: 12pt`, *Line Spacing Search* with ▲▼, *Overstrike Search* with **Attributes... Ctrl+F8**), a drop-down list (*Font Search*: the fonts, the one in force marked `*`; *Style Search*: the styles of the document), or radio buttons (*Justification Search*: Left, Center, Right, Full, Full, All Lines; *Horizontal Advance Search*: Left from Cursor, Right from Cursor, From Left Edge of Page; *Vertical Advance Search*: Up from Cursor, Down from Cursor, From Top of Page; the number of a button chooses it and an advance then asks its distance beside it). **Enter** in a field goes on to the next place, **OK** (or **F7** on a button) puts the code with its value into Search For and the focus on Search F2; **Esc** or **Cancel** goes back to the list. From **Search and Replace** (Alt-F2) the box asks both values (*… Search and Replace*: `Search for Point Size:` and `Replace with Point Size:`) and has **Search and Delete F4**, which leaves Replace With empty so that the codes found are deleted.
5. **F2** starts the search. **F7** closes the box without searching and keeps Case Sensitive and Whole Words for the next time; **Esc** cancels.

### Extended search (Home, F2)

Press **Home** first: **Home**, **F2** (forward) or **Home**, **Shift-F2** (backward). The prompt reads `-> Extended srch:`. The search then also looks into **headers, footers, watermarks, footnotes, endnotes, graphics box captions and the text of text boxes**, in the order their codes stand in the document.

When the text is found inside one of these, that text is opened for you, exactly as if you had chosen to edit it, with the cursor at the match (the status line shows, for example, `Footnote: Press Exit when done`). You can change it there. Then either press **F7** to return to the document, or press **Home**, **F2**, **F2** again: the search goes on in the same note, and when nothing more is found there it closes the note (keeping your changes) and continues in the document behind it.

**Extended replace** is **Home**, **Alt-F2**. It asks the same questions as Replace and replaces in all those texts too. With `w/Confirm? Yes`, each match is shown where it is, a note or header opened for it, and you answer `Confirm? No (Yes)` there.

The pull-down menu of the 5.1 interface (**Alt-=**, Search) also has *Next* and *Previous*, and *Extended* with the extended searches. In the 6.2 interface, Search and Replace are on the **Edit** menu and open the boxes Search and Search and Replace; there Extended Search is a check box, and Home, F2 opens the box with it checked.

## Replace (Alt-F2)

1. Press **Alt-F2**. The question `w/Confirm? No (Yes)` appears.
   - **Y**: you confirm each replacement one by one.
   - **N**: everything is replaced at once.
2. Type the text to find after `-> Srch:` and press **F2**.
3. Type the replacement after `Replace with:` and press **F2**.

With confirmation, the cursor stops at each match and asks `Confirm? No (Yes)`: press **Y** to replace this one, any other key to skip it, **Esc** to stop.

Replace works from the cursor to the end of the document; to replace everywhere, go to the beginning first (**Home**, **Home**, **Up**). **With Block on, Replace works in the Block only**, as in 5.1 and 6.2: from the start of the Block forward (also when the Block was made backward or Backward Search is checked), a match that begins inside the Block is replaced, and the Block goes off; the cursor ends behind the last replacement. Home, Alt-F2 (or Extended Search) with Block on also stays in the Block's text and does not enter footnotes or other texts inside codes. Codes are entered with their keys, as for Search. Leaving the replacement empty deletes every occurrence. **Ctrl-Z** undoes a replace.

The options of Search hold for Replace too: Case Sensitive, Whole Words Only, and **Limit Number of Matches**, which stops the replace after that many matches (press **Shift-F1** at the `-> Srch:` prompt). **F5** and **Shift-F5** list the codes at both prompts.

*6.2 interface: **Alt-F2** opens the box **Search and Replace** with Search For, Replace With and the check boxes **F** Confirm Replacement, **B** Backward Search, **C** Case Sensitive Search, **W** Find Whole Words Only, **X** Extended Search and **L** Limit Number of Matches. **Enter** in Search For goes on to Replace With; **Enter** there leaves the fields, so that the letters mark the check boxes. The keys of the prompts still work: type the text, **F2**, type the replacement, **F2**. Without confirmation the status line then says how many replacements were made, for example `Replacements made: 3`. **Shift-F5** asks for a code, its value and the value to replace it with.*

## Several documents (Shift-F3) and split screen (Ctrl-F3)

- **Shift-F3** switches between **Doc 1** and **Doc 2**, as in 5.1. Each document has its own file, cursor and Undo history. Reveal Codes is open or closed for all of them together (*6.2 interface: for each its own*).
- Up to **nine documents** can be open at once (as in WordPerfect 5.1 for Unix): press **Home**, then a number **1** to **9**, to go to that document. Shift-F3 then switches between that document and the one you came from.
- **Home**, **Shift-F3** shows the list of all nine documents with their file names; type a number, or move the cursor and press Enter.
- **F7** on a document leaves only that document; the program ends when you leave the last one in use.
- **Ctrl-F3**, **1 Window**: type the number of lines for the current window to see two documents (the current one and the one Shift-F3 goes to) one above the other. Type 0 to go back to one full window. Between the windows is a bar with the tab stops of the current document; its triangles point up when the cursor is in the upper window and down when it is in the lower one. Each window has its own status line, and the menus and questions appear on the one of the window you are in. **↑** and **↓** at the question move the bar at once. (*6.2 interface: one status line at the bottom.*)
- **Ctrl-F3**, **3 Rewrite** (or pressing Ctrl-F3 twice) redraws the screen.

*6.2 interface: Rewrite is **Ctrl-F3**, **R** (or Ctrl-F3 twice). Ctrl-F3, 1 opens the box Window there (Minimize, Frame, Tile and the rest, see [Screen Views and Bars](Screen-Views-and-Bars)); the split screen is its choice **L**, and **Split Screen** in the **Window** menu. The Window menu also has Switch and Switch to... (the list of the nine documents).*

Ctrl-F3 also leads to Page Mode and Graphics Mode, and the Window menu to Tile and Cascade: see [Screen Views and Bars](Screen-Views-and-Bars).

### File New and Open as Copy

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Alt-=**, **File**, **New** and **Alt-=**, **File**, **Open as Copy** |
| 6.2 | **File**, **New** and **File**, **Open as Copy...** on the menu bar |

**New** goes to the first of the nine documents that is not in use, so you get an empty screen without leaving the document you are in. **Open as Copy** opens a file as a new document without a name: use it when you want to start from an old letter and must not overwrite it by accident.

1. Choose **File**, **Open as Copy**.
2. Type the file name at `Document to open as a copy:` and press **Enter**.
3. The text appears as an unnamed document (in the first free document if the current one is in use), and the status line says `Opened as a copy — it has no name yet`. The first time you save it, you are asked for a name.

Without the menu bar, the 5.1 ways still give an empty screen: **Shift-F3**, **Home** and a number, or leaving the document with **F7**, **N**, **N**. The same File menu also has **Template** (see [QuickFinder, QuickList and Templates](QuickFinder-QuickList-and-Templates#templates)) and **Exit All Docs**. Opening and saving files in general is explained in [Files and Formats](Files-and-Formats).

**Limits:** when all nine documents are in use, both show `ERROR: All documents are in use — exit one first (F7)`. With the extras hidden (**Shift-F1**, **2**, **X**), New, Open as Copy, Template and Exit All Docs are not in the 5.1 File menu.

## Line Draw (Ctrl-F3, 2)

Line Draw draws boxes and lines with the arrow keys, as in 5.1. The menu at the bottom is:

```
1 │; 2 ║; 3 *; 4 Change; 5 Erase; 6 Move
```

Choose the line type (single, double, or a character of your choice via 4 Change), then move the arrow keys to draw. **5 Erase** removes lines, **6 Move** moves the cursor without drawing. Press **F7** (Exit) when done.

*6.2 interface: **Ctrl-F3**, **5** Line Draw. The Line Draw menu itself is the same.*

## Center, Flush Right and Indent

These are explained on the [Formatting](Formatting) page: **Shift-F6** Center, **Alt-F6** Flush Right, **F4** Indent, **Shift-F4** Indent from both sides.

## Leaving a document (F7)

Press **F7** (Exit).

1. `Save document? Yes (No)` — press **Y** to save (you can change the name), **N** not to. When the text was not changed since it was retrieved or saved, the right end of the line says `(Text was not modified)`.
2. Then `Exit Blue Screen Writer 51?` (or, when another document is in use too, `Exit doc 1?` with the number of the document):
   - **Y** closes the program (or this document);
   - **N** clears the screen for a new document and keeps the program open.

*6.2 interface: two boxes, which name the file and have Save As and Cancel too; see [Exit](The-6.2-Interface#exit-f7).*

Even if you leave without saving, the last state is kept in the document's revision history. See [Safety: Undo, Recovery and Revisions](Safety-Undo-Recovery-and-Revisions).

Clicking the window's close button (X) works like F7.

In a menu, F7 returns to the document. When you edit a footnote, header, comment or macro, F7 finishes the editing.
