# Graphics

**Alt-F9** (Graphics) puts pictures, framed text, equations and lines into a document, as in WordPerfect 5.1. Besides the old **.WPG** pictures you can use **PNG, JPEG, BMP and GIF** pictures, for example from a camera or the internet, and the picture files of the DOS years: **PCX, TIFF, TGA, MacPaint, GEM IMG, CGM, WMF, HPGL, DXF and EPS** (see [Older picture formats](#older-picture-formats)). The program also has a small set of [built-in pictures](#built-in-pictures).
The keys on this page are those of the 5.1 interface. Where the 6.2 interface differs, its keys are given as *6.2 interface: …*; the complete list is in [The 6.2 Interface](The-6.2-Interface).

Press **Alt-F9**:

```
1 Figure; 2 Table Box; 3 Text Box; 4 User Box; 5 Line; 6 Equation;
7 Borders; 8 Box Styles: 0
```

**7** Borders and **8** Box Styles come from WordPerfect 6. They are not shown when the WordPerfect 6 extras are hidden (see [Two Interfaces, One Program](Two-Interfaces-One-Program)).

*6.2 interface: **Alt-F9** (or **Graphics** on the menu bar) shows **1** Graphics Boxes, **2** Graphics Lines, **3** Borders. **1** Graphics Boxes has **1** Create, **2** Edit, **3** Numbering and **4** Styles, as in 6.2; **B** pressed once more (or **1**, **B**) opens the Graphics Boxes box, which also has **5** Options. The box is as wide as 6.2's, with **Retrieve Image... Shft+F10** under the numbers. Create and Edit open the box editor of 6.2 (see [The box editor of the 6.2 interface](#the-box-editor-of-the-62-interface)). A new box starts as a Figure Box; **Y** in the box editor makes it another kind.*

| What | 5.1 interface | 6.2 interface |
|---|---|---|
| Figure | **Alt-F9**, **1** | **Alt-F9**, **1**, **1** Create |
| Table Box | **Alt-F9**, **2** | **Alt-F9**, **1**, **1**, then **Y**, **2** Table Box |
| Text Box | **Alt-F9**, **3** | **Alt-F9**, **1**, **1**, then **Y**, **3** Text Box |
| User Box | **Alt-F9**, **4** | **Alt-F9**, **1**, **1**, then **Y**, **4** User Box |
| Equation | **Alt-F9**, **6** | **Alt-F9**, **1**, **1**, then **Y**, **5** Equation Box |
| Line | **Alt-F9**, **5** | **Alt-F9**, **2** Graphics Lines |
| Borders | **Alt-F9**, **7** | **Alt-F9**, **3** Borders |
| Box styles | **Alt-F9**, **8** | **Alt-F9**, **1**, **4** Styles |

The four box types and Equation work the same way. They differ only in their standard look (borders, caption) and in their separate numbering: Figure 1, Figure 2…; Table 1, Table 2…; and so on.

| Box | Typical use | Standard look |
|---|---|---|
| **Figure** | Pictures | Single border, caption "Figure 1" |
| **Table Box** | Tables, figures shown as tables | Thick border top and bottom |
| **Text Box** | Quotations, side notes | Thick border top and bottom, grey shading |
| **User Box** | Anything, without a frame | No border |
| **Equation** | Mathematical formulas | No border, full width |

## Creating a box

1. Put the cursor where the box belongs (usually at the start of a paragraph).
2. Press **Alt-F9**, choose the box type (for example **1** Figure), then **1** (Create). *6.2 interface: **Alt-F9**, **1** Graphics Boxes, **1** Create; the box editor of 6.2 opens instead of the Definition screen (see [The box editor of the 6.2 interface](#the-box-editor-of-the-62-interface)).*
3. The **Definition** screen appears. The last three lines (letters **A** to **Y**) are WordPerfect 6 extras; they are not there when the extras are hidden.

```
Definition: Figure

     1 - Filename
     2 - Contents                 None
     3 - Caption
     4 - Anchor Type              Paragraph
     5 - Vertical Position        0"
     6 - Horizontal Position      Right
     7 - Size                     3.25" wide x 3.25" (high)
     8 - Wrap Text Around Box     Yes
     9 - Edit

     A - Attach To  Paragraph             L - Text Flow  Larger Side
     B - Border/Fill  (of the style)      N - Caption  (of the style)
     Y - Box Style  Figure                P - Content Pos
```

4. Set what you need (see below). Usually: **1**, type the picture's file name, **Enter**.
5. Press **F7** (Exit). The box is inserted as a code. Reveal Codes shows it with its number and file name, for example **[Fig Box:1;PHOTO.JPG;]**.

On the editing screen, the box is shown as an outline of the room it takes from the text, with its type and number in the upper line (for example `FIG 1`), as in 5.1 and 6.2. What is in the box is not shown there. A box anchored to a character is a single block (`█`), and a box with Wrap Text Around Box set to No is not shown on the editing screen at all: look for its code in Reveal Codes. **View Document** (**Shift-F7**, **6**; *6.2 interface: **Shift-F7**, **7** Print Preview*) and printing show the real picture. So do Page Mode and Graphics Mode, see [Screen Views and Bars](Screen-Views-and-Bars).

### The Definition options

| Option | What it does |
|---|---|
| **1 Filename** | The file to put in the box. A picture file (PNG, JPEG, BMP, GIF, WPG, or one of the [older formats](#older-picture-formats)) becomes the box contents; it is stored inside the document, so the document stays complete when you send it. For an Equation box, a text file with the equation; for other boxes, a document file becomes the box text. **F5** at the prompt shows the [built-in pictures](#built-in-pictures). |
| **2 Contents** | 1 None, 2 Graphic, 3 Text, 4 Equation. |
| **3 Caption** | Opens an editing screen for the caption. The box number is already there as a **[Box Num]** code; type your text after it and press **F7**. |
| **4 Anchor Type** | **1 Paragraph**: the box moves with its paragraph. **2 Page**: the box stays at a fixed place on the page; first type the number of pages to skip (0: this page). A box of 5.1 whose place the text has passed already goes to the next page. **3 Character**: the box is treated like a (large) character in the line. |
| **5 Vertical Position** | Paragraph anchor: the distance from the top of the paragraph. For a box from a 5.1 file or made in the 5.1 interface it goes to the space outside the border, as in 5.1, and the lines above the box keep their full width; for other boxes it goes to the border itself, as in 6.2. A box of 5.1 that does not fit on the page with its distance stands as low as it can. Page anchor: Full Page, Top, Center, Bottom or Set Position. Character anchor: Top, Center, Bottom or Baseline of the line. |
| **6 Horizontal Position** | Left, Right, Center or Full (the width between the margins; in text columns, the width of the column). Page anchor: first Margins, Columns or Set Position, then (for Margins and Columns) Left, Right, Center or Full. Columns asks which: `2`, or `1-2` for the first and the last. In text columns a box of 5.1 stands in the column its code is in, unless you name others. |
| **7 Size** | 1 Set Width/Auto Height, 2 Set Height/Auto Width, 3 Set Both, 4 Auto Both. Then type the width and/or height. An automatic height is that of the contents with the inside spacing and the lines of the border. With Auto Both a text box is as wide as its text, at most 3.25". |
| **8 Wrap Text Around Box** | Yes: text flows around the box. No: text runs over or under it. |
| **9 Edit** | For a picture: opens the [image editor](#the-image-editor). For text: opens an editing screen for the box text. For an equation: opens the [Equation Editor](#the-equation-editor). Press F7 when done. |
| **A**, **L**, **B**, **N**, **P**, **Y** (extras) | Attach To and position, text flow, border and fill of this box, caption options, content options, box style: see [More settings of one box](#more-settings-of-one-box) and [Box styles](#box-styles). **U** takes a border of the box's own away again. |

**Two boxes in the way of each other.** In 5.1, and here for boxes from a 5.1 file or made in the 5.1 interface, the second box stands beside the first one, and is made narrower when the rest of the line is too short for it. A box is never wider than the margins without the space outside its border.

## The box editor of the 6.2 interface

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | No box editor: the Definition screen holds the same settings (**1** to **9**, and the extras **A** to **Y**) |
| 6.2 | **Alt-F9**, **1** Graphics Boxes, **1** Create or **2** Edit; or **Graphics**, **Retrieve Image** on the menu bar |

In the 6.2 interface one box holds every setting of a graphics box, arranged and numbered as in 6.2. It is called **Create Graphics Box** for a new box and **Edit Graphics Box (n)** for a box of the document; n is the number of the box in the document.

```
 ╔═══════════════════════════ Create Graphics Box ═══════════════════════════╗
 ║ ┌───────────────────────────────────────────────────────────────────────┐ ║
 ║ │1. Filename...                                                         │ ║
 ║ └───────────────────────────────────────────────────────────────────────┘ ║
 ║  2. Contents  [None            ↕]│ 7. Attach To  [Paragraph           ↕]  ║
 ║                                  │                                        ║
 ║  3. Create Text...               │ 8. Position...                         ║
 ║                                  │    Horiz.  Right (Margin)              ║
 ║  4. Create Caption...            │    Vert.   0"                          ║
 ║  ┌─────────────────────────────┐ │                                        ║
 ║  │                             │ │ 9. Size...                             ║
 ║  └─────────────────────────────┘ │    Width   3.25"                       ║
 ║  5. Options                      │    Height  3.25" (Automatic)           ║
 ║     Content Options...           │                                        ║
 ║     Caption Options...           │ T. Text Around the Box                 ║
 ║                                  │    Text Flows  [On Larger Side  ↕]     ║
 ║  6. Border and Fill...           │    [ ] Contour Text Flow               ║
 ║ ┌───────────────────────────────────────────────────────────────────────┐ ║
 ║ │Y. Box Style...           Figure Box                                   │ ║
 ║ └───────────────────────────────────────────────────────────────────────┘ ║
 ║   Help                                                   OK      Cancel   ║
 ╚═══════════════════════════════════════════════════════════════════════════╝
```

| Key | Item | What it does | On the 5.1 Definition screen |
|---|---|---|---|
| **1** | Filename | A small box asks for the file name. A picture becomes the contents; for an Equation Box a text file is the equation, for other boxes a document becomes the text. **F5** there (the button Built-in Pictures F5) shows the [built-in pictures](#built-in-pictures). The name then stands beside the item | **1** |
| **2** | Contents | A pop-up list: Image, Image on Disk, Text, Equation, None | **2** |
| **3** | Create Text, Edit Text, Image Editor, Create Equation, Edit Equation | The editor of the contents: the text editing screen, the [image editor](#the-image-editor) or the [Equation Editor](#the-equation-editor). With None the text editor opens and the box then holds text. **F7** there comes back to the box | **9** |
| **4** | Create Caption, Edit Caption | The editing screen for the caption. The small frame below shows the start of the caption | **3** |
| **5** | Options | Numbers its two lines: **1** Content Options, **2** Caption Options | **P**, **N** |
| **6** | Border and Fill | The Customize screen for this box alone | **B** |
| **7** | Attach To | A pop-up list: Fixed Page Position, Paragraph, Page, Character Position | **A**, **1** |
| **8** | Position | The box Attach To and Position. Horiz. and Vert. below the item show where the box stands | **A** (also **4** to **6**) |
| **9** | Size | The box Box Size: **1** Width (or auto), **2** Height (or auto). *(Automatic)* below the item marks a size that follows the contents | **7** |
| **T** | Text Around the Box | Numbers its two lines: **1** Text Flows (a pop-up list), **2** Contour Text Flow (a check box; each press turns it on or off) | **L** (also **8**) |
| **Y** | Box Style | The list Graphics Box Styles. A new box that has nothing in it yet takes everything from the style: kind, place, size and contents. Any other box keeps its contents, place and size and takes the look of the style | **Y** |

The settings behind **5** to **9**, **T** and **Y** are described under [More settings of one box](#more-settings-of-one-box) and [Box styles](#box-styles).

**Moving around.** Press a number or letter. The arrow keys and **Tab** move the highlight from item to item, **Enter** does the highlighted one; at the start the highlight is on OK. The mouse works on every item, list, check box and button. In a pop-up list the arrow keys or the first letter of an entry move, **Enter** takes it, **Esc** leaves the list. The small boxes that items open close with **F7** or **Enter** (keep) or **Esc** (leave as it was).

**Keeping the box.** **F7**, or OK, puts the box into the document: a new box at the cursor, an edited box in place of the old one. **Esc** or Cancel leaves the document as it was. After **5** or **T**, **Esc** first takes the numbers back to the whole box.

**Other boxes.** In Edit Graphics Box, **Home**, **PgUp** and **Home**, **PgDn** (or the buttons Previous and Next) go to the box before or after this one in the document. The changes of the box on the screen are put into the document first.

**Retrieve Image** on the Graphics menu of the menu bar opens Create Graphics Box with the file name box already open.

**Limits:**

- A new box starts as the Figure of this program: attached to the paragraph, 3.25" wide. 6.2 starts a Figure Box attached to the page, 2.5" wide.
- Image on Disk is the same as Image: the picture is always kept inside the document.
- Help (**F1**) shows the Graphics page of the program's help, not a page about this box.
- The style list of **Y** shows the styles of the program and of the document; style libraries are not there.
- There is no item that only takes a border of the box's own away (**U** of the 5.1 Definition screen). Choosing the box style again with **Y** does it, as it gives the box the look of the style.

## Editing a box

1. Press **Alt-F9**, the box type, **2** (Edit). The prompt (for example `Figure number? 1`) offers the next box after the cursor.
2. Type the box number, or keep the one offered, and press **Enter**.
3. The Definition screen appears. Change what you need and press **F7**.

*6.2 interface: **Alt-F9**, **1** Graphics Boxes, **2** Edit. The box **Which Box to Edit** asks for the box: **1** Document Box Number (its number in the document; the next box after the cursor is offered), **2** Number of Its Kind (its number among the boxes of one kind; **K** chooses the kind), **3** Next Box or **4** Previous Box from the cursor. **Enter** opens Edit Graphics Box.*

A double click on a box in Page Mode or Graphics Mode opens it too: see [Moving and sizing boxes with the mouse](#moving-and-sizing-boxes-with-the-mouse).

## The image editor

*6.2 interface: in the box editor of a picture, **3** Image Editor.*

The image editor changes how a picture sits in its box. On the Definition screen of a picture, press **9** (Edit). The picture is shown in its box, and the bottom line shows (here with the extras hidden):

```
1 Move; 2 Scale; 3 Rotate; 4 Invert; 5 B&W: 0                             (10%)
```

| Key | Effect |
|---|---|
| **Arrow keys** | Move the picture inside the box |
| **Page Up** / **Page Down** | Make the picture larger / smaller |
| **+** / **-** (or grey + / -) | Rotate the picture |
| **Ins** | Change the step size shown on the right (10%, 25% and so on) |
| **1 Move** | Type the horizontal and vertical offset exactly |
| **2 Scale** | Type the horizontal and vertical scale in per cent |
| **3 Rotate** | Type the angle (0–360 degrees), and whether to mirror the picture |
| **4 Invert** | Swaps light and dark |
| **5 B&W** | Shows the picture in black and white |
| **Home** or **Ctrl-Home** | Resets all changes |
| **F7**, **Enter** or **Esc** | Back to the Definition screen (6.2 interface: to the box editor) |

### Brightness, contrast and fill

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | In the image editor: **6** Bright, **7** Contrast, **8** Fill; **,** and **.** darker and brighter, **<** more and **>** less contrast. Not there when the extras are hidden |
| 6.2 | In the box editor of a picture, **3** Image Editor; there the same keys |

Use these to lighten a dark photograph, to make a picture pale behind text, or to let the page show through a drawing.

With the extras shown, the bottom line of the image editor reads `1 Move; 2 Scale; 3 Rotate; 4 Invert; 5 B&W; 6 Bright; 7 Contrast; 8 Fill:`, with the step on the line above it, at the right.

- **6 Bright**: type a brightness from -100 (all black) to 100 (all white). 0 is the picture as it is. WordPerfect 6 counts from -1.0 to 1.0; you may type it that way too (0.2 is 20).
- **7 Contrast**: type a contrast from -100 (flat grey) to 100 (only the strongest colours). 0 is the picture as it is.
- **8 Fill**: **1** Normal, **2** Transparent (the white parts of the picture let the page show through), **3** White (the coloured areas become white, the dark outlines stay).
- **,** and **.** make the picture darker and brighter by the step shown on the right. **<** raises the contrast, **>** lowers it.

When brightness or contrast is set, the two numbers (brightness/contrast, for example `-20/0`) stand before the step, on the line above the bottom line. The picture is changed on the screen, in View Document, in print and in PDF files. The picture file itself is not changed.

**In other programs and files:** a `.docx` file keeps all three. Word shows brightness and contrast (they are written as Word's own picture settings); the fill is this program's alone. A WordPerfect 5.1 or 6 file does not keep them; the program says so when you save.

**Limits:** the image editor is the one-line editor of 5.1 in both interfaces, not the full screen of 6.2 with its menus. B/W Threshold and Color Adjust (saturation) of 6.2 are not here.

## Moving and sizing boxes with the mouse

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Ctrl-F3**, **4** Page Mode or **5** Graphics Mode; then the mouse on the box |
| 6.2 | **Ctrl-F3**, **4** Page Mode or **3** Graphics Mode; then the mouse on the box, the same way |

In **Page Mode** and **Graphics Mode** (see [Screen Views and Bars](Screen-Views-and-Bars)) you can pick a box with the mouse, move it, change its size, open it or delete it. On the text screen boxes are only outlines, and the mouse does nothing to them.

| What | How |
|---|---|
| Pick a box | Click on it |
| Let it go | **Esc**, any other key, or a click somewhere else |
| Move it | Drag the box |
| Change its size | Drag one of its eight handles |
| Free size at a corner of a picture | Hold **Shift** while you drag |
| Open it | Double click on the box: the Definition screen (6.2 interface: Edit Graphics Box) |
| Delete it | Pick it, then **Del** or **Backspace**, **Y** |
| Take a change back | **Ctrl-Z** (Undo) |

**To pick a box,** click on it. Eight small black squares, the handles, appear at its corners and at the middle of its sides, and the status line shows its name, for example `Figure 1`. The cursor stays where it was. A click on text lets the box go and puts the cursor there, as always.

**To move a box,** press the mouse button on it, drag, and let go. A dashed outline shows where the box will go. The box stays inside the edges of the paper. What the program writes into the box depends on what the box is attached to:

| Attached to | What dragging changes |
|---|---|
| Paragraph | Horizontal Position becomes Set Position. Vertical Position becomes the distance from the top of its paragraph. If you drop the box above its paragraph or on another page, its code moves to the start of the paragraph where you dropped it. |
| Page | Both positions become Set Position, measured from the edges of the paper. The box stays on its page. |
| Fixed Page Position | The two distances from the left and top edge of the paper change. Dropped on another page, the box stays on that page. |
| Character | The box cannot be dragged: it moves with its text. The status line says so. You can still change its size. |

**To change the size,** pick the box, then drag a handle. A handle at the middle of a side changes the width or the height alone. A handle at a corner changes both. A box with a picture keeps its proportions when you drag a corner; hold **Shift** to change both freely. For other boxes it is the other way round: a corner is free, and Shift keeps the proportions. A size you change with the mouse becomes a set size, as if you had typed it at **7 Size**: it is no longer automatic. If you drag a side of a picture box whose height is automatic, only the width is set and the height still follows the picture. A box cannot become smaller than 0.3".

**To edit a box,** double click on it. The Definition screen opens, as with **Alt-F9**, the box type, **2** Edit (in the 6.2 interface Edit Graphics Box).

**To delete a box,** pick it and press **Del** or **Backspace**. The program asks, for example, `Delete [Fig Box:1;STAR.WPG;]? No (Yes)`, as for any code you cannot see; press **Y**. With Reveal Codes open the box is deleted at once.

Each move, each change of size and each deletion is one step for **Undo** (Ctrl-Z).

**Graphics lines** work the same way. Click on a line to pick it; it has a handle at each end and the status line shows `Horizontal Line` or `Vertical Line`. Drag the line to move it: both positions become Set Position. Drag an end to change its length. A double click opens the line screen. **Del** deletes the line.

**Limits:**

- A page box cannot be dragged to another page. Move its code, or attach it to a fixed page position.
- In a table, a paragraph box dragged above its paragraph stays at the top of that paragraph.
- The text is laid out again when you let go, not while you drag.
- The right mouse button does not open a menu for the box.

## More settings of one box

WordPerfect 6 gave each box settings of its own that 5.1 did not have: how the text flows around it, where it is attached, its own border and fill, where its caption goes and how its contents sit. In the 5.1 interface they are the extra letters of the Definition screen (shown only with the extras on). In the 6.2 interface they are items of the [box editor](#the-box-editor-of-the-62-interface). Both open the same small screens; in the 6.2 interface each is a box over the document. Change what you want and press **F7** or **Enter** to keep it, **Esc** to leave it as it was.

A box that uses none of this is a box of 5.1 in every way.

### Text flow around the box

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | Definition screen, **L** Text Flow: **1** Text Flows, **2** Contour Text Flow |
| 6.2 | Box editor, **T** Text Around the Box, then **1** Text Flows (a pop-up list) or **2** Contour Text Flow |

Choose on which side of the box the text runs.

1. On the Definition screen press **L**, then **1**.
2. Choose the side (table below).
3. If you wish, press **2** and **Y** for contour flow.
4. Press **F7**.

| Choice | The text of the document |
|---|---|
| **On Larger Side** | goes beside the box where there is more room |
| **On Left Side** | goes to the left of the box, or to its right where the left has no room for two letters. This is what 5.1 does when Wrap Text Around Box is Yes; boxes made in the 5.1 interface and boxes from 5.1 files have it |
| **On Right Side** | goes only to the right of the box |
| **On Both Sides** | goes on both sides: each line runs up to the box and goes on behind it |
| **On Neither Side** | skips the height of the box and goes on below it |
| **Through Box** | takes no notice of the box. This is Wrap Text Around Box, No |

**2 Contour Text Flow**, Yes: the text follows the outline of the picture, not the rectangle of the box. The border lines and the fill of the box are then left out. The outline is taken from the parts of the picture that are not transparent, so it works with WPG pictures, the built-in pictures and PNG or GIF pictures with a transparent background. A picture without transparent parts (a photograph) has its rectangle as outline. A turned picture and a box with round corners also use the rectangle. A drawing on a white background gets an outline when you set its **Fill** to Transparent in the image editor.

On the editing screen of Text Mode, the two halves of a line that runs on both sides of a box stand on one screen row, left and right of the box outline.

**Limits:** a box cannot be told to stay clear of other boxes or to overlap them; boxes are placed as in 5.1.

### Attach To and position

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | Definition screen, **A** Attach To |
| 6.2 | Box editor, **7** Attach To (a pop-up list) or **8** Position (the box Attach To and Position) |

Fix a box to its paragraph, to a page, to a character in the line, or to one fixed place on one page.

| Line | What it sets |
|---|---|
| **1 Attach To** | **Fixed Page Position**, **Paragraph**, **Page** or **Character Position**. Paragraph, Page and Character are the three anchor types of 5.1 |
| **2 Horizontal Position** | Set Position (a distance from the left edge of the page), Left, Right, Center or Full |
| **3 Distance / Offset** | For Set Position the distance. For Left, Right and Center how far the box is moved from that place: a plain measurement moves it to the right, one with a minus sign to the left |
| **4 Vertical Position** | Set Position, Top, Bottom, Center, Full Page, Baseline, as far as the attachment allows them |
| **5 Distance / Offset** | For Set Position the distance. For Top, Center and Bottom of a page box how far down (minus: up) the box is moved |
| **6 Position Between** | Margins or Columns |
| **7 Page of a Fixed Box** | The page a fixed box stays on |

A box at a **Fixed Page Position** is measured from the top and left edges of the paper, not from the margins. It stays on its page at that place whatever happens to the text: when you type more text before it, the text moves on and the box does not. The page is the one the cursor is on when you choose Fixed Page Position; you can type another page number in **7**.

**Limits:** **6** Columns is kept, but only a box of 5.1 goes by it; other boxes are placed between the margins.

### Border and fill of one box

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | Definition screen, **B** Border/Fill; **U** takes it away again |
| 6.2 | Box editor, **6** Border and Fill |

Give one box a frame of its own, different from the other boxes of its kind. The screen is titled `Box Border and Fill` and has the items of [Customize](#customize) (below, under Borders), filled in with the border the box has now. What you set there belongs to this box alone: the lines of each side and their colour, the room outside and inside, a shadow, round corners, and a fill (shading, pattern or gradient). **U** on the Definition screen takes the box's own border away again; the box then looks as its style says.

**Limits:** in the 6.2 interface no item takes the box's own border away; choose the box style again with **Y**.

### Caption options

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | Definition screen, **N** Caption |
| 6.2 | Box editor, **5** Options, **2** Caption Options |

Put the caption on any side of the box, inside or outside the border, turned, or numbered differently from the other boxes.

| Line | What it sets |
|---|---|
| **1 Side of Box** | Below, above, left or right of the box |
| **2 Border** | Outside of the border, inside of it, or on the border line |
| **3 Position** | Along that side: left, centre or right (for a caption beside the box: top, centre, bottom) |
| **4 Offset from Position** | Moves the caption along the side by this much |
| **5 Caption Width** | `auto` (as wide as the box; beside the box half as wide), a width, or a percentage of the box width such as `50%` |
| **6 Rotation** | None, 90°, 180° or 270° |
| **7 Numbering Method** | As the box options say, or Numbers, Letters or Roman Numerals for this box |
| **8 Counter** | The box counts with its own kind, or with the Figures, Table Boxes, Text Boxes, User Boxes or Equations |

A caption inside the border takes its room from the contents; a box of automatic height grows by the caption. A turned caption is drawn as a picture of its text, so it cannot be searched in a PDF file.

The long labels of **3** and **5** are shown whole: `Position (Left/Top, Center, Right/Bottom)` and `Caption Width (auto, a width, n%)`. On the 5.1 screen the values stand to the right of them.

**Limits:** the offset is a measurement; the percentage offset of 6.2 is not there.

### Content options

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | Definition screen, **P** Content Pos |
| 6.2 | Box editor, **5** Options, **1** Content Options |

Set where the picture, text or equation sits inside its box.

**1** Horizontal Position: Default, Left, Center, Right. **2** Vertical Position: Default, Top, Center, Bottom. Default is what 5.1 does: a picture or an equation in the middle, text at the top left. **3** Preserve Image Width/Height Ratio: No stretches a picture to the whole box.

## Box styles

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Alt-F9**, **8** Box Styles; for the box you are defining, **Y** on the Definition screen |
| 6.2 | **Alt-F9**, **1** Graphics Boxes, **4** Styles; for the box you are defining, **Y** in the box editor |

A box style is a named look for boxes. Use one to give many boxes the same frame and caption, and to change them all at once. The program has eight built in:

| Style | What it is |
|---|---|
| **Figure**, **Table Box**, **Text Box**, **User Box**, **Equation** | The five kinds of 5.1. Their look comes from the **[Fig Opt]** … codes (**4** Options above), as in 5.1 |
| **Button** | A small box in the line of text, drawn like a raised button: grey face, light edges at the top and left, dark edges at the bottom and right. Its text or picture is inside |
| **Watermark Image** | A picture as large as the page, pale, behind the text |
| **Inline Equation** | An equation in the line of text, without a border |

The list of **Y** in the box editor of the 6.2 interface names them as 6.2 does: Figure Box … Equation Box, Button Box, Watermark Image Box, Inline Equation Box.

You can make styles of your own. They are kept in the document.

**Alt-F9**, **8** Box Styles shows the screen `Graphics Box Styles` (in the 6.2 interface a box of that name):

| Choice | What it does |
|---|---|
| **1 Based on Style** | Shows the list of all styles. Choose one, and the Definition screen opens with a new box of that style |
| **2 Create** | A new style of the document. It starts as a copy of the style named in 1 |
| **3 Edit** | Changes a style of the document. Every box based on it changes with it |
| **4 Delete** | Removes a style of the document. Its boxes keep their look as a border of their own |

A style has: **1** its name, **2** the kind of box (which counter numbers it), **3** border and fill, **4** caption options, **5** the caption number style, **6** the numbering method, **7** to **9** what a new box is attached to and where it stands, **W** and **G** width and height, **F** and **O** text flow and contour, **T** the contents, **X**, **Y** and **R** the content options, **U** whether it is drawn as a button.

**Y** on the Definition screen shows the same screen for the box you are defining: **1** bases the box on another style. (In the box editor of the 6.2 interface **Y** shows the list of styles at once.) The box keeps its contents, place and size; its look becomes that of the style, and a border of its own is dropped.

A box based on a style of your own (or on Button, Watermark Image or Inline Equation) takes its border, fill, spacing, caption options and caption number style from the style, not from the **[Fig Opt]** … code. A box of one of the five kinds of 5.1 keeps taking them from that code.

**In other programs and files:** see [Boxes in files](#boxes-in-files) below. Styles of your own are kept in the program's own files only.

**Limits:** the built-in styles cannot be changed (change the five kinds with **Options**, see [Box options](#box-options); copy one of the others with **2** Create). There are no style libraries for box styles. Second-level numbers are those of the box options. The box styles have a screen of their own, not the Style List of 6.2.

## Boxes in files

Pictures and boxes are saved in the .docx file and appear in Word and LibreOffice. Pictures in Word documents you open appear here as Figure boxes. The table says what happens to the settings of WordPerfect 6 above.

| Format | What is kept |
|---|---|
| `.docx` | Everything, exactly. Word itself shows: the side the text flows on, contour (as a tight wrap with the outline of the picture), a box at a fixed place (measured from the page), brightness and contrast, the border, fill, shadow and round corners of a box, a button (as a bevelled shape). The rest (styles by name, caption options, content options, offsets) is for this program only. Pictures and text boxes made in Word come in with their text flow, fixed place, brightness, contrast, shadow and round corners |
| WordPerfect 6 (`.wpd`) | Read and written: the side the text flows on, contour, Fixed Page Position, the Button, Watermark Image and Inline Equation styles, content options, caption options. Not kept: the document's own box styles, a border of a single box, brightness and contrast, the counter, offsets from a named position, the exact place and size of a box made in the 5.1 interface or read from a 5.1 file, where the rules of 5.1 differ. The program says what was left out when you save |
| WordPerfect 5.1 | Text on the left of the box, for this program only. None of the rest: 5.1 has no such settings. The box is saved as a 5.1 box of its kind, and the program says what was left out |
| RTF, OpenDocument | Graphics boxes are not written to these formats at all |

## New number

**Alt-F9**, the box type, **3** New Number. *6.2 interface: **Alt-F9**, **1** Graphics Boxes, **3** Numbering opens the box Counters, as in 6.2: the counters of the five kinds of box (Figure Box … Equation Box) are listed there with the other counters, and their values can be set (see [Formatting](Formatting)).*

Starts the numbering of this box type at a new number from the cursor on. At the prompt (for example `Figure number? 1`) type the number and press **Enter**. Code: **[New Fig Num:n]** (and similar).

## Box options

**Alt-F9**, the box type, **4** Options. *6.2 interface: **Alt-F9**, **1** Graphics Boxes, **B**, **5** Options, then the box type (**1** Figure Box … **5** Equation Box). The box `Figure Box Options` (and so on) has the same nine items as a 6.2 box: **1** Border Style and the spaces **2** and **3** in groups of Left, Right, Top and Bottom (the number of **2** and **3** types Left at once, **Enter** goes on), lists for the numbering methods and the position of the caption, and **Up**/**Down** change the gray shading by 10. OK puts the code in. The real 6.2 has no such box (it sets this in the styles of the boxes), so its look is this program's own.*

Sets the look of all boxes of this type from the cursor on. Code: **[Fig Opt]** (and similar).

| Option | What it does |
|---|---|
| **1 Border Style** | Left, right, top and bottom border: None, Single, Double, Dashed, Dotted, Thick or Extra Thick. |
| **2 Outside Border Space** | Space between the border and the surrounding text (left, right, top, bottom). |
| **3 Inside Border Space** | Space between the border and the contents. |
| **4 First Level Numbering Method** | Off, Numbers, Letters or Roman Numerals. |
| **5 Second Level Numbering Method** | The same, for a second level (for example 1a, 1b). |
| **6 Caption Number Style** | The text of the number in the caption, for example `[BOLD]Figure 1[bold]`. |
| **7 Position of Caption** | Below or above the box, outside or inside the border. |
| **8 Minimum Offset from Paragraph** | How far a paragraph-anchored box may move up when there is not enough room. |
| **9 Gray Shading** | Background shading in per cent of black (0 = none). |

The width and shading of the border styles themselves are set in **Shift-F8**, **4** Other, **8** Border Options. *6.2 interface: **Shift-F8**, **7** Other, **O** Border Options.*

## Graphics lines (Alt-F9, 5)

*6.2 interface: **Alt-F9**, **2** Graphics Lines shows **1** Create, **2** Edit and **3** Styles, as in 6.2 (also **L** once more, the Graphics Lines box). See [Graphics lines in the 6.2 interface](#graphics-lines-in-the-62-interface).*

```
Create Line: 1 Horizontal; 2 Vertical; 3 Edit Line: Horizontal;
4 Edit Line: Vertical: 0
```

Choose **1** or **2** to create a line, or **3** or **4** to edit the nearest line of that kind. The line screen shows:

| Option | Horizontal line | Vertical line |
|---|---|---|
| **1 Horizontal Position** | Left, Right, Center, Full or Set Position | Left, Right, Between Columns or Set Position |
| **2 Vertical Position** | Baseline or Set Position | Full Page, Top, Center, Bottom or Set Position |
| **3 Length of Line** | The length (Auto = as long as possible) | |
| **4 Width of Line** | The thickness | |
| **5 Gray Shading** | In per cent of black (100% = black) | |

Press **F7** to insert the line. Codes: **[HLine:…]**, **[VLine:…]**. With the extras shown, the line screen has four more lines, **6** to **9** (below).

### Graphics lines in the 6.2 interface

**Alt-F9**, **2** Graphics Lines, **1** Create opens one box, **Create Graphics Line**, as 6.2 has it:

| Item | What it does |
|---|---|
| **1** Line Orientation | Horizontal or Vertical (a pop-up list). Changing it starts the line again with the values 6.2 gives a new line of that direction: horizontal Full, Baseline, 6.5" (the width between the margins); vertical Left, Full, 9" (the page down), Spacing 0.125". |
| **2** Horizontal Position | Horizontal line: Set, Left, Right, Centered, Full. Vertical line: Set, Left, Right, Centered. Set opens the distance from the left edge of the page beside the list. |
| **3** Vertical Position | Horizontal line: Set, Baseline. Vertical line: Set, Top, Bottom, Centered, Full. Set opens the distance from the top of the page. |
| **4** Thickness | Auto (the thickness of the line style) or Set: the thickness beside the list (6.2 starts it at 0.013"). |
| **5** Length | The length of the line; dim for a Full line, which is as long as the page allows. |
| **6** Line Style... | The list **Line Styles**: Single Line, Double Line, Dashed Line, Dotted Line, Thick Line and the others, then the line styles of the document. With Thickness Auto the thickness follows the style. |
| **7** Color | **U** Use Line Style Color, or **C** Choose Color..., which opens Color Selection; the colour is named beside it. |
| **8** Spacing... | A horizontal line: the box **Horizontal Graphics Line Spacing**, **1** Space Above Line and **2** Space Below Line; the line takes that room above and below it. A vertical line: the box **Vertical Graphics Line Spacing**, one distance between the margin and the line, typed at once. |

The items take their numbers and the highlighted letters; a pop-up list opens with its choice marked, the arrows move in it, Enter takes it, Esc leaves it. A field opens with its value selected: type and press Enter. **OK** or **F7** inserts the line, **Cancel** or **Esc** inserts nothing.

**2** Edit opens **Select Graphics Line To Edit**: **1** Graphics Line Number (the number of a line in the document, counted from the top; it starts at the last line before the cursor), **2** Next Graphics Line or **3** Previous Graphics Line (from the cursor). **Edit Line** opens the box **Edit Graphics Line**, the same box with two more buttons: **Previous Home,PgUp** and **Next Home,PgDn** keep what you changed and go to the line before or after (if there is none, `ERROR: Graphics line not found`). A double click on a line opens Edit Graphics Line too.

In the boxes a value that cannot be taken (a letter in a measure, a line number 0) gives its message and stays in its field, with Enter and with F7 alike; fix it, or Esc leaves the field. Tab into the number of Select Graphics Line To Edit marks Graphics Line Number. One change of a line in Edit Graphics Line (or on the 5.1 line screen) is one step of Undo. A box closed from outside (by a macro) changes nothing unless something was changed in it.

**Limits:** 6.2's Between Columns for a vertical line is not in the box. A vertical line Centered stands halfway between the margins; Reveal Codes of the 6.2 interface calls it `[VLine:Centered,…]`, the 5.1 interface `Between Columns` (its name for the same place, where the 5.1 line screen puts it). A Centered vertical line of a 6.x file is read as centred and written back to a 6.x file as Centered (one placed with Centered in the 6.2 interface too); one placed with Between Columns in the 5.1 interface is written as Between Columns. Gray Shading of the 5.1 line screen is not in the box; a shading a line has is kept. A horizontal line keeps its space above and below in this program's files; the 6.x file writes the space of a vertical line from the margin as 6.2 does (a line whose spacing was never set as such, one whose spacing was set, also 0.125", with its distance), and the list of what was not kept names the others. A vertical line of a 6.x file whose spacing was never set stands 0.083" from the margin, as before (the real 6.2 draws it 0.125" away).

### Line styles and colours

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | On the line screen: **6** Line Style, **7** Color, **8** Spacing, **9** Line Styles of the Document. Not there when the extras are hidden |
| 6.2 | **Alt-F9**, **2** Graphics Lines, **1** Create (or **2** Edit), then on the line screen the same numbers **6** to **9**; also **Graphics**, **Line Styles** on the menu bar |

A graphics line need not be a plain black bar. It can be double, dashed or dotted, it can have a colour, and you can make line styles of your own.

1. Create or edit a line as above.
2. Press **6** (or **7**). The small screen `Line Style and Color` shows **1** Line Style and **2** Color.
3. Press **1** and choose a style from the list: None, Single, Double, Dashed, Dotted, Thick, Extra Thick, Thin Thick, Thick Thin, and then the line styles of the document. Type its number or letter, or move to it and press **Enter**.
4. Press **2** for a colour. On the screen `Line Color`, **1** shows the list of colours, **2** takes a mixture of red, green and blue in per cent. Press **Enter** to go back.
5. Press **Enter** to go back to the line screen. A new line style brings its own thickness. Change it with **4** Width of Line if you like: the width is the whole of the line, both strokes of a double line together.
6. Press **F7** to insert the line.

The list of colours starts with `Default (Black)`: the standard colour of the line (the code names no colour). `Black` after it is an explicit black.

**8 Spacing** stores a distance to keep free beside the line. It is kept in the files of this program. It does not move the text.

In Reveal Codes the style and colour stand at the end of the code: **[HLine:Full,Baseline,6.5",0.013",100%,Dashed,Red]**.

**Line styles of your own.** Press **9** on the line screen (6.2 interface: also **Graphics**, **Line Styles**).

| Option | What it does |
|---|---|
| **1 Create** | A new line style: **1** Line Style Name, **2** Thickness, **3** Pattern from a list (Solid, Dashed, Dotted, Dash Dot, Dash Dot Dot, Long Dashes, Short Dashes), **4** Custom Pattern. For **4** type the lengths of line and gap in turn, for example `0.1 0.05`. |
| **2 Edit** | Changes one of the document's line styles. Every line that uses it changes with it. |
| **3 Delete** | Removes one, after the question `Delete: name?` (No is chosen as it opens). A line style that a line, a border or a border style of the document uses is not deleted: the status line says `ERROR: Style in use — it cannot be deleted`. The same holds for **Border Styles of the Document** on the Customize Border screen. |

Press **Enter** to save the style. It belongs to the document and is saved with it. It appears at the end of every list of line styles, for graphics lines and for the sides of borders.

**Copied, cut and retrieved.** What you copy or cut (the clipboard, Ctrl-F4 Move and Copy, the rows, columns and blocks of a table, a tabular column or rectangle) remembers the document it came from. Deleting a line style there renumbers only what came from that document; what came from another document is left alone. Pasted into another document, a line of your own style takes that document's line style of the same name and look, and becomes a single line where there is none: never another style. A file retrieved into a document (Retrieve, also from the Open box of 6.2 and by a macro, a subdocument of a master document, a merge, a sort from a file, an earlier version put back, the styles of a style library) brings the line styles and border styles its codes use: they are added under their names. If the document has a line style of that name with another look, the new one is added as `name 2` and the lines keep their look; retrieved again, it uses that `name 2` and adds no further copy. A border style of that name with another look is not taken over: the border keeps its look as a border of its own. The other way, Block Save, Append to a file and a sort into a file write the line and border styles their codes use into the file (appending to a file adds them to the ones it has). A master document condensed with Save writes each subdocument with its own line styles, as they were in its file. A style library saved by this version carries the line and border styles of its document (earlier versions read its styles as before).

**In other programs and files:**

- **Word (.docx):** a styled or coloured line is saved as a line shape with its dashes and colour. A file saved by this program opens again with everything as it was. This was not checked in Microsoft Word.
- **WordPerfect 6 files (.wpd):** line style and colour are saved and read. A line style of your own keeps its name and thickness; its pattern is saved as solid, dashed or dotted. Spacing is not saved.
- **WordPerfect 5.1 files (.wp5):** the line is saved as a plain line. The program tells you so.

**Limits:**

- A line style has one stroke. Styles of two strokes are the built-in Double, Thin Thick and Thick Thin.
- The real WordPerfect 6.2 could not create a line style on the test machine, so files with its own user-made line styles were not tested.

## Equations

An Equation box holds a formula written in the WordPerfect equation language. Create an Equation box (**Alt-F9**, **6**, **1**; *6.2 interface: **Alt-F9**, **1**, **1**, **Y**, **5** Equation Box*) and press **9** (Edit; *6.2 interface: **3** Create Equation*). The **Equation Editor** opens. Examples:

| You type | You get |
|---|---|
| `x SUP 2` or `x^2` | x² |
| `a SUB i` or `a_i` | aᵢ |
| `{a+b} OVER {c+d}` | a fraction |
| `SQRT {x^2 + y^2}` | a square root |
| `NROOT 3 {x}` | a cube root |
| `SUM FROM {i=1} TO n i` | a sum with its limits above and below |
| `LEFT ( a OVER b RIGHT )` | parentheses as tall as the fraction |
| `MATRIX {a & b # c & d}` | a matrix: `&` between columns, `#` between rows |
| `x HAT`, `v VEC` | x with a hat, v with an arrow over it |
| `alpha`, `ALPHA`, `INF`, `LE` | α, Α, ∞, ≤ |

Use `{` and `}` to group parts. Blanks only separate words; `~` is a space you see, `` ` `` a thin one. The equation is drawn in Page Mode, View Document and when printing.

### The Equation Editor

The screen has three parts. On top the equation is drawn (5.1 interface: the window `Display`; 6.2 interface: `View Equation`). Below it is the window where you type the equation text (`Editing`; `Type Equation Text`). At the right is the **palette**: the keywords and symbols of the language in eight sets. The line under the windows names the highlighted palette item and says what it does; the bottom line names the keys.

| What | 5.1 interface | 6.2 interface |
|---|---|---|
| Open the editor | Definition screen of the box, **9** | box editor, **3** Create Equation or Edit Equation |
| Go to the palette | **F5** | **F5** |
| Choose another set | **PgUp**, **PgDn** | **F5** once more opens the Set list; **PgUp**, **PgDn** also work |
| Move in the palette | arrow keys, **Home**, **End**, a letter | the same |
| Put in the keyword | **Enter**, or double-click the item | **Enter**, the **Keyword** button, or double-click |
| Put in the symbol itself | **Ctrl-Enter** | **Ctrl-Enter** or the **Symbol** button |
| Back to the text | **F5** or **Esc** | **Esc** |
| Draw the equation anew | **Ctrl-F3** | **Ctrl-F3** |
| Look at the drawing | **Shift-F3**: arrows move it, **PgUp**/**PgDn** make it larger or smaller, **Home** puts it back, **Shift-F3** goes back | the same |
| Keep the equation | **F7** | **F7** |
| Leave it as it was | **Esc** | **Esc** |

The bottom line of the 5.1 screen names the key that cancels on your keyboard: `Esc Cancel` with the Alternate keyboard, `F1 Cancel` with the original one. The palette line says `F5 or Esc Back` (or `F5 or F1 Back`) in the same way.

*From WordPerfect 6:* the Set list and the Keyword and Symbol buttons of the 6.2 interface.

1. Type the equation in the lower window. **Enter** starts a new line there; a line end counts as a blank. **Backspace**, **Del**, the arrow keys, **Home** and **End** work as usual. A click puts the cursor where you click.
2. To put in a command or symbol, press **F5**, choose the set and the item, and press **Enter**. The keyword goes in with a blank before and after it, and you are back in the text.
3. Press **Ctrl-F3** to see the equation drawn. The drawing changes only when you ask for it, as in WordPerfect 5.1.
4. Press **F7**. The equation goes into the box. If you changed the text and press Cancel instead, the program asks first.

On a screen that shows only text, the drawing window shows the equation as one line, for example `(a + b)/2` or `x²`.

**The eight sets:**

| Set | What it holds | Examples |
|---|---|---|
| Commands | the words that arrange things | `OVER`, `SUP`, `SQRT`, `NROOT`, `FROM`, `TO`, `LEFT`, `RIGHT`, `STACK`, `STACKALIGN`, `MATRIX`, `BINOM`, `UNDERLINE`, `BOLD`, `PHANTOM`, `HORZ`, `VERT`, `LONGDIV`, `SCALESYM` |
| Large | large operators, each also in text size, and brackets | `SUM` and `SMALLSUM`, `INT`, `OINT`, `PROD`, `BIGCUP`, `LPAREN`, `LFLOOR`, `LANGLE` |
| Symbols | operators and relations | `TIMES`, `PLUSMINUS`, `LE`, `NE`, `APPROX`, `EQUIV`, `PARTIAL`, `INF`, `FORALL`, `DEG` |
| Greek | the small and capital letters and their other shapes | `alpha`, `ALPHA`, `varepsilon`, `vartheta`, `varphi`, `varsigma` |
| Arrows | arrows of all directions, double arrows, triangles, squares, circles | `BECOMES` (→), `IMPLIES` (⇒), `UPARROW`, `MAPSTO`, `TRIUP`, `SQUARE` |
| Sets | set signs, crossed-out relations, Fraktur and hollow letters | `SUBSET`, `IN`, `NOTIN`, `EMPTYSET`, `REAL`, `IMAG`, `NATURAL`, `ALEPH` |
| Other | accents over the item before them, and dots | `HAT`, `BAR`, `VEC`, `DOT`, `DDOT`, `TILDE`, `CHECK`; `DOTSAXIS`, `DOTSLOW`, `DOTSVERT`, `DOTSDIAG` |
| Functions | function names, set upright | `sin`, `cos`, `log`, `ln`, `lim`, `max`, `det`, `mod` |

Keywords may be written in any case, except Greek letters: `alpha` is small, `ALPHA` capital. A symbol typed or put in with **Ctrl-Enter** works like its keyword. `HORZ n` and `VERT n` move what follows by n hundredths of the font size. `MATRIX {MATFORM {ALIGNL & ALIGNR} …}` lines the columns up left and right. `LINESPACE n` sets the line spacing (in percent) of the next stack or matrix. `\` takes the next character or word as it is: `\{` shows a brace.

**Limits:**

- An equation does not look exactly as WordPerfect drew it. The program sets it in Times New Roman, with letters in italics and numbers and function names upright, and arranges fractions, scripts, roots, limits and brackets by the same rules. But the sizes and the spaces (how high a script stands, how far a bar reaches past a fraction, how tall a bracket grows) are its own, so the same equation can come out a little wider, narrower, taller or lower than in WordPerfect, and the text around a box may break at another place.
- WordPerfect 6.2 gives some arrows, set signs and shapes no keyword; this program gives them one of its own (for example `UPARROW`, `SUBSETEQ`, `TRIUP`). In a file for the real WordPerfect, put such an item in as a symbol (**Ctrl-Enter**).
- The menus of the 6.2 Equation Editor (retrieving and saving the equation as a file or a picture, font and colour settings, the zoom choices, its button bar) and the Equation keyboard are not here.
- The real WordPerfect 6.2 could not open its Equation Editor on the test machine, so the 6.2 screen follows the 6.2 help, not a picture of the real one.

## Borders (Alt-F9, 7)

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Alt-F9**, **7** Borders, then **1** Paragraph or **2** Page. Also **Shift-F8**, **1** Line, **B** Paragraph Borders and **Shift-F8**, **2** Page, **B** Page Borders |
| 6.2 | **Alt-F9**, **3** Borders, then **1** Paragraph or **2** Page; or **Graphics**, **Borders** on the menu bar. Also **Shift-F8**, **1** Line, **5** Paragraph Borders and **Shift-F8**, **3** Page, **B** Page Borders |

A border is a box drawn around paragraphs or around the text of a page. It can have a fill behind the text. Each side can have its own line, the corners can be round, and the box can throw a shadow. Use it to set off a notice or a quotation, or to frame every page of a document.

1. Put the cursor in the paragraph, or on the page, where the border is to start. To frame only some paragraphs, mark them with Block (**Alt-F4**) first.
2. Press **Alt-F9**, **7**, then **1** Paragraph or **2** Page. This screen appears:

```
Paragraph Border

     1 - Border Style                       Single
     2 - Fill (percent of black)            None
     3 - Border Off
     L - Fill Style                         None
     C - Customize
```

*6.2 interface: the box `Create Paragraph Border` (`Edit Paragraph Border` when a border is already in force there; the same for Page and Column) works as in 6.2; see [The border boxes of the 6.2 interface](#the-border-boxes-of-the-62-interface) below.*

**3** Columns on the Borders menu (both interfaces) frames text columns: see [Column borders](Tables-Columns-and-Math#column-borders).

3. Change what you need:

| Option | What it does |
|---|---|
| **1 Border Style** | A list of border styles. The first are one line on all four sides: None, Single, Double, Dashed, Dotted, Thick, Extra Thick, Thin Thick, Thick Thin. Then come Shadow, Thick Shadow, Rounded, Rounded Shadow, Button, Top and Bottom, Thick Top and Bottom, Line Below and Line at Left. A style sets the lines, the corners and the shadow. The fill and the spacing stay as they are. |
| **2 Fill** | A grey fill behind the text, in per cent of black. 10 is a light grey. Type 0 for no fill. Choose the style None and a fill to get a grey area without lines. |
| **3 Border Off** | Ends a border that was started earlier, from here on. It leaves the screen at once. |
| **L Fill Style** | Every kind of fill: see *Fill styles* below. |
| **C Customize** | Each side its own line, spacing, corners, shadow: see *Customize* below. |

4. Press **F7** to put the border in. Press **Esc** (Cancel) to leave everything as it was.

**Paragraph border.** The border starts with the paragraph the cursor is in. It goes on for every paragraph after it, until you choose **3** Border Off in a later paragraph. Paragraphs that follow each other stand in one box. With a Block on, the border ends after the block by itself. The box is a little wider than the text, and there is a little room above and below it. If the box does not fit on the page, it is closed at the bottom of the page and starts again at the top of the next page.

**Page border.** The border starts on the page the cursor is on. It is printed on every page after it, until you choose **3** Border Off on a later page. The box goes around the whole text area, just outside the margins. Headers and footers are inside it.

### The border boxes of the 6.2 interface

**Alt-F9**, **3** Borders, then **1** Paragraph, **2** Page, **3** Column or **4** Styles (or **Graphics**, **Borders** on the menu bar). The boxes are those of WordPerfect 6.2, with its numbers and letters; **Tab** goes from OK to Cancel and then through the items, the mouse clicks an item, **F7** or OK takes a box and goes back to the box below it, **Esc** or Cancel leaves it as it was.

| Box | What is in it |
|---|---|
| **Create Paragraph Border** (Page, Column) | **1** Border Style... (the list Border Styles; Enter or a double click chooses), **2** Fill Style... (the list Fill Styles), **3** Customize..., **O** Off (takes a border in force away from here on). OK puts the code in and goes back to the document. |
| **Customize Paragraph Border** (Page, Column) | **1** Based on Border Style..., **2** Lines..., **3** Color..., **4** Spacing..., **5** Shadow..., **6** Corners..., **7** Fill...; under them a table of the four sides with their line, the room outside and inside. **Close** goes back. |
| **Border Line Styles** | **1** Select All, **2** Left, **3** Right, **4** Top, **5** Bottom Line (the list Line Styles), **6** Separator Line. |
| **Border Line Color** | **1** Use Line Style Color, **2** Choose One Color (the box Color Selection). |
| **Border Spacing** | **1** Automatic Spacing; **2** and **3** Set All outside and inside; **4** Outside and **5** Inside Spacing: the number types Left at once, **Enter** goes on to Right, Top and Bottom. |
| **Shadow** | **1** Shadow Type (None, Upper Left, Lower Left, Upper Right, Lower Right), **2** Shadow Color, **3** Shadow Width. |
| **Border Corners** | **1** Square, **2** Rounded, **3** Corner Radius. |
| **Fill Style and Color** | **1** Fill Style, **2** Foreground Color, **3** Background Color. |
| **Border Styles** (**4** Styles, and **1** of the boxes above) | The styles of the document and the ones built in (marked •); `*` marks the style of the border being made. **1** Select, **2** Create (a name first, then the box Create Border Style), **3** Edit, **4** Delete (only a style of the document), **N** Name Search. Editing a built-in style keeps the change as a style of the document under the same name; the list then shows it once, as the document's. |
| **Line Styles** | The line styles, with **1** Select, **2** Create (a name first, New Line Style Name), **3** Edit, **4** Delete of the line styles of the document. |

**Names, Delete and Cancel, as in 6.2.** A name that a style of the document has already (capitals aside) is refused with `Style name already exists`; the name stays to be changed. **4** Delete asks `Delete: name?` (No is chosen as it opens). A style that a border uses, a line style that a line, a border or a border style uses, and the line style just made for a border are not deleted: Delete is dim there. When a line style is deleted, the ones after it keep their lines everywhere: in the text, notes, headers, boxes, tables, the Document Initial Codes, the border styles and the border being made, a block kept for Retrieve and the clipboard; this also holds from inside a note, and a style that the text below a note uses counts as used there. Made, changed or deleted styles stay when the box they were made from is cancelled; the document counts as changed. They are not steps of **Undo**: deleting a line style drops the earlier steps of Undo and Undelete, and a change of a border style that changed borders drops the steps of Undo; the status line then says `Undo history cleared`. A style made or changed that no code uses keeps them. In Reveal Codes a line style of the document shows by its name.

**A border uses its style.** A border chosen from a style of the document uses that style by its name: when the style is edited, the borders that use it change with it, and no others (not a border of another style that looks the same, not a border that was changed after the style was chosen). Files of versions before 2.0.10 did not record the style of a border: such a border is taken to use the one style of the document it looks exactly like.

**OK with nothing changed** leaves a border code exactly as it was and the document unchanged, also after looking through Customize and the lists. A box closed from outside (a click on the menu bar, Alt-F4) changes the document only when something was changed in it; a value being typed and not ended with Enter or Tab is not taken then, and a value that cannot be taken means nothing of that box is.

**Where the codes go, as in 6.2:** a paragraph border at the start of the paragraph, a page border at the top of the page, a column border at the start of the paragraph (in the Columns box: with the column definition). A page that begins inside a table gets its page border as 6.2 does it: a **[Delay:n]** code holding it at the top of the page the table begins on (no code goes among the table's codes; the pages before keep their border). A page border held in a **[Delay]** (also one read from a 6.x file, or left when the table is gone) belongs to the page it waits for: Page Border shows it there, Off on that page takes it out, a change replaces it, and a Delay that holds other codes too keeps them; Reveal Codes shows **[Delay:n]**, and editing that code shows what it holds. Version 2.0.9 shows such a page border one page early (from the page the table begins on); this cannot be changed in a file that 6.2 and this version read alike. RTF and OpenDocument files have no Delay Codes: saving one says `not kept: page border in [Delay]`. In a footnote or endnote a page or column border code goes behind the note's number. Border Off where a border began takes the code away, and an Off after it that would then do nothing goes too.

What cannot be done here is dim and takes no keys:

- **Graphics Mode** in Customize.
- **6** Separator Line of a paragraph border: this program draws no line between the paragraphs of one border.
- **Corners** of a paragraph and of a column border, as in the real 6.2. Round corners for a paragraph: make a border style in **4** Styles, **2** Create (its Corners item is not dim) and choose it.
- The libraries (Personal and Shared Library), **5** Copy, **6** Save, **7** Retrieve and **8** Options of the lists.

A column border with lines both around the columns and between them draws the line between them as the line of the left side; another Separator Line says so.

### Fill styles

| Interface | Keys |
|---|---|
| 5.1 | Border screen, **L** Fill Style; or Customize, **7** Fill |
| 6.2 | Border box, **2** Fill Style; or Customize, **7** Fill |

The screen `Fill Style` sets what fills the border: a grey or coloured shading, a pattern of lines or dots, or a gradient from one colour to another.

| Option | What it does |
|---|---|
| **1 Fill Style** | None, Shading, six patterns (Horizontal Lines, Vertical Lines, Diagonal Lines 1 and 2, Crosshatch, Dots) and three gradients (Linear Gradient, Radial Gradient, Rectangular Gradient). |
| **2 Shading Percent** | How much of the foreground colour a shading has. |
| **3 Foreground Color (Start)** | The colour of a shading and of the lines of a pattern. A gradient starts with it. |
| **4 Background Color (End)** | The colour between the lines of a pattern. A gradient ends with it. Without one it is white. |
| **5 Gradient Angle** | The direction of a linear gradient in degrees. 0 runs from left to right, 90 from the bottom up. |
| **N Fill Styles of the Document** | Save this fill under a name of your own, or delete one: see *Styles of your own* below. |

A linear gradient runs across the box. A radial one starts in the middle and spreads in circles. A rectangular one starts in the middle and spreads in rectangles.

### Customize

| Interface | Keys |
|---|---|
| 5.1 | Border screen, **C** Customize |
| 6.2 | Border box, **3** Customize |

The screen `Customize Border` gives each side its own line, and sets spacing, shadow and corners. Its numbers are those of WordPerfect 6.2. The same screen, titled `Box Border and Fill`, sets the border of one graphics box (see [Border and fill of one box](#border-and-fill-of-one-box)).

| Option | What it does |
|---|---|
| **1 Based on Border Style** | Start again from one of the border styles. |
| **2 Lines** | **1** Select All gives all four sides one line. **2** Left, **3** Right, **4** Top and **5** Bottom give one side its own line style and colour. Choose None to leave a side open. |
| **3 Color of All Lines** | One colour for all four lines. |
| **4 Spacing Outside** | Room between the line and what is around the box: left, right, top, bottom. A page border moves in towards the text by this much. |
| **I Spacing Inside** | More room between the text and the line: left, right, top, bottom. |
| **5 Shadow** | None, Lower Right, Lower Left, Upper Right or Upper Left. **W** sets its width, **D** its colour. |
| **6 Corners: Radius** | Type a radius for round corners, for example `0.2`. Type 0 or `s` for square corners. |
| **7 Fill** | The fill styles screen. |
| **N Border Styles of the Document** | Save this border under a name of your own, or delete one: see *Styles of your own* below. |

Press **Enter** to go back to the border screen, then **F7** to put the border in.

When each side has its own line, a round corner is drawn only where both lines that meet there exist.

### Styles of your own

| Interface | Keys |
|---|---|
| 5.1 | Customize, **N** Border Styles of the Document; Fill Style, **N** Fill Styles of the Document |
| 6.2 | The same letters in the boxes Customize Border and Fill Style |

You can keep a border or a fill under a name and use it again anywhere in the document.

1. Make the border on the Customize screen, or the fill on the fill styles screen.
2. Press **N**. A small screen shows **1** Save under the Name and **2** Delete; the list of the document's styles stands beside **2**.
3. Press **1**, type a name and press **Enter**. Press **Enter** again to go back.

The name now stands at the end of the list of border styles (**1** Border Style, and **1** Based on Border Style) or of fill styles (**1** Fill Style). Choose it there like any other style. A border style of your own brings everything with it: lines, colours, spacing, corners, shadow and fill. The lists of the graphics box and table screens show the same styles.

**To change a style,** choose it, change it, and save it under the same name again. Every paragraph, page and column border that was this style changes with it, wherever it is: in the text, in notes, headers and footers, in the Document Initial Codes, also when the style is changed from inside a note. Borders of tables and graphics boxes keep what they had: choose the style for them again. What a border looks like is kept in its code; the style's name is only a link: a border that comes back with another look than its style's (Undo, Undelete, a paste from another document, a file of an earlier round) keeps its look and is a border of its own. A document saved by version 2.0.9 or earlier: a border that looks exactly like one style of the document is taken to use it, as those versions treated it (also when that look is a plain one such as Double); when two styles look alike, neither (borders in notes and headers, which those versions did not change, are not taken).

**To delete a style,** press **N**, **2** and choose it. A border style that a border of the document uses is not deleted: `ERROR: Style in use — it cannot be deleted` stands on the bottom line until the next key (in 6.2, Graphics, Borders, Styles: **4** Delete is dim on it and the status line says the same). The question `Delete: name?` comes for one that is not in use.

The styles belong to the document and are saved with it. In a WordPerfect 6 file (.wpd) a border style keeps its name and the lines of each side and its shadow, also when no border uses it (as 6.2 keeps it); a grey fill style that is in use keeps its name. Fill, spacing and round corners of a border style no border uses are not saved there, and the program says so; a fill style that is not used is not saved.

**On the screen.** The normal editing screen does not show borders. Look at them with View Document (**Shift-F7**, **6**; *6.2 interface: **Shift-F7**, **7***). Page Mode and Graphics Mode show them too. In Reveal Codes you see **[Para Border:Single;Fill 10%]**, **[Page Border:Double]** and **[Para Border:Off]**, **[Page Border:Off]**. A customized border names its parts: **[Para Border:L Single,R None,T Thick,B Thick;Fill Dots;Round;Shadow]**. Delete the code to remove the border.

**In other programs and files:**

- **Word (.docx):** borders are saved in the file. Word and LibreOffice show the paragraph borders and their fills. They show a page border too, but Word knows only one page border for a document: it shows the first one, on all pages, or on all pages but the first when the border starts after a hard page break. Word has no fill for a page border. This was checked in LibreOffice only, not in Microsoft Word.
- **Word (.docx), customized borders:** each side is saved with its own line and colour. A shadow and the six patterns are saved as Word's own. Word's paragraphs have no round corners and no gradients: Word shows square corners and one colour between the two colours of the gradient. A file saved by this program still opens here with the round corners and the gradient, as long as it was not changed in another program.
- **Opening Word documents:** paragraph borders come in with the lines, colours, shadow and shading they have. A border on one side only comes in as a border with that one side.
- **RTF and OpenDocument (.odt):** these get the paragraph borders with each side, its colour, the shadow and the fill as one colour, and they are read back that way: a border on some sides only, the colour of each line, Thin Thick and Thick Thin, the shadow and a fill in one colour. Patterns and gradients come back as one colour, round corners and spacing not at all. A page border gets each side its line too; in RTF its lines are black.
- **HTML:** gets the paragraph border as one line style and a grey fill. RTF gets one page border, as Word does, without a fill. An OpenDocument file has one page border for the whole document. HTML gets no page border.
- **WordPerfect 6 files (.wpd):** paragraph and page borders are saved and read, with the line and colour of each side and the shadow. Round corners, spacing, patterns, gradients and fill colours are not saved in a .wpd file: the program tells you so, and the fill is saved as grey. When a file from WordPerfect 6 changes the shadow, the spacing or the corners of a border style in the border code itself, that part is not read.
- **WordPerfect 5.1 files (.wp5):** a 5.1 file cannot hold borders. The program tells you so when you save one.

**Limits:**

- Text in tables and in text columns gets no paragraph border. Text columns have a border of their own (**3** Columns, above).
- The widths of the seven line styles of 5.1 are set in **Shift-F8**, **4**, **8** Border Options (*6.2 interface: **Shift-F8**, **7**, **O***).
- Border styles and fill styles of your own belong to one document. There are no style libraries shared between documents.
- Named border and fill styles made by the real WordPerfect 6.2 could not be tested: creating a style did not work on the test machine.
- The boxes of the 6.2 interface were compared with the real WordPerfect 6.2 cell for cell; the lists there hold more styles (Button lines and others) than this program has.

## Built-in pictures

*From WordPerfect 6.*

WordPerfect 6 came with a collection of pictures. Those pictures belong to their maker and are not here. The program has a small set of simple pictures of its own instead. Your own **.WPG** files from WordPerfect 5.1 or 6 work as before: type their name at the Filename prompt.

| Interface | Keys |
|---|---|
| 5.1 | **Alt-F9**, **1**, **1**, **1** Filename, then **F5** at `Enter filename (F5 = Built-in pictures):`; or type the name, for example `star` |
| 6.2 | **Alt-F9**, **1**, **1**, **1** Filename, then **F5** (the button Built-in Pictures F5); or type the name |

1. Create a Figure box (**Alt-F9**, **1**, **1**) and choose **1 Filename**.
2. Press **F5**. The list `Built-in Pictures` appears. When the window is wide enough, the picture under the cursor is shown beside the list.
3. Move to a picture and press **Enter**. A letter goes to the next name that starts with it. **Esc** leaves the list without a picture.

You can also type the name at the prompt. A file of that name in the current directory comes first; when there is none, the built-in picture is taken.

| Names | Pictures |
|---|---|
| `ARROW-R`, `ARROW-L`, `ARROW-U`, `ARROW-D`, `ARROW-C` | Arrows to the right, to the left, up and down; a curved arrow |
| `STAR`, `BURST` | A star with five points, a burst |
| `CHECK`, `CROSS`, `CHECKBOX` | A check mark, a cross, a checked box |
| `HEART`, `SUN`, `MOON`, `CLOUD`, `BOLT` | A heart, the sun, the moon, a cloud, lightning |
| `PHONE`, `ENVELOPE`, `HOUSE`, `TREE`, `FLOWER` | A telephone handset, an envelope, a house, a tree, a flower |
| `POINTER`, `SMILE`, `BULB`, `WARNING`, `SPEECH` | A pointer, a smiling face, a light bulb, a warning sign, a speech bubble |
| `FRAME-1`, `FRAME-2`, `FRAME-3` | Frames: a thick and a thin line, corner squares, diamonds |
| `RULE-1`, `RULE-2` | Dividers with one and with three diamonds |
| `DIAMOND`, `DOT` | Bullets |

**In other programs and files:** a built-in picture is stored in the document as a WPG picture, like any other. It is saved in every format that keeps pictures, also in a 5.1 file.

**Limits:** with the extras hidden, the prompt is only `Enter filename:` and **F5** does nothing there in the 5.1 interface; typing the name still works. The pictures are plain drawings in the sixteen standard colours. There is no way to add your own pictures to the list: keep them as files.

## Older picture formats

These files are converted once, when you put them into a box, and kept in the document as a PNG picture. The file itself is not changed. The box keeps the name of the file.

| Format | What is read |
|---|---|
| **PCX** (PC Paintbrush) | Black and white, 4, 16 and 256 colours, 24-bit colour. |
| **TIFF** (.tif) | Black and white, grey, palette, RGB (also with transparency) and CMYK; uncompressed, PackBits, LZW, Deflate and the fax compressions CCITT Group 3 and Group 4; strips and tiles; files from PCs and from Macintosh. Of a file with several pages the first is taken. Not read: JPEG compression inside TIFF. |
| **TGA** (Truevision) | 8 to 32 bits, with or without run-length compression, with transparency. |
| **MacPaint** (.mac, .pnt) and **GEM IMG** (.img) | Black and white pictures (IMG also in greys). |
| **CGM** (binary) | Lines, polygons, rectangles, circles, ellipses, arcs and text, with their colours, line widths and fills. Hatch and pattern fills are drawn as outlines or solid. The first picture of the file is taken. CGM files in clear text or character encoding are not read. |
| **WMF** (Windows Metafile) | Lines, polygons, rectangles, ellipses, arcs, pies, text and bitmaps. Not read: EMF, the 32-bit format. An EMF file is refused with `ERROR: EMF pictures are not read -- save the drawing as WMF or PNG`, and the box stays as it was. |
| **HPGL** (.hpg, .plt) | Pen up and down, lines, circles, arcs, rectangles, pens 1 to 8 in colours, labels. Line types are drawn solid. |
| **DXF** (AutoCAD, text form) | Lines, circles, arcs, ellipses, polylines, solids and text. Blocks are not expanded; splines are drawn as straight pieces. |
| **EPS** (Encapsulated PostScript) | The preview picture that the file carries (TIFF, WMF or EPSI). The program cannot run PostScript, so the preview is also what is printed. A file without a preview becomes a grey frame with its name. |

Drawings (CGM, WMF, HPGL, DXF) are turned into a picture of dots, 1600 dots on the longer side. That is sharp at normal sizes; a drawing enlarged to a whole page shows soft edges. Text in drawings is set in the program's own fixed-width font.

MacPaint, GEM IMG, HPGL and DXF files have no mark inside by which they can be told, so they need their usual extension. So does a TGA file without the footer of version 2.

How far each reader was tested:

| Format | Tested with |
|---|---|
| PCX | Files written by another program (black and white, grey, 256 colours, 24-bit), compared dot for dot. 4 and 16 colours only with small files built by hand |
| TIFF | Files written by another program: every compression named above, strips and tiles, both byte orders (PC and Macintosh), black and white, grey, palette, RGB with and without transparency, compared dot for dot. CMYK only roughly (size and one colour) |
| TGA | Files written by another program (grey, palette, RGB, run-length, with transparency), compared dot for dot |
| WMF, EPS | A drawing written by LibreOffice (EPS with a TIFF preview): the shapes and their colours are checked at some points, not dot for dot. EPS with a WMF or EPSI preview only with files built by hand |
| CGM, HPGL, DXF, MacPaint, GEM IMG | Only small files built by hand from the published descriptions of the formats |

No file made by a DOS program of the time was tried.

Not read: Macintosh PICT, Lotus PIC graphs, Micrografx Designer, and the Presentations and WordPerfect Works formats.
