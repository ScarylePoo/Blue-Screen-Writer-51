# Merge and Sort

**Merge** fills a document (a form letter, envelope or label) with data from a list, for example addresses. **Sort** puts lines, paragraphs, table rows or address records into order and can pick out records that match a condition.

The program has **one merge with two faces**:

- **the 5.1 way**: a *primary file* and a *secondary file*, codes written `{FIELD}Name~`, two questions on the status line;
- **the 6.x way**: a *form file* and a *data file* (text or a table), codes written `FIELD(Name)`, the Run Merge box with its options.

Both are the same codes in the file and run in the same engine. A form may even hold both ways of writing. How the codes are *shown and typed* is set by the Work Like row **G** *Merge Codes Written as* (**Shift-F1**, **O**, **G** in both interfaces: **1** `5.1 {FIELD}1`, **2** `6.2 FIELD(1)`; see [Setup](Setup#o-work-like)). This row is independent of the interface: in the 6.2 interface the codes are still written `{FIELD}Name~` until you set row G to 6.2. The data can also come from an **Excel (.xlsx)** or **CSV** file.

The keys on this page are those of the 5.1 interface. Where the 6.2 interface differs, its keys are given as *6.2 interface: …*; the complete list is in [The 6.2 Interface](The-6.2-Interface).

| Keys | 5.1 interface | 6.2 interface |
|---|---|---|
| **Ctrl-F9** | `R Run Merge; 1 Merge; 2 Sort; 3 Convert Old Merge Codes: 0` | The Merge/Sort box: **1** Merge (the Run Merge box), **2** Sort, **C** Convert Old Merge Codes |
| **Shift-F9** | `1 Field; 2 End Record; 3 Input; 4 Page Off; 5 Next Record; 6 More; 7 Field Names; 8 Data Table; 9 Display of Codes: 0` | The Merge Codes box of the document's kind |
| **F9** | Inserts `{END FIELD}` | The same (shown as `ENDFIELD` when codes are written the 6.x way) |

In the 5.1 interface **R** on the Ctrl-F9 line and **7**, **8**, **9** on the Shift-F9 line come from 6.x. They are not shown when the extras are hidden (**Shift-F1**, **2**, **X**): the lines then read `1 Merge; 2 Sort; 3 Convert Old Merge Codes: 0` and `1 Field; 2 End Record; 3 Input; 4 Page Off; 5 Next Record; 6 More: 0`.

## The words of the two versions

| 5.1 | 6.x | What it is |
|---|---|---|
| Primary file | Form file | The letter with the merge codes |
| Secondary file | Data file | The list: one record per person, each with fields |
| `{FIELD}Name~` | `FIELD(Name)` | A field of the record |
| `{END FIELD}`, `{END RECORD}` | `ENDFIELD`, `ENDRECORD` | The end of a field, of a record |
| `{FIELD NAMES}Name~City~~` | `FIELDNAMES(Name;City)` | The names of the fields |
| `{INPUT}message~` | `KEYBOARD(message)` | A stop for typing |
| `{NEST PRIMARY}file~` | `NESTFORM(file)` | Another form inside this one |

## Data files

A data file can be:

1. **A text data file.** Each field ends with an End Field code (press **F9**), each record with an End Record code. For example, written the 5.1 way:

```
Mr John Smith{END FIELD}
12 High Street{END FIELD}
London{END FIELD}
{END RECORD}
==================== (page break)
Ms Anna Brown{END FIELD}
...
```

   Fields are referred to by number (1, 2, 3…). A first record with the **field names** lets you write `{FIELD}City~` instead of `{FIELD}3~`. To make it, press **Shift-F9**, **7** Field Names (6.2 interface: **Shift-F9**, **2** Data [Text], **3** Field Names; once the document is known as a text data file, **Shift-F9**, **3**). The box **Field Names** opens: type each name and press **Enter**, then press **Enter** once more. The record of names is put at the top of the file. Do the same again to change the names: **Up** and **Down** choose a name, **Del** removes it, a name you type goes before the chosen one. **Esc** (Cancel) leaves the box without a change.

2. **A data table** (from WordPerfect 6): a table whose first row holds the field names. Each further row is a record. Press **Shift-F9**, **8** Data Table (6.2 interface: **Shift-F9**, **3** Data [Table], **1** Create a Table with Field Names), type the names in the same **Field Names** box as above, and a table with one column per field appears. Fill it like any table. An empty row is not a record. In the 6.2 interface the same box also adds and deletes rows and columns (see the table below).

3. **A CSV or tab-separated text file**, or an **Excel workbook (.xlsx)**. The first row holds the field names, each further row is a record.

A data table can have up to 25 field names (columns).

## Form files

1. Start a new document and type the letter.
2. Where a field should go, press **Shift-F9**, **1** Field, type the field number or name and press **Enter**.
3. Save the form.

The same form, written both ways:

```
{DATE}                              DATE

{FIELD}Name~                        FIELD(Name)
{FIELD}Street?~                     IFNOTBLANK(Street)FIELD(Street)
{FIELD}City~                        ENDIFFIELD(City)

Dear {FIELD}Name~,                  Dear FIELD(Name),
```

A `?` behind the field name (5.1) leaves out the line when the field is empty.

## Shift-F9 in the 5.1 interface

| Choice | Inserts |
|---|---|
| **1 Field** | `{FIELD}name~`: the contents of a field of the current record. |
| **2 End Record** | `{END RECORD}` and a page break: the end of a record in a data file. |
| **3 Input** | `{INPUT}message~`. The merge stops here and shows the message. Type the text and press **Enter**. |
| **4 Page Off** | `{PAGE OFF}`: no page break between the merged records (for lists). |
| **5 Next Record** | `{NEXT RECORD}`: moves on to the next record. |
| **6 More** | A list of **all** merge commands. Type the start of a name to jump there, or use the arrow keys. Press **Enter** to insert. You are asked for each parameter. |
| **7 Field Names** | The record of field names of a text data file (see above). |
| **8 Data Table** | A new data table with field names (see above). |
| **9 Display of Codes** | **1** Show Full Codes, **2** Show Codes as Icons, **3** Hide Codes. |

The list under **6 More** holds the commands of 5.1: ASSIGN, BELL, BREAK, CALL, CANCEL OFF, CANCEL ON, CASE, CASE CALL, CHAIN MACRO, CHAIN PRIMARY, CHAIN SECONDARY, CHAR, COMMENT, CTON, DATE, DOCUMENT, ELSE, END FIELD, END FOR, END IF, END RECORD, END WHILE, FIELD, FIELD NAMES, FOR, FOR EACH, GO, IF, IF BLANK, IF EXISTS, IF NOT BLANK, INPUT, KEYBOARD, LABEL, LEN, LOCAL, LOOK, MID, MRG CMND, NEST MACRO, NEST PRIMARY, NEST SECONDARY, NEXT, NEXT RECORD, NTOC, ON CANCEL, ON ERROR, PAGE OFF, PAGE ON, PRINT, PROCESS, PROMPT, QUIT, RETURN, RETURN CANCEL, RETURN ERROR, REWRITE, STATUS PROMPT, STEP OFF, STEP ON, SUBST PRIMARY, SUBST SECONDARY, SYSTEM, TEXT, VARIABLE, WAIT, WHILE. Behind them stand the ones 6.x added (CAPS, SWITCH, STRPOS and so on), unless the extras are hidden.

When merge codes are written the 6.x way, the list is the list of 6.x, with a line that says what each command does.

## Shift-F9 in the 6.2 interface

The first time in a document, the box **Merge Codes** asks what the document is: **1** Form, **2** Data [Text], **3** Data [Table]. The answer is kept in the document (in the program's own Word files; a document that already has merge codes is known by them). From then on Shift-F9 opens the box of that kind:

| Form file | Text data file | Table data file |
|---|---|---|
| **1** Field | **1** End Field | **1** Create a Table with Field Names |
| **2** Keyboard | **2** End Record | **2** Add a Row (above) |
| **3** Page Off | **3** Field Names | **3** Add a Row (below) |
| **4** Comment | **4** Display of Merge Codes | **4** Delete a Row |
| **5** Variable | | **5** Add a Column (left) |
| **6** Display of Merge Codes | | **6** Add a Column (right) |
| | | **7** Delete a Column |
| | | **8** Display of Merge Codes |

The boxes are laid out as in 6.2. *Display of Merge Codes* stands open in its frame with the choice in force marked; its number gives the three choices their numbers (**1** Show Full Codes, **2** Show Codes as Icons, **3** Hide Codes). In a text data file **P** Print prints the records one below the other, without the page breaks between them.

In all three boxes **M** Merge Codes... (or **Shift-F9** again) opens the box **All Merge Codes**, and **T** Change File Type... brings back the first box; the choice there closes the boxes, and the next Shift-F9 opens the box of the new kind. Cancel in a box opened from Merge Codes goes back to it. While Display of Merge Codes is open, the numbers and letters of the other choices are not marked and do nothing, as in 6.2; **Esc** closes it.

A command with parameters opens the box **Parameter Entry**, which asks all of them at once (as in 6.2): **Tab** or **Down** goes to the next field, **Shift-Tab** or **Up** back, **Enter** goes to OK, and **Enter** there (or **F7** twice) puts the command in. At the buttons the fields have numbers, which open them again. A name in brackets, such as `[Step]`, may stay empty. Commands with a list (`CASEOF`, `FOREACH`) take it in one field, with `;` between its parts. **1** Field asks the field name or number this way (**F5** asks the name of a data file and lists its field names: the letters typed or the arrows choose one, **Enter** puts it in, **F4** asks another file), **2** Keyboard its prompt. Keyboard inserts the keyboard stop (`{INPUT}` or `KEYBOARD`, depending on Work Like row G).

## The merge commands of 6.x

Written the 6.x way, a command has its parameters in parentheses, with `;` between them:

| Command | What it does |
|---|---|
| `FIELD(field)` | The contents of a field. |
| `KEYBOARD([prompt])` | Stops so that text can be typed. |
| `DATE` | The date of the merge. |
| `IF(expr)` … `ELSE` … `ENDIF` | What follows only when the expression is true. |
| `IFBLANK(field)`, `IFNOTBLANK(field)` | Only when the field is empty, or filled. |
| `IFEXISTS(var)` | Only when the variable exists. |
| `ASSIGN(var;expr)`, `ASSIGNLOCAL(var;expr)`, `VARIABLE(var)` | Variables. |
| `FORNEXT(var;start;stop[;step])`, `FOREACH(var;a;b;…)` … `ENDFOR` | Loops. |
| `WHILE(expr)` … `ENDWHILE`, `BREAK`, `NEXT` | Loops. |
| `SWITCH(expr)` `CASEOF(a;b)` … `CONTINUE` `DEFAULT` … `ENDSWITCH` | One of several cases. |
| `LABEL(name)`, `GO(name)`, `CALL(name)`, `RETURN` | Jumps. |
| `NEXTRECORD` | On to the next record. |
| `PAGEOFF`, `PAGEON` | No page break between the records, or one again. |
| `NESTFORM(file)`, `NESTDATA(file)` | Another form or data file, then back. |
| `SUBSTFORM(file)`, `SUBSTDATA(file)` | Change to another form or data file. |
| `CHAINFORM(file)`, `CHAINDATA(file)` | Go on with another file at the end. |
| `DOCUMENT(file)` | Brings in a whole file. |
| `GETSTRING(var;prompt)`, `CHAR(var;prompt)` | Asks and keeps the answer in a variable. |
| `PROMPT(message)`, `STATUSPROMPT(message)` | Shows a message. |
| `CAPS(text)`, `FIRSTCAP(text)`, `TOUPPER(text)`, `TOLOWER(text)` | Capitals and small letters. |
| `STRLEN(text)`, `STRPOS(text;part)`, `SUBSTR(text;start;length)` | Length, position (0 = not found) and a piece of a text; counted from 1. |
| `NTOC(number)`, `CTON(character)` | Character and number. |
| `SYSTEM(name)` | `record`, `date`, `page`. |
| `INSERT(text)`, `COMMENT(text)` | Text into the result; a remark that is left out. |
| `CODES(…)` | Commands laid out with blanks, tabs and returns; only the commands count. |
| `MRGCMND(codes)` | Writes merge codes into the result unmerged. |
| `POSTNET(zip)` | The postal bar code of a 5, 9 or 11 digit ZIP code. |
| `PRINT` | Sends what is merged so far to the printer. |
| `QUIT` | Ends the merge; the rest of the form is still written, unmerged. |
| `STOP` | Ends the merge at once. |

Expressions compare with `=`, `!=`, `<`, `>`, `<=`, `>=`, calculate with `+ - * / %` (whole numbers), and join with `AND`, `OR`, `XOR` and `NOT` (or `&`, `|`, `!`). Text stands in quotation marks: `IF("FIELD(City)"="Paris")`.

**Limits of the 6.x merge language:**

- `POSTNET` writes the bars as the characters `|` and `.`, not as a printed bar code.
- These commands are accepted but do nothing: BEEP, CANCELOFF, CANCELON, STEPON, STEPOFF, ONCANCEL, ONERROR, WAIT, REWRITE, DISPLAYSTOP, PROCESSON, PROCESSOFF, LOOK, EMBEDMACRO, CHAINMACRO, NESTMACRO.
- Numbers in expressions are whole numbers.

An example of your own could look like this:

```
FIELD(Name)
IFNOTBLANK(Company)FIELD(Company)
ENDIFFIELD(City)

Dear FIRSTCAP(FIELD(First)),
SWITCH(FIELD(Plan))CASEOF(A;B)Your plan includes support.DEFAULTSupport is extra.ENDSWITCH
```

**Typing codes as text.** You can also type `FIELD(Name)` as plain text. The merge reads it as a code when the form contains `FIELD(` or the codes of a data file. **Ctrl-F9**, **3** (6.2 interface: **C**) Convert Old Merge Codes turns such text into real codes. A command name must be in capital letters.

## Display of merge codes

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Shift-F9**, **9** Display of Codes |
| 6.2 | **Shift-F9**, **6** Display of Merge Codes (in a text data file **4**, in a data table **8**) |

Merge codes can be shown in full, as a small marker (`♦`) or not at all: **1** Show Full Codes, **2** Show Codes as Icons, **3** Hide Codes. The Run Merge box has the same choice as **5**. It is one setting for editing and for the merged result.

**Limits:** WordPerfect 6.2 has one setting for editing and one for the merge; here it is one.

In Reveal Codes, merge commands always appear as **[Mrg:FIELD]** and so on.

## Running a merge the 5.1 way (Ctrl-F9, 1)

1. Press **Ctrl-F9**, **1** Merge.
2. Type the name of the primary file at `Primary file:` and press **Enter**. (Leave it empty to use the document on the screen.)
3. Type the name of the secondary file at `Secondary file:` and press **Enter**. (Leave it empty if the form needs no data.)

The result is one letter per record, separated by page breaks. With a primary file name it is inserted at the cursor; a form on the screen is replaced by the result (**Ctrl-Z** brings it back).

At an `{INPUT}` the merge stops and shows the message on the bottom line. Type the text and press **Enter**; **Esc** (Cancel) ends the merge there.

*6.2 interface: Ctrl-F9, 1 opens the Run Merge box instead.*

**Try it.** This small merge was run as written here:

1. In an empty document type `Ann`, press **F9**, type `Paris`, press **F9**, then **Shift-F9**, **2** End Record. Type `Bob`, **F9**, `Rome`, **F9**, **Shift-F9**, **2**. Save it as `data1.wpd` (**F10**, the name, **Enter**) and clear the screen (**F7**, **N**, **N**).
2. Type `Dear `, press **Shift-F9**, **1**, type `1`, **Enter**, type ` of `, press **Shift-F9**, **1**, type `2`, **Enter**, type `.`. Save it as `form1.wpd` and clear the screen.
3. Press **Ctrl-F9**, **1**, type `form1.wpd`, **Enter**, `data1.wpd`, **Enter**. (Give the folder too if the files are not in the current folder.)

The screen shows `Dear Ann of Paris.`, a page break, and `Dear Bob of Rome.`

## The Run Merge box

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Ctrl-F9**, **R** Run Merge |
| 6.2 | **Ctrl-F9**, **1** Merge, or **Tools**, **Merge...** |

The Run Merge box gathers every choice of a merge in one place: the files, where the result goes, which records are used, and envelopes.

1. Press **Ctrl-F9**, **R** (6.2 interface: **Ctrl-F9**, **1**).
2. Press **1** and type the form file, **2** and type the data file (each followed by **Enter**).
3. Change any other choice (see the table).
4. Press **M**, **Enter** or **F7** to merge. **Esc** (Cancel) leaves the box without merging.

| Choice | What it does |
|---|---|
| **1 Form File** | The form. Empty: the document on the screen. |
| **2 Data File** | The data file. Empty: none (a form you fill from the keyboard). |
| **3 Output** | **1** Current Document, **2** Unused Document, **3** Printer, **4** File (you are asked for the name). |
| **4 Repeat Merge for Each Data Record** | How many copies of each record. |
| **5 Display of Merge Codes** | Hide, show, or show as icons. |
| **6 Blank Fields in Data File** | **1** leave the empty line, **2** remove it. |
| **7 Page Break Between Merged Records** | Yes or No. |
| **8 Data Record Selection** | **1** All Records, **2** Mark Records to Include, **3** Specify Record Number Range, **4** Define Conditions. |
| **E Envelopes** | An envelope for each data record. |
| **A Default Settings** | All choices as they come; the two file names stay. |
| **M Merge** | Starts the merge. **Enter** and **F7** do the same. |

The box keeps its choices until you leave the program.

**6.2 interface.** The box is laid out as in 6.2: **1** to **5** in the box (the file names in fields, Output and Display of Merge Codes as drop-downs), **6** to **8** behind the button **Data File Options...** (**O**), where they are numbered **1** to **3**, and the button **Envelopes...** (**E**). **OK** or **F7** merges; **Enter** on an item changes that item. **Cancel** or **Esc** leaves the box and puts its choices back as they were.

**Output.** *Unused Document* puts the result into a document window that is empty, and switches to it. *Current Document* inserts it at the cursor; if the form is the document on the screen, the result takes its place. *File* writes a file in the format its name says (`.docx`, `.wpd`, `.rtf`…). *Printer* prints the result without showing it.

**Mark Records** shows the records by one field. **Up** and **Down** move; `*` or **Space** marks or unmarks; **1** changes the field shown, **2** marks, **3** unmarks, **4** marks all, **5** unmarks all. **Enter** accepts.

**Record Number Range.** From 0 means from the first record, To 0 means to the last.

**Define Conditions** has three columns for fields and four rows for conditions. **5**, **6** and **7** choose the field of a column (press again for the next field). **1** to **4** let you type into a row; **Tab** goes to the next column, **Enter** ends typing. A record is taken when it meets *every* filled cell of *one* row. **C** clears all, **F8** clears a column.

| You type | Records taken |
|---|---|
| `Smith` | The value is Smith (capitals do not matter) |
| `Smith;Jones` | Smith or Jones |
| `A*-D*` | Everything from A to D |
| `84057-84068` | The range; `84057-` and `-84068` are open at one end |
| `>=84057`, `<84057` | Greater or equal, less |
| `840?7`, `Lon*` | `?` is one character, `*` any number |
| `!Smith` | Everything but Smith |
| `"224-5643"` | The value as it stands |

Marks or a range and the conditions work together: a record must pass both.

**Envelopes.** Choose the size, type the return address (it is remembered) and press **F7**, then type the mailing address and press **F7**. In the mailing address, insert the fields with **Shift-F9**, **1** as in a form. The envelopes follow the merged letters, one page each, with the envelope paper size. Choose **No Envelopes** in the size line to take them away.

**Keyboard merge.** At a `KEYBOARD` (5.1: `{INPUT}`, `{KEYBOARD}`) command the merge stops and shows the message at the bottom of the screen. Type the text and press **Enter** or **F9**. **Shift-F9** offers **1** Stop (end here), **2** Quit (no more typing; the rest of the form is still written) and **3** Next Record (leave this record, start the form again with the next); in the 6.2 interface these stand in the box **Merge Running**. **Esc** (Cancel) stops the merge. A form with only KEYBOARD codes needs no data file.

**In other programs and files:** the choices of the box are not saved in a document. The result is an ordinary document (or a file of the format its name gives, with Output **4** File).

**Limits:**

- The box shows all its choices at once; WordPerfect 6.2 opens the data file options with a button. The numbers 1 to 8 are those of 6.2.
- The field list (F5) at the Field prompt is not there. Type the name.
- At a keyboard stop you type on the bottom line, not in the document.
- Merging from the Clipboard and the QuickList in the box are not there.

## Old merge codes

*6.2 interface: **Ctrl-F9**, **C** Convert Old Merge Codes.*

Primary and secondary files from WordPerfect 5.0 and 4.2 use codes like `^F1^` and `^E`. Open such a file and press **Ctrl-F9**, **3** Convert Old Merge Codes to turn them into merge commands. The status line says how many codes were converted; Ctrl-Z takes it back.

The same choice turns merge commands that stand in a document as plain typed text, such as `{FIELD}Name~` or `FIELD(Name)`, into real merge codes. When there is nothing to convert, the status line says `No old merge codes found`.

**Limits:** a `^F1^` that you type yourself with the caret key is ordinary text and is not converted; only the codes of an old file are.

## Envelopes and labels in a form

- **Envelopes:** besides the Envelopes choice of the Run Merge box, you can make a form with an *Envelope* paper size (Shift-F8, 2, 7) and the address fields.
- **Labels:** make a form with a *Labels* paper definition (also Shift-F8, 2, 7) and the address fields. Each record of the merged result is one page, and each page is printed on one label.

*6.2 interface: **Shift-F8**, **3** Page, **4** Paper Size or **5** Labels...*

Paper sizes and labels are described in [Formatting](Formatting).

## Merge files of other programs

- This program's own .docx files keep the merge codes and the kind of the file.
- A WordPerfect 5.1 file (.wp5) keeps the commands of 5.1. The commands only 6.x has are named as lost when you save.
- A WordPerfect 6 file (.wpd) keeps the commands of 6.x, written as 6.x writes them. Form and data files of the real WordPerfect 6 are read, text and table. `{CASE}`, `{CASE CALL}` and `{MID}` have no 6.x form and are named as lost. The kind of the file (form, data text or data table) is written and read, so WordPerfect 6 does not ask "Form or Data" for it. The paper size and the other initial format stand in the document's initial codes, as WordPerfect 6 keeps them: a form saved here merges there without a page break between the records when it has PAGEOFF.
- In Word, merge codes appear as plain text such as `{FIELD}Name~`. They work again when the file comes back.

## Sort (Ctrl-F9, 2)

*6.2 interface: **Ctrl-F9**, **2** Sort, or **Tools**, **Sort...***

### Starting a sort

- **To sort part of the document:** mark it as a Block (for example the list of names), then press **Ctrl-F9**.
- **To sort a whole document or file:** press **Ctrl-F9**, **2** (Sort). At `Input file to sort: (Screen)` press **Enter** for the document on the screen, or type a file name. At `Output file for sort: (Screen)` press **Enter** to put the result on the screen, or type a file name.

If the cursor is in a table when you press **Ctrl-F9** with Block on, the blocked rows of the table are sorted (the screen is headed *Sort Table*).

If the cursor is in parallel columns when you press **Ctrl-F9** (with Block on, or **2** Sort and the document on the screen), the rows of those columns are sorted (the screen is headed *Sort Parallel Columns*). Each row of columns is a record and each column a field: a key names the column, the line in it and the word. The rows of columns that follow each other directly are sorted together.

*6.2 interface: **Ctrl-F9**, **2** opens the box **Sort (Source and Destination)** in place of the two questions: **1** Document on Screen or **2** File for the source, **3** Document on Screen or **4** File for the destination, then **Enter**. The file names stand in fields; the buttons File List and QuickList of 6.2 are shown dim. With Block on, Ctrl-F9 goes straight to Sort, as in 5.1.*

### The Sort screen

The upper part of the screen shows your text; the lower part shows the sort settings:

- **Keys**: what to sort by (up to 9 keys). Each key has a type (**a** = alphanumeric, **n** = numeric) and a position: field, line and word (counted from the start; a negative number counts from the end, so word -1 is the last word, for example a surname). A line sort has no Line column; a table sort has Cell in place of Field.
- **Select**: an optional condition to pick out records.
- **Action**: Sort, Select Only, or Select and Sort.
- **Order**: Ascending or Descending.
- **Case**: whether *apple* comes before *Apple* (Lowercase First, the standard), after it (Uppercase First), or whether the case is ignored (the words keep the order they had).
- **Type**: what a record is: Line, Paragraph, Merge (records of a secondary merge file), Table (rows) or Parallel Columns (rows of columns).

The menu at the bottom:

```
1 Perform Action; 2 View; 3 Keys; 4 Select; 5 Action; 6 Order; 7 Type: 0
```

| Choice | What it does |
|---|---|
| **1 Perform Action** | Sorts (and/or selects) now. |
| **2 View** | Lets you scroll the text in the upper part; F7 returns. |
| **3 Keys** | Edit the keys: use the arrow keys to move, type **a** or **n** for the type and the numbers for field, line and word. Press **F7** when done. |
| **4 Select** | Type a selection statement (see below). Press **F7** when done. |
| **5 Action** | 1 Select and Sort, 2 Select Only. Works only after a selection statement has been typed under 4; without one the action is always Sort. |
| **6 Order** | 1 Ascending, 2 Descending; **3** Case (an extra): 1 Lowercase First, 2 Uppercase First, 3 Ignore Case. A case other than the first is shown under the order. |
| **7 Type** | 1 Merge, 2 Line, 3 Paragraph. (Not in a table sort or a sort of parallel columns: the type is Table or Parallel Columns.) |

Sorting can be undone with **Ctrl-Z**.

*6.2 interface: the settings stand in the box **Sort** under the text: **1** Record Type, **O** Order, **2** Sort Keys, **3** Select Records, **4** Select Without Sorting, **5** Case, and the buttons Perform Action, View, Close and Cancel. The keys side by side are in [The 6.2 Interface](The-6.2-Interface#sort-ctrl-f9-2).*

**Fields:** in a line sort, fields are separated by tabs; in a merge sort they are the {END FIELD} fields; in a table sort they are the cells; in a sort of parallel columns they are the columns.

**Merge data files.** A text data file is sorted with Type *Merge*, whichever way its codes are written; the record of field names stays first. A data table (a document made with **Shift-F9**, **8** Data Table, or said to be Data [Table] in the 6.2 interface) is sorted with **Ctrl-F9**, **2** wherever the cursor is: the rows are the records, and the row of field names stays first. The Select statement of Sort and the conditions of the Run Merge box are two different things: Sort changes the file, the Run Merge box only chooses what is merged.

**Alphabetical order** follows German and international rules: ä is sorted like a, ö like o, ü like u, ß like ss; accents are ignored; upper and lower case only decide between otherwise equal words (see Case above).

### Selecting records

A selection statement uses the keys as `key1`, `key2`… and compares them:

| Operator | Meaning |
|---|---|
| `=` `<>` `>` `<` `>=` `<=` | Equal, not equal, greater, less, greater or equal, less or equal |
| `*` | AND (both conditions) |
| `+` | OR (either condition) |
| `keyg` | Any word in the record (global) |

Examples:

- `key1=London`: only records whose key 1 is London;
- `key2>=1000 * key2<5000`: key 2 between 1000 and 4999;
- `keyg=urgent`: records that contain the word "urgent" anywhere.

Set **5 Action** to *Select Only* to keep the original order, or *Select and Sort* to sort the selected records as well. Records that do not match are removed from the result, so sort into a new output file (or use Ctrl-Z) if you need the original.
