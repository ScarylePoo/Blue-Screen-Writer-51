# Track Changes and Comments

Blue Screen Writer 51 can mark your corrections the way Microsoft Word does ("track changes"), and it can hold comments. Both are exchanged with Word in both directions: what a client marks in Word appears here, and what you mark here appears in Word.

The keys on this page are those of the 5.1 interface. Where the 6.2 interface differs, its keys are given as *6.2 interface: …*; the complete list is in [The 6.2 Interface](The-6.2-Interface).

Neither WordPerfect 5.1 nor WordPerfect 6.2 has Track Changes; it is an addition of this program for working with Word users. Comments are as in 5.1.

## Track Changes (Alt-F5, 7)

When a client sends a Word document with tracked changes, or wants to see your corrections, use Track Changes.

Press **Alt-F5** (Mark Text), then **7** (Track Changes). The menu shows whether tracking is on, how many changes the document holds, and seven choices:

```
Track (off, 0 changes): 1 Track On/Off; 2 Next Change; 3 Accept; 4 Reject;
5 Accept All; 6 Reject All (Undo); 7 Compare with Disk Document: 0
```

*6.2 interface: **Alt-F5**, **C** Track Changes, or **Tools**, **Mark Text**, **Track Changes...** on the menu bar. The box has the same seven numbers.*

With Block on, Alt-F5 shows the marking menu of 5.1 with two more choices: `Mark for: 1 ToC; 2 List; 3 Index; 4 ToA; 5 Track Changes; 6 Bookmark/Link`. Press **5** for this menu; the Block stays on. (The two choices are hidden when **Shift-F1**, **2**, **X**, WordPerfect 6 Extras, is set to **2** Hidden.)

### 1 Track On/Off

Switches change tracking on or off for this document. The status line says `Track changes ON — insertions and deletions are marked` or `Track changes off`. While it is on:

- everything you type is marked as **inserted**;
- everything you delete is marked as **deleted** instead of disappearing (it stays visible, struck through). Only text you inserted yourself while tracking is removed at once when you delete it;
- pasting from the clipboard is marked as inserted too;
- the status line shows **[Track]**.

Changes are marked in the text of the document only. What you type in a footnote, endnote, header, footer, comment, graphics box, a style's codes or Initial Codes is not marked (Accept, Reject, Next Change and the count would not reach it there), and Track On/Off and Compare with Disk Document do nothing while such a screen is open: the message says so (`Exit the footnote or header first (F7)` in a note or header, `Exit this screen first (F7)` in the others).

Inserted text is shown underlined in colour; deleted text is shown struck through. In [Reveal Codes](Reveal-Codes) you see codes like:

```
[INS:Name 2026-11-12]new words[ins]   [DEL:Name 2026-11-12]old words[del]
```

The name is your user name on the computer; the date is the date of the change.

Whether tracking is on is saved with the document.

### 2 Next Change

Jumps to the next change after the cursor (and from the end back to the first). If there are none, `* No changes *` is shown.

### 3 Accept and 4 Reject

Decides the change at the cursor:

- **Accept** an insertion: the text stays, the marking goes. Accept a deletion: the text is removed.
- **Reject** an insertion: the text is removed. Reject a deletion: the text comes back as normal text.

If the cursor is not in a change, the status line says `* No change at the cursor *`. Use **2 Next Change** first.

After accepting or rejecting, the cursor moves to the next change, so you can go through a document by pressing **Alt-F5**, **7**, **3** (or **4**) repeatedly.

**All changes of one passage:** mark the passage as a Block, then press **Alt-F5**, **5** (Track Changes), **3** (Accept) or **4** (Reject). Every change that lies in the Block or reaches into it is decided, and the Block is switched off. The same in the 6.2 interface.

### 5 Accept All and 6 Reject All

Decide all changes in the document at once, after asking `Accept all changes? No (Yes)` or `Reject all changes? No (Yes)`. The status line tells you how many were decided, for example `3 change(s) accepted`.

### Undoing a decision

**Ctrl-Z** (Undo) after Accept, Reject, Accept All or Reject All brings the marks back, and nothing else: each decision is one Undo step of its own. **Ctrl-Y** (Redo) decides them again. (With the Ctrl-letter keys of 6.2, Redo is **Edit**, **Redo** on the menu bar; see [Safety: Undo, Recovery and Revisions](Safety-Undo-Recovery-and-Revisions#undo-and-redo).)

### 7 Compare with Disk Document

Compares the text on the screen with a document on disk and marks the differences as tracked changes: text that is new on the screen is marked as inserted, text that only exists in the disk document is marked as deleted.

1. Press **Alt-F5**, **7**, **7**.
2. Type the name of the other document at `Other Document:` (for example an older version) and press **Enter**.
3. Look through the differences with **2 Next Change**, then accept or reject them.

You can also compare with any saved version of the same document through **Ctrl-F5**, **6** Revisions, **3** Compare with current. See [Safety: Undo, Recovery and Revisions](Safety-Undo-Recovery-and-Revisions).


### Track changes and Word

- Changes made in Word with "Track Changes" on appear here as [INS] and [DEL] codes, with the author's name and date.
- Your changes appear in Word as ordinary Word tracked changes, which your client can accept or reject there.

WordPerfect files have no tracked changes. When you save as WordPerfect 5.1 (.wp5) or WordPerfect 6 (.wpd), inserted text is written as redline and deleted text as strikeout; see [Files and Formats](Files-and-Formats).

### Redline and strikeout (the classic way)

The older WordPerfect 5.1 way of marking changes still works too: **Ctrl-F8**, **2** Appearance, **8** Redln and **9** Stkout, and **Alt-F5**, **6** Generate, **1** Remove Redline Markings and Strikeout Text, or **2** Compare Screen and Disk Documents and Add Redline and Strikeout. See [Mark Text](Mark-Text).

*6.2 interface: Redline and Strikeout are in the Font box (**Ctrl-F8**, **3** Appearance) and on the **Font** menu; **Alt-F5**, **8** Add Markings compares with a document on disk, **Alt-F5**, **9** Remove Markings removes redline and strikeout.*

## Comments (Ctrl-F5, 4)

A **comment** is a note in the document that is shown on the screen in a double-lined box but is **never printed**. Use it for notes to yourself, questions for the client, or reminders.

Press **Ctrl-F5**, **4** (Comment):

```
Comment: 1 Create; 2 Edit; 3 Convert to Text: 0
```

*6.2 interface: **Ctrl-F7** (Notes), **2** Comment, then the same three choices; or **Layout**, **Comment** on the menu bar. **Ctrl-F5**, **4** works too.*

### 1 Create

1. Put the cursor where the comment belongs.
2. Press **Ctrl-F5**, **4**, **1**.
3. The screen *Document Comment* opens, as in 5.1: a large box with the cursor inside, and `Press Exit when done` at the bottom. Type the comment. The text wraps in the box and scrolls when it is longer than the box; the arrow keys, Home, Backspace, Del, Ctrl-End and Insert work as usual. Bold (F6) and Underline (F8) work too; the comment keeps them, in its box, in files and when it is converted to text. The other keys that put codes into a text (Tab, Font, Format …) or open a menu do nothing here. Macros run here too, and Help opens.
4. Press **F7** (Exit). The comment box appears in the text, and a **[Comment]** code is placed there. **F1** (Cancel) leaves without the comment; when something was typed it asks `Cancel changes? No (Yes)`.

*6.2 interface: the comment is typed on an ordinary editing screen, with `Comment:  Press F7 when done.` at the bottom, as in 6.2. **F1**, **3** (Discard Changes and Exit) leaves without the changes when there is something to undelete. With Block on, Create turns the Block into a comment at once. In a table Create does nothing, as in 6.2.*

### 2 Edit

Edits the nearest comment before the cursor (or, if there is none before it, the next one after it). Change the text and press **F7**. If the document has no comment: `* Not found *`.

With the mouse: open Reveal Codes and double-click the [Comment] code (see [Reveal Codes](Reveal-Codes)).

### 3 Convert to Text

Turns the nearest comment into ordinary document text at its place. The [Comment] code disappears.

### Turning text into a comment

1. Mark the text as a Block (Alt-F4 or F12).
2. Press **Ctrl-F5**.
3. Answer `Create a comment?` with **Y**.

The blocked text is removed from the document and becomes a comment.

### Where the box stands

The box stands exactly where the code is: the text in front of the comment is above the box, the text behind it goes on below it, in the same column. A comment at the beginning of the document is shown before the first line. The box is as wide as the window, as in 5.1; in the 6.2 interface it is as wide as the text between the margins. Comments in tables and in text columns are not shown on the editing screen, as in 5.1 (the codes are there, see Reveal Codes; in the 6.2 interface those in parallel columns are shown).

### Hiding comments

To hide the comment boxes on the screen, press **Shift-F1** (Setup), **2** (Display), **8** (Comments Display), **N**. The comments are still in the document; set it back to **Y** to see them again.

*6.2 interface: **Shift-F1**, **2** Display, **3** Screen Setup, **4** Window Options, **7** Display Comments.*

### Comments and Word

Comments are exchanged with Word: comments a client writes in Word appear here, and yours appear in Word.

