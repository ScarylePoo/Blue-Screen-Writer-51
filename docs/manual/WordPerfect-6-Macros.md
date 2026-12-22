# WordPerfect 6 Macros

Blue Screen Writer 51 plays, records and edits two kinds of macros:

- **Keystroke macros**, as WordPerfect 5.1 made them: a macro is the keys you pressed, with the programming commands of 5.1 in braces (`{IF}`, `{CHAR}`…). They are described in [Macros and Keyboard Layouts](Macros-and-Keyboard-Layouts).
- **Command macros**, as WordPerfect 6.0, 6.1 and 6.2 for DOS made them: a macro is a text in a programming language. Every function of the program has a command (`MarginLeft(1.5")`, `TableCreate(3;4)`, `PosDocBottom`), and the language has variables, loops, procedures and dialog boxes of its own. This chapter is about them.

Both kinds are files with the extension `.WPM`, kept in the same folder, played with the same keys. The program looks into the file and plays it for what it is; you never have to say which kind a macro is.

*From WordPerfect 6.*

| Interface | Play | Record | Edit |
|---|---|---|---|
| 5.1 | **Alt-F10**, or **Alt-=**, **Tools**, **Macro**, **Execute** | **Ctrl-F10** (with Work Like row **M** set to *6.2 commands*) | **Home**, **Ctrl-F10**; or **Ctrl-F10**, the name, **2** Edit |
| 6.2 | **Alt-F10**, or **Tools**, **Macro**, **Play** | **Ctrl-F10**, or **Tools**, **Macro**, **Record** (same Work Like row) | the same keys as in 5.1, or **Tools**, **Macro**, **Edit** |

**The interfaces and your macros.** A command macro works identically in the 5.1 and in the 6.2 interface. A 5.1 keystroke macro that presses menu numbers depends on the interface it was recorded in, and one that presses Ctrl-letter keys depends on the Work Like row **C** Ctrl-Letter Keys ([Setup](Setup#o-work-like)).

## The two kinds side by side

| | Keystroke macro (5.1) | Command macro (6.x) |
|---|---|---|
| What it holds | The keys that were pressed | The text of a program |
| Recorded as | `{Format}17 2{Enter}{Enter}{Exit}` | `MarginLeft(2")` |
| Depends on the menus | Yes (see above) | No |
| Edited in | The macro editor of 5.1 | The ordinary editing screen, as text |
| Language | The commands of 5.1 in braces | Commands with parameters, expressions, procedures, dialogs |
| File | A 5.1 macro file | A WordPerfect 6 document that holds the text (WordPerfect 6.2 opens, compiles and plays it) |

A command macro does not press keys. `MarginLeft(2")` puts the margin code into the document directly, so it does the same in either interface, with any keyboard layout, whatever the menus look like.

## Playing

Exactly like a keystroke macro: **Alt-F10**, the name at `Macro:` (in the 6.2 interface in the box **Macro**), **Enter**; or **Alt** and a letter for `ALTx.WPM`.

Macros made in WordPerfect 6.0, 6.1 or 6.2 for DOS are played from their own files; put them into the macro folder. Three things to know:

- A macro that names another file (`USE("LIBRARY.WPM")`, `NEST("OTHER")`, `CHAIN("NEXT")`) needs that file in the macro folder as well.
- Macros that exist only in compiled form have no text. The program reads them from the compiled form (every instruction WordPerfect 6.2 writes there, `FOREACH` and `ONCANCEL CALL` included) and plays them: a command it does not have stops the macro with a message that names it, with the line of the original text, which the compiled form remembers. A file used with `USE` may be of this kind too. Such a macro cannot be edited. The coaches of WordPerfect 6.2 (`WPCH….WPM`) are of this kind; the program has [coaches of its own](Help-How-Do-I-and-Coaches).
- A file of plain text with the extension `.WPM` is played as a command macro too. You can write a macro in any text editor.

**Esc** (Cancel) stops a running macro, also one that runs in an endless loop. A macro may take the key for itself (`ONCANCEL`), or switch it off (`CANCEL(Off!)`).

When a macro stops with an error, the status line names the macro, the line and the reason (for a command that cannot be carried out, its name):

```
ERROR: Macro LETTER, line 12: Variable not assigned a value: NAME -- Type(Name)
```

A command of WordPerfect 6.2 for which this program has no function stops the macro with `Macro command … is not available` (the lists are at the end of this chapter). A macro can go on regardless: `ERROR(Off!)` ignores errors, `ONERROR(Label)` handles them.

## Recording

Which kind **Ctrl-F10** records is the Work Like row **M** *Macros Recorded as*: **Shift-F1**, **O**, **M** (in both interfaces), then **1** `5.1 keystrokes` or **2** `6.2 commands` (the setting is the same in both interfaces; see [Setup](Setup#o-work-like)). The preset **2** Everything like WordPerfect 6.2 chooses commands. The setting line is `like_macros=62`.

With *6.2 commands*:

1. Press **Ctrl-F10**, type a name at `Define macro:` and a description at `Description:`. `Macro Def` blinks.
2. Do what the macro is to do.
3. Press **Ctrl-F10** again. The status line says, for example, `SIG.WPM recorded`.

An example. Typing `Hello`, **Enter**, **F6** `bold` **F6**, and setting the left margin to 1.5" in **Shift-F8**, **1**, **7**, then **Home**, **Home**, **Up**, records:

```
// A signature
DISPLAY(Off!)
Type("Hello")
HardReturn
AttributeAppearanceOn(Bold!)
Type("bold")
AttributeAppearanceOff(Bold!)
MarginLeft(1.5") MarginRight(1")
PosDocTop
```

The first line is the description.

What is written down is not the keys but what they did:

- Typing becomes `Type("…")`; Enter, Tab, Indent, Center and the like become `HardReturn`, `Tab`, `Indent`, `Center`.
- Cursor keys become position commands: `PosCharNext`, `PosWordPrevious`, `PosLineEnd`, `PosDocTop`…
- Block, Bold, Underline, deleting: `BlockOn(CharMode!)`, `AttributeAppearanceOn(Bold!)`, `DeleteWord`…
- A menu: when you leave it, the codes it put into the document become their commands. Choosing Italic in the Font menu gives `AttributeAppearanceOn(Italics!)`, setting margins in the Format menu gives `MarginLeft(…) MarginRight(…)`, whichever way through the menus you took and in whichever interface.
- Saving under a name becomes `FileSave("…")`, a search `SearchString("…") SearchNext`.

An action for which no command can be written (a setting changed in Setup, a menu that changed nothing in the document, the choices inside List Files) is left out; a comment line marks the place in the macro, and the message at the end says how many there were:

```
LETTER.WPM recorded; 2 action(s) have no macro command and were left out
```

Open the macro in the editor to see what was recorded and to add what is missing.

## Editing

**Ctrl-F10**, the name of an existing macro, **2** Edit opens it (the prompt is `SIG.WPM is Already Defined.  1 Replace; 2 Edit; 3 Description: 0`; in the 6.2 interface a box with the same numbers): a keystroke macro in the 5.1 macro editor, a command macro as text on the editing screen. **Home, Ctrl-F10** and a new name starts an empty macro of the kind chosen in *Macros Recorded as*.

The text of a command macro is edited like a document: all editing keys work, Block, Move, Search and Replace. The status line begins `Macro: Press Exit when done; Ctrl-PgUp lists the commands`.

- **Ctrl-PgUp** shows the list of all commands and system variables of the language (1,857 entries). Type the first letters to narrow the list; **Enter** puts the command into the text with the names of its parameters, for example `TableCreate(Columns;Rows)`: replace the names with your values. In the list a parameter that may be left out stands in brackets, as in `FileSave(Filename;[File Format])`.
- **F7** (Exit) checks the macro (WordPerfect calls this compiling) and saves it. If something is wrong, a box lists the mistakes with their line numbers:

```
Line 14: IF without ENDIF
Line 22: PageNumbr is not a macro command
```

  The box is called **Macro Compiler: Errors**. **1 Edit** returns to the text with the cursor on the first of these lines; **2 Save as it is** keeps the text although it cannot be played yet; **3 Do not save** gives the changes up.

### Converting a keystroke macro

**Ctrl-F10**, the name of a keystroke macro, **4** Convert to commands (this choice is offered only for a keystroke macro) turns a 5.1 macro into a command macro and opens the result in the editor. The 5.1 macro is kept beside it as `NAME.W51`.

The conversion plays the macro once, on an empty document that you do not see, and writes down what it did, the same way recording does. So the result is right for macros that type, move, block and format. It is refused for a macro that waits for you (`{PAUSE}`, `{CHAR}`, `{TEXT}`), and for one that uses keys that work outside the document (Save, Exit, List, Print, Shell, Text In/Out, Merge/Sort, Setup, Spell, Macro). A macro with programming commands of 5.1 is converted to what one run of it did; its loops and conditions are not carried over. Those macros keep working as they are: there is no need to convert a 5.1 macro to play it.

## The language in brief

A macro is a series of commands, separated by spaces or line ends. Upper and lower case do not matter. `//` starts a comment that runs to the end of the line.

```
// Sign a letter
PosDocBottom
HardReturn HardReturn
Type("Yours sincerely,")
HardReturn HardReturn HardReturn
Type(Name)
```

### Commands and parameters

Parameters stand in parentheses, separated by semicolons; a parameter that is left out leaves its place empty: `GETSTRING(Name;;"Your name")`. A command without parameters is written without parentheses.

A parameter is one of:

| Kind | Written | Example |
|---|---|---|
| Text | In quotation marks; `""` inside stands for one quotation mark | `Type("He said ""no"".")` |
| Number | Digits | `TableCreate(3;4)` |
| Measurement | A number with a unit: `"` or `i` inches, `c` centimetres, `m` millimetres, `p` points, `w` 1200ths of an inch | `MarginLeft(2.5c)` |
| Choice | A word ending in `!` | `Justification(Full!)`, `AttributeAppearanceOn(Bold!)` |
| Variable | A name | `Type(Name)` |

A number without a unit where a measurement is expected counts in inches; `DEFAULTUNITS(Centimeters!)` changes that for the rest of the macro. Every choice has a number as well, and the number may be written instead.

### Variables and expressions

```
Count := 3                     // or: Count = 3, or: ASSIGN(Count;3)
Name := "Ann" + " " + "Lee"
Wide := 8.5" - 2 * 1"
```

A variable holds text, a number or a measurement. `+` joins texts, and adds when both sides are numbers. Operators, from the one that binds most to the one that binds least:

| | |
|---|---|
| 1 | `( )`, `-` and `+` before a value, `~` (bitwise not), `NOT` |
| 2 | `*`, `/`, `%` or `MOD`, `DIV` (whole-number division) |
| 3 | `+`, `-` |
| 4 | `<<`, `>>` |
| 5 | `<`, `<=`, `>`, `>=`, `<>`, `=` |
| 6 | `&`, `\|`, `^` (bitwise and, or, exclusive or) |
| 7 | `AND`, `XOR` |
| 8 | `OR` |

`NOT` binds like a sign: `NOT x=1` means `(NOT x)=1`; write `NOT (x=1)`. Texts are compared with regard to upper and lower case. A comparison gives 1 for true and 0 for false.

Numbers show with up to eight decimals (`1/3` is `0.33333333`), measurements in inches (`12p` is `0.167"`). Multiplying or dividing a measurement gives a plain number of inches.

**Arrays.** `Day := {"Mon";"Tue";"Wed"}` makes `Day[1]`, `Day[2]`, `Day[3]`, and `Day[0]` holds the count. Elements can be set one by one (`Day[4] := "Thu"`), and an array may have two dimensions (`Cell[2,3]`). A plain variable and an array of the same name are two different things.

**Where a variable lives.** A variable belongs to the macro, or to the PROCEDURE or FUNCTION, that first assigns it; a procedure does not see the variables of the main part. `GLOBAL(a;b)` makes variables common to the macro and all its procedures and nested macros. `PERSIST(a)` keeps them until you leave the program, for other macros to use. `LOCAL(a)` keeps a name private. `EXISTS(a)` tells where a variable is (0 nowhere, 1 local, 2 global, 3 persistent), `DISCARD(a)` removes it. Using a variable that has no value is an error, unless `VARERRCHK(Off!)`.

**System variables** begin with a question mark and tell about the program and the document: `?Page`, `?Line`, `?Name`, `?Path`, `?BlockActive`, `?BlockedText`, `?LeftChar`, `?RightChar`, `?MarginLeft`… They can only be read.

**Functions for text and numbers:** `STRLEN(text)`, `SUBSTR(text;start;count)` (a negative start counts from the end; a count of -1 means the rest), `STRPOS(text;part)`, `TOUPPER`, `TOLOWER`, `NUMSTR(number;decimals)`, `STRNUM(text)`, `STRUNIT(text)`, `UNITSTR(measurement;unit)`, `INTEGER`, `FRACTION`, `CTON(character)`, `NTOC(number)`, `INDIRECT("name")` (the variable whose name is put together from text). As measured in 6.2, a name that starts with a digit is one of the `VAR` variables: `INDIRECT(9)` and `INDIRECT("9")` are both `VAR9`, `INDIRECT("01")` is `VAR01`; a whole negative number counts back from 65536 (`INDIRECT(-2)` is `VAR65534`), while the text `"-1"` names a variable `-1`; a fraction gives a name such as `VAR2.5`, which can be read (and is then not assigned) but not assigned to (`Variable name expected`).

### Conditions and loops

```
IF(?BlockActive)
  AttributeAppearanceOn(Bold!)
ELSE
  Type("Nothing is blocked")
ENDIF

WHILE(Count > 0)  Type("*")  Count := Count - 1  ENDWHILE

REPEAT  PosWordNext  UNTIL(?RightChar = "")

FORNEXT(i; 1; 10)         Type(i) HardReturn  ENDFOR     // optional 4th parameter: the step
FOR(i; 1; i < 100; i * 2) Type(i) HardReturn  ENDFOR
FOREACH(d; {"Mon";"Tue"}) Type(d) Tab         ENDFOR

SWITCH(Answer)
  CASEOF "y";"Y": Type("Yes")
  CASEOF "n";"N": Type("No")
  DEFAULT:        Type("?")
ENDSWITCH
```

`BREAK` leaves a loop (or a SWITCH), `NEXT` goes on with its next round. In a SWITCH only the matching case is done; `CONTINUE` at the end of a case goes on into the next one.

### Labels, procedures, functions

```
CALL(Heading)                 // do the part at the label, come back at RETURN
GO(Finish)                    // jump there
...
LABEL(Heading)
  Center  Type(Title)  HardReturn
RETURN

LABEL(Finish)
```

```
Stars(5)
Type(Twice(21))
QUIT

PROCEDURE Stars(n)
  LOCAL(i)
  FORNEXT(i;1;n) Type("*") ENDFOR
ENDPROC

FUNCTION Twice(x)
  RETURN(x * 2)
ENDFUNC
```

A PROCEDURE is called like a command, a FUNCTION is used inside an expression and gives a value back with `RETURN(value)`. A parameter written `&Name` hands changes back to the caller; `Name[]` hands a whole array over. `USE("LIBRARY.WPM")` makes the procedures and functions of another macro file available. `QUIT` ends the macro and all macros that called it; `RETURN` outside a subroutine ends the macro alone. As in 6.2, the main part of a macro ends where its first PROCEDURE or FUNCTION begins. Calling a name that is neither a command nor a procedure of the macro stops it with `PROCEDURE/FUNCTION label not found: Name`; `ONERROR` does not catch that.

`NEST("NAME")` plays another macro (of either kind) and comes back; `CHAIN("NAME")` plays it when this one has ended.

### When something goes wrong

Three things can interrupt a macro: **Cancel** (the user pressed Esc), an **error**, and **not found** (a search failed). For each there is a pair of commands:

```
ONCANCEL(Label)     CANCEL(Off!)      // go there  /  ignore it
ONERROR(Label)      ERROR(Off!)
ONNOTFOUND(Label)   NOTFOUND(Off!)
```

`ONERROR CALL(Label)` does the part at the label and continues after the command that failed. `ONERROR()` with nothing between the parentheses takes the handler away again (likewise `ONCANCEL()` and `ONNOTFOUND()`). Without a handler a Cancel or a failed search ends the macro quietly, an error ends it with the message. `ASSERT(CancelCondition!)` (or `ErrorCondition!`, `NotFoundCondition!`) raises one on purpose.

### Talking to the user

| Command | What it does |
|---|---|
| `PROMPT("text")` | A message on the status line until the next key |
| `STATUSPROMPT("text")` | A message that stays; `STATUSPROMPT("")` removes it |
| `PAUSE` | Lets the user work in the document until **Enter**; `PAUSEKEY(EndFieldKey)` until that key; `PAUSESET(key)` changes the key of PAUSE |
| `INPUT("text")` | PROMPT and PAUSE in one |
| `CHAR(Var;"text")` | Waits for one key; its number goes to the variable (`NTOC` gives the character) |
| `LOOK(Var)` | Takes a key if one was pressed meanwhile, else 0; does not wait |
| `SHOWTEXT("text")` | Writes text on the screen at the place set before; without a place, on the bottom line. `SHOWTEXT("-";40)` writes it 40 times |
| `SHOWPOSITION(column;row;"text")` | Sets the place for the next text (0;0 is the top left corner of the window, menu bar included) and writes the text if one is given. A negative number counts from the right or the bottom: `SHOWPOSITION(0;-1)` is the bottom (status) line, as in 6.2; a place beyond the screen is its last column or line. A text that reaches the right edge goes on at the start of the next line |
| `SHOWCODE(ClrScreen!)` | Clears the screen. Other codes: `ClrLine!`, `PosHome!`, `PosNextLine!`, `PosBegLine!`, `PosLeft!`, `PosRight!`, `PosUp!`, `PosDown!`, `AttrNormal!`, `AttrMnemonic!`, `ReverseOn!`, `ReverseOff!`, `SaveScreen!`, `RestoreScreen!`. At the edges the moves do what 6.2 does: `PosLeft!` at the start of a line goes to the end of the line above (at the top left corner it stays), `PosRight!` at the end of a line to the start of the next, `PosUp!` on the top line to the start of the bottom line, and `PosDown!`, `PosRight!` or `PosNextLine!` beyond the bottom line move the whole screen up one line. |
| `SHOWATTRON(Bold!)`, `SHOWATTROFF(Bold!)` | The next texts are bold (or `Underline!`, `Italics!` and the other attributes) |
| `GETSTRING(Var;"prompt";"title";length)` | A box that asks for text |
| `GETNUMBER(Var;"prompt";"title")` | … for a whole number |
| `GETUNITS(Var;"prompt";"title")` | … for a measurement |
| `MENULIST(Var;{"~Letter";"~Memo"};"title")` | A menu; the number of the choice goes to the variable. `~` marks the letter that chooses |
| `WAIT(tenths)` | Waits; `SPEED(hundredths)` slows every command down |
| `BEEP` | Accepted; makes no sound here |

With the SHOW commands a macro paints a screen of its own, for example a menu: `SHOWCODE(ClrScreen!)` hides the document, `SHOWPOSITION` and `SHOWTEXT` write the lines, `CHAR` waits for the key. What was painted disappears when the macro ends, at `SHOWCODE(RestoreScreen!)` and at `DisplayRewrite`. Menus and boxes of the program appear above it. Without `ClrScreen!` the document and the menu bar stay visible around what is painted, as in 6.2. (Note: `SHOWATTRON(ReverseOff!)` is the same as `SHOWATTRON(Bold!)` in 6.2, because the two names have the same number; this program does the same.)

A hard return inside a text in quotation marks is not part of the text, as in 6.2: when a long `SHOWTEXT("…")` or `Type("…")` wraps onto the next line of the macro document and has a hard return there, the text is still one piece. (In a macro kept as a plain text file a line break inside quotation marks stays in the text.)

`NTOC` makes a character of every key number, also of keys that are not characters (Enter is -8182), so that `NTOC(key)=NTOC(-8182)` can be asked. A text may stand between typographic quotation marks (`“text”`) as well as between straight ones; one that starts with a typographic mark ends at the next typographic mark, so it may hold straight ones (`Type(“5" disk”)`); only when no typographic mark follows anywhere after it does a straight one end it (`Type(“2")`, as typing with smart quotes and regular quotes after numbers makes it). The macro editor itself always types straight quotation marks, whatever QuickCorrect is set to, and makes no QuickCorrect replacements. A text that starts with a straight mark and ends with a typographic one is an error; the list of errors then begins with *Curly quote: type a straight "* (also for a text pasted from a web page or a mail). A macro that `NEST` cannot find ends the macro with an error; `ONERROR` does not take it.

Cancel in one of the boxes is a Cancel for the macro.

A macro that ends between `SpecificSearchStringBegin` (or the Replace and Delete ones) and `SpecificStringEnd`, because it forgot the end, stopped on an error or was cancelled, leaves you in the document you were in; the codes it had put in are dropped.

**Dialog boxes of your own:**

```
Draft := 1   Copies := 2
DLGCREATE(Result;"Print Options")
  DLGCONTROL(CtrlLabel!;;"How shall it be printed?")
  DLGCONTROL(CtrlCheckbox!;Draft;"~Draft quality")
  DLGCONTROL(CtrlNumber!;Copies;"~Copies")
  DLGCONTROL(CtrlText!;Note;"~Note";;;;20)
DLGEND
IF(Result = -1) QUIT ENDIF
```

`DLGEND` shows the box and waits. The first variable tells how it was left: 0 for OK, -1 for Cancel, or the number of the control that closed it (controls count from 1 in the order they were made). The other variables give the controls their first values and take the results.

| Control | |
|---|---|
| `CtrlLabel!` | Text only |
| `CtrlOption!` | A numbered choice that closes the box |
| `CtrlPushbutton!` | A button that closes the box; with the style `StyOK!` or `StyCancel!` it counts as OK or Cancel |
| `CtrlCheckbox!` | On or off: 1 or 0 |
| `CtrlRadiobutton!` | One of several; radio buttons made one after the other form a group |
| `CtrlNumber!`, `CtrlMeasure!`, `CtrlText!`, `CtrlFilename!` | Entry fields |
| `CtrlList!`, `CtrlDropList!` | A list: the variable names an array of the entries; afterwards the plain variable of that name holds the number of the chosen one |

The parameters of DLGCONTROL are: kind; variable; title; style; column; row; width; height. Without column and row the controls stand below each other. Styles are added up: `StyNoNumber!+StyInitial!`. In the box, a control is chosen by its number or its marked letter; **Tab** and the arrow keys move; **F7** or **Enter** is OK, **Esc** is Cancel. A box made with `DlgInactive!` is not shown as a box: its text appears on the status line while the macro goes on.

**The program's own menus.** Every command whose name ends in `Dlg` (`FontDlg`, `PrintDlg`, `FormatDlg`…) opens the menu of this program for that function and waits until you have left it. After `DLGINPUT(On!)` the macro does not wait and can answer the menu itself with `Type`, `HardReturn` and key commands; such a macro depends on the menus again, like a keystroke macro. In the 6.2 interface the commands open the boxes of 6.2 as the menus do: `SpecialCodesDlg` the Special Codes box of Character Format, `EnvelopeDlg` the Envelope box, `BoxCreateDlg` and `BoxEditDlg` the box editor and the box to find a box of Graphics Boxes, `LineCreateDlg` the Create Graphics Line box and `LineEditDlg` the line nearest the cursor (with no line the macro ends with the error *Graphics line not found*).

## Commands for the program's functions

The language of WordPerfect 6.2 knows 1,489 commands. 1,392 of them are product commands (they work on the document or the program; the rest are programming commands), and there are 368 system variables, plus 12 that 6.2 knows without naming them in its manual (such as `?MouseX`, `?QuickFormatMode` and `?PathTemplatePersonal`). Help, **5** Macros shows the same totals.

| Product commands | Number |
|---|---|
| Carried out | 1151 |
| Accepted, change nothing (see below) | 114 |
| Stop the macro with `Macro command … is not available` | 127 |
| **All product commands of 6.2** | **1392** |
| System variables available | 224 of 380 |

**Accepted and change nothing.** A command is accepted without doing anything only when the rest of the macro works the same without it. These are: the sound card and the playing of sound clips (`SoundClipPlay`, `SoundSetMasterVolume`, `SoundStopPlay`…); DOS printer drivers, ports, cartridges, the print queue and colour printing of the driver (`PrinterAdd`, `PrinterSelectPrs`, `PrinterPause`, `PrintInkColor`…); the mouse driver, the text and graphics screen drivers and their colours, the ruler, the button bar style, Quick Table Lines, Reveal Codes details, Print Preview's own display (`GraphicsScreenSelect`, `DisplayGraphics`, `PrintPreviewInvert`…); font matching and graphics fonts; defaults of Setup this program keeps in the document only (`RedlineMethodSetup`, `BaselinePlacementSetup`, `ToAUnderlining`…); locations of files it does not keep apart (`LocationOfGraphicsFiles`, `LocationOfWritingTools`, the shared paths…); and ways of working this program has in one way only (`FastSave`, `FormatForDefaultPrinter`…). `PersonalInfoSelect` is accepted because the program keeps one set of personal information; `MergeDataFile` (the data file whose field names 6.2 offers while you type a form) because this program offers no such list and a merge names its data file itself.

**Accepted for one value.** These are accepted when they ask for the way this program works, and stop the macro otherwise: `ClipboardSetNumber(0)` (there is one clipboard), `DuplicateCodesAllow(No!)` (a format code put right behind the same code replaces it), `Hypertext(Active!)` (Enter on a link follows it). `AutoCodePlacement` sets Auto Code Placement of Setup, Work Like.

**What stops the macro**, by subject. These are functions the program does not have, or commands whose missing effect would leave the rest of the macro working on something that is not there:

- **Menus and boxes of what is not here:** the boxes of sound (`SoundAddDlg`, `SoundPlayDlg`, `SoundRecordDlg`, `SoundSetupDlg`, `SoundRecordingQualityDlg`, `SoundClipPlayNextDlg`, `SoundClipRecordDlg`), `GraphicsScreenOptionsDlg`, `GraphicsFontsPathsDlg`, `Fax`, and Print Preview's `PrintPreviewSetup`, `PrintPreviewButtonBarEdit`, `PrintPreviewButtonBarOptions`, `PrintPreviewHelpMenu` (what the macro types after them would land in the document).
- **Sound clips in the document:** `SoundClipCreate`, `SoundClipAddInstance`, `SoundClipDelete`, `SoundClipEditDescription`, `SoundClipSave`.
- **Outline Edit** (`OutlineEditKey`): the keys after it would not work on the outline. The `Outline…` commands that move, cut and copy families work without it.
- **Printing to a file** (`PrinterPortFilename`), the code page of a document (`ConvertCodePage`), selecting a labels file (`LabelsFileSelect`).
- **Sending a fax:** `FaxFile`, `FaxRasterize`, `FaxRasterizeCover`, and every step of a fax (`FaxBegin`, `FaxDestination`, `FaxParameters`, `FaxEnd`, `FaxScheduleBegin`, `FaxScheduleEnd`, `FaxStatusBegin`, `FaxStatusEnd`, `FaxDialOutSelect`, `FaxError`): a macro must not go on as if a fax had been sent.
- **Details of graphics boxes the program does not keep:** overlap, staying on the page, automatic position, line height, rotated text, caption styles, the image editor's dither, halftone, threshold, background and clipboard, the equation editor's fonts and settings, box styles made, named, saved or retrieved by macro, `BoxDlg`.
- **Borders, fills and lines:** separator lines of borders, WPG2 patterns, saving and retrieving border, fill and line styles as files, the segments of a line style, `GraphicsLineDlg`, `LineStyleEditDlg`.
- **Drop caps:** border, fill, kerning, descender and diacritic room, vertical adjustment.
- **Tables:** per-column cell margins, hard row and column breaks, `TableUndelete`; the number formats of floating cells; renaming a counter level.
- **Lists, Table of Authorities, outlines, notes:** the box type, style and page format of a list definition, combining and retrieving Table of Authorities sections, outline styles saved, retrieved, by level or numbers only, `OutlineRight`, `OutlineHideShowingBodyText`, the numbering method of line numbers.
- **Files:** label files made or described, templates made or described, a set of personal information deleted, printing the data file of a merge (`MergePrintText`), `SaveTempDoc`.
- **Menus of functions that are not here:** `PrintSetupDlg`, `DocSummarySelectDlg`.
- **Others:** `GoToMail`, `GetProfileData`, `CtrlNumPlus`.
- **System variables:** those about the mouse, printing, the shell and network, most fields of the document summary, and the settings named above. `?KeyAlt`, `?KeyCtrl` and `?KeyLeftShift` say which of these keys was held with the key pressed last (`?KeyRightShift` and the lock keys are 0). `?KeyPressed` is the number of the key pressed last as the keyboard in use has it (for a key the keyboard gives a macro, the number of that entry, which `PRESSKEY` plays), `?OriginalKey` its number without the keyboard.

The programming commands of the language (variables, loops, procedures, handlers, prompts, dialogs) are all there, with the differences listed below.

**Commands 6.2 knows besides those of its manual.** WordPerfect 6.2 accepts some command names its manual does not list, and its own macros and keyboards use a few of them. They are known here too:

| Command | Here |
|---|---|
| `SelectOn`, `SelectOff`, `SelectRectangle`, `SelectTabularColumn`, `SelectDelete` | Carried out (as `BlockOn`, `BlockOff`, `BlockRectangle`, `BlockTabularColumn`, `BlockDelete`) |
| `TemplateSelectionDlg`, `TabLeft` | Carried out (as `TemplateSelectionDialog`, `TabLft`) |
| `ReplaceAll`, `ReplaceCurrent`, `SearchWrap`, `SearchInSelection`, the `Match…` and `ReplaceWith…` options | Not available |
| `PasteSpecial`, `Append`, `TableCut`, `TableCutDlg`, `TableCopyDlg`, `TableCopyNoMode`, `LeaveTableBlockOn`, `PosSentenceNext`, `PosSentencePrevious` | Not available |
| `FaxDialOut…`, `DropCapContourWrap`, `QuickCorrectListDlg`, `PrintJobGraphicallySetup` | Not available |

## Differences from WordPerfect 6.2

**In other programs and files:** a command macro saved here is a WordPerfect 6 file with the text of the macro; WordPerfect 6.2 compiles it when it first plays it (see the first limit).

**Limits:**

- **Only the text of a macro is used.** WordPerfect 6.2 stores a compiled form inside the macro file next to the text; this program does not write it. A macro saved here is compiled by WordPerfect 6.2 when it is first played there. A macro that has only the compiled form is read from that form (see above).
- **Colours of macro messages.** `SHOWCOLOR` is accepted and changes nothing: what a macro paints uses the colours of your screen. `DISPLAY(Off!)` and `DISPLAY(On!)` are accepted: the screen is redrawn when the macro waits or ends.
- **`STEP`**, the debugger that goes through a macro command by command, is not here. The error message names the line.
- **Shell commands** (`SHELLMACRO`, `SHELLASSIGN`, `SHELLVARIABLE`) and `USERFUNCTION` do nothing.
- **Keyboards and button bars of 6.x.** A 6.x keyboard file (`.WPK`) can be selected in Shift-F1, 4 Keyboard Layout; its keys play the macros it holds, and Edit and Map work on it (see [For WordPerfect 6 Users](For-WordPerfect-6-Users#keyboards-of-62)). Button bar files (`.WPB`) are not used.
- **`ConvertCaseInitialCaps`** capitalises every word of the block.
- **`Type` and QuickCorrect.** As in 6.2, the quotes a macro types become smart quotes when QuickCorrect has them on (after a digit always a straight mark, as 6.2 types `5"` from a macro); words are not replaced as they would be when you type them.
- **`SingleSmartQuote` and `DoubleSmartQuote`** switch the two kinds of quotes separately, as in 6.2 (before version 2.0.12 either one switched both). A macro that is to switch all smart quotes off needs both commands.
- **Blocks and styles as in 6.2.** `BlockOn(ParagraphMode!)` selects the paragraph of the cursor; `HardReturn` inside a paragraph style ends the style, as Enter does. Codes a macro inserts with Auto Code Placement on go to the start of the paragraph or page in the order they were inserted.
- **The boxes of `GETSTRING`, `GETNUMBER`, `GETUNITS`, `MENULIST` and `DLGCREATE`** look as in 6.2: a blank line at the top, the entry field in a box of its own, controls one under the other with a blank line between, OK and Cancel at the bottom right. A control given a column and row stands there counted from the corner of the box, and the box is as large as its controls need; a label three or more rows high is a frame with its title in the top line round the controls in it; a drop-down list shows its choice with an arrow; from the tenth control on, a control shows a letter instead of its number.
- **The menu.** **Tools**, **Macro** has Play, Record and Control, as in 6.2, and also Stop and Edit. The boxes are called Macro and Define macro, not Play Macro and Record Macro.
- **Commands of functions that are not in this program** stop the macro with `Macro command … is not available`; see the lists above and [For WordPerfect 6 Users](For-WordPerfect-6-Users).
