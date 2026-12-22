# Spelling, Thesaurus and Languages

Blue Screen Writer 51 checks spelling in **German, English (US and UK), French, Italian, Spanish, Russian and Arabic**, and in **Hebrew** or any other language if you add a dictionary for it. It recognises the language of each paragraph by itself, underlines mistakes while you type, and offers a thesaurus and hyphenation for these languages. It can check grammar with the separate program LanguageTool. It also handles right-to-left text (Arabic, Hebrew) and Chinese, Japanese and Korean.

The keys on this page are those of the 5.1 interface. Where the 6.2 interface differs, its keys are given as *6.2 interface: …*; the complete list is in [The 6.2 Interface](The-6.2-Interface).

## Spell check as you type

Misspelled words get a **red wavy underline** on the screen while you type. The underline is never printed.

- Each paragraph is checked in **its own language**, detected automatically: a Russian sentence in a German letter, or an English paragraph in a French document, is checked correctly. A **[Lang:XX]** code (**Shift-F8**, **4** Other, **4** Language; *6.2 interface: **Shift-F8**, **7** Other, **7** Language*) overrides the detection.
- Words in **all capitals** (abbreviations such as ICAO, EU, OACI) are not marked.
- Chinese, Japanese and Korean words are never underlined (there is no spell checking for these languages).

To switch the underline off: **Shift-F1**, **3** Environment, **T** Typing Aids, **3** Spell Check As You Type, **N**. *6.2 interface: **Shift-F1**, **3** Environment, **Q** Typing Aids, **3**, **N**.*

## The Speller (Ctrl-F2)

Press **Ctrl-F2** (Spell). The bottom of the screen shows the language and the menu:

```
Language: English US  (7 Change Language; G Grammar; S Setup; E Edit Sup.)
Check: 1 Word; 2 Page; 3 Document; 4 New Sup. Dictionary; 5 Look Up; 6 Count: 0
```

| Choice | What it does |
|---|---|
| **1 Word** | Checks the word at the cursor, then moves to the next word. |
| **2 Page** | Checks the current page. |
| **3 Document** | Checks the whole document from the beginning. |
| **4 New Sup. Dictionary** | Uses another supplementary dictionary file (for the words you add) for this session. Type its name. |
| **5 Look Up** | Type a word or a pattern to see matching words. `?` stands for one letter, `*` for any number of letters (for example `beh*ve`). |
| **6 Count** | Counts the words in the document. (For more figures, see [Document Information](Document-Information).) |
| **7** | Change the language (see below). |
| **G** | Grammar check with LanguageTool (see [Grammar checking](#grammar-checking)). Not shown when the WordPerfect 6 extras are hidden (the line then reads `Language: English US  (7 Change Language)`). |
| **S** | Speller Setup (see below). An extra, like G. |
| **E** | Edit Supplemental Dictionary: the words of your dictionaries and of the document (see below). An extra, like G. |

**With a Block on**, Ctrl-F2 checks only the Block.

### The Speller in the 6.2 interface

In the 6.2 interface **Ctrl-F2** opens the box **Speller**. It is also **Alt-F1**, **1**, and on the menu bar: **Tools**, **Writing Tools**, **1** Speller. The box shows the language next to **N** (`N. Language...  English US`).

| Choice | 5.1 interface | 6.2 interface |
|---|---|---|
| Word, Page, Document | **Ctrl-F2**, **1** / **2** / **3** | **Ctrl-F2**, **1** / **2** / **3** |
| From Cursor (checks from the word at the cursor to the end) | — | **Ctrl-F2**, **4** |
| Look Up Word | **Ctrl-F2**, **5** | **Ctrl-F2**, **5** |
| Supplementary dictionary for this session (its file name) | **Ctrl-F2**, **4** | — |
| Edit Supplemental Dictionary | **Ctrl-F2**, **E** | **Ctrl-F2**, **6** |
| Speller Setup | **Ctrl-F2**, **S** | **Ctrl-F2**, **Shift-F1** (Setup... in the box) |
| Count Words | **Ctrl-F2**, **6** | **Ctrl-F2**, **C** |
| Language | **Ctrl-F2**, **7** | **Ctrl-F2**, **N** |
| Grammar | **Ctrl-F2**, **G** | **Ctrl-F2**, **G** |

When a word is not found, the 6.2 interface shows the box **Word Not Found**: the suggestions with their letters on the left, the choices on the right. Choices **1** to **6** are the same as in the 5.1 interface (below). Two are added: **7** Replace Word and **8** Select Dictionary (the language). **2** Skip in this Document puts the word into the document's own dictionary, so that it is skipped in later checks too (unless Disable Document Dictionary is set in Speller Setup). A double word and a word with irregular case get boxes of their own with the same numbers as in the 5.1 interface.

### When a word is not found

The word is highlighted, and a list of suggestions appears in the upper part of the screen, each with a letter (A, B, C…). If there are more, `Press Enter for more words` is shown.

- **Press the letter** of a suggestion to replace the word with it.

Or choose from the menu:

```
Not Found: 1 Skip Once; 2 Skip; 3 Add; 4 Edit; 5 Look Up; 6 Ignore Numbers: 0
```

| Choice | What it does |
|---|---|
| **1 Skip Once** | Leaves the word and goes on. It will be stopped at again later. |
| **2 Skip** | Leaves the word everywhere in this check. |
| **3 Add** | Adds the word to your supplementary dictionary, so it is never marked again. |
| **4 Edit** | Lets you correct the word yourself in the text. Press **F7** when done. |
| **5 Look Up** | Type a pattern to look up other spellings. |
| **6 Ignore Numbers** | From now on, words containing digits (such as A4 or 3D) are not checked. |

**Double words** ("the the"): `Double Word: 1 2 Skip; 3 Delete 2nd; 4 Edit; 5 Disable Double Word Checking`.

**Irregular case** ("THis", "tHE"): `Irregular Case: 1 2 Skip; 3 Replace; 4 Edit; 5 Disable Case Checking`. 3 Replace corrects the capitals.

When the check is finished, the number of words is shown: `Word count: …  Press any key to continue`.

**Esc** (Cancel) or **F7** stops the speller at any time.

### Choosing the speller language

Normally the speller switches language paragraph by paragraph, by itself. If you choose a language yourself, it uses that language for the whole check:

1. In the Speller, press **7**. *6.2 interface: **N** Language; the box Select Dictionary appears.*
2. The bottom line shows `Language: 1 DE; 2 US; 3 UK; 4 IT; 5 FR; 6 ES; 7 RU; 8 AR; 9 HE`. Languages you added follow with letters (`A NL; B PT`).
3. Press the number or letter.

The choice is remembered for next time (it becomes the default language when a paragraph's language cannot be detected). Before you have chosen one, the default is the language of your system if its dictionary is installed, else US English.

| Code | Language | Dictionary folder |
|---|---|---|
| DE | German | de_DE |
| US | English (US) | en_US |
| UK | English (UK) | en_GB |
| IT | Italian | it_IT |
| FR | French | fr_FR |
| ES | Spanish | es_ES |
| RU | Russian | ru_RU |
| AR | Arabic | ar |
| HE | Hebrew | he_IL (not included; see below) |

The old WordPerfect language codes are understood too (for example GE or DA for German, EN or AM for US English, GB or OZ for UK English, SP for Spanish).

### Your own words

Words you add with **3 Add** are kept in the settings folder, `%APPDATA%\Blue Screen Writer 51\sup_xx.txt` on Windows (xx = the language, for example `sup_de.txt`). It is a plain text file with one word per line; you can edit it with Notepad. For the settings folder on Linux and on a Mac see [Installation and Starting](Installation-and-Starting).

A supplemental dictionary holds three kinds of words, as in 6.2:

- a word to **skip**: it is accepted;
- a word with a **replacement**: when the Speller comes to the word, it puts the replacement in by itself (with *Prompt on Auto-Replace* set in Speller Setup it stops and offers the replacement as suggestion A instead);
- a word with **alternates**: the Speller stops at the word and offers the alternates first among the suggestions; the comment, if there is one, stands on the message line.

In the file each word is one line. A plain word is a word to skip, so the old word lists stay as they are. The two other kinds are written so:

```
teh -> the
color => colour | hue // the British spelling
```

`->` gives a replacement; `=>` gives alternates, separated by `|`, and `//` begins the comment. A line that begins with `#` is a note and is ignored.

### Edit Supplemental Dictionary

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Ctrl-F2**, **E** Edit Sup. (an extra) |
| 6.2 | **Ctrl-F2**, **6** Edit Supplemental Dictionary... |

Here you see and change the words of your supplemental dictionaries and of the document's own dictionary.

The screen lists first the dictionaries: the **Document Dictionary** (the words kept in the document itself) and the supplemental files of the language. **Enter** or **E** opens one; **C** Create New Sup adds a new file to the chain and opens it. The words are listed with their kind. **A** Add asks for the kind (1 Skip, 2 Replacement, 3 Alternates) and then for the word, the replacement or the alternates (separated by commas) and a comment; Enter or Tab goes to the next field, Enter in the last one keeps the entry. **E** Edit (or Enter, or a double click) changes the word chosen, **D** Delete (or Del) removes it, **N** Name Search goes to the first word that begins with the letters you type. **F7** (Close) keeps the changes. In the 5.1 interface the choices are numbered on the bottom line: for the list of dictionaries `1 Edit; 2 Create New Sup: 0`, for the words `1 Add; 2 Edit; 3 Delete; 4 Name Search: 0`, and **1** Add asks `Add: 1 Skip; 2 Replacement; 3 Alternates: 0`. In the 6.2 interface Add opens a box with **1** Word/Phrase to Skip, **2** Word/Phrase with Replacement, **3** Word/Phrase with Alternates.

**The document's own dictionary** is used before the supplemental files.

**In other programs and files:** the document's own dictionary is saved with the document in the program's own Word format (.docx) and in .bsw files. Other formats (Word for other programs, RTF, ODT, WordPerfect 5.1 and 6) do not keep it. The supplemental files are plain text in the settings folder.

### Speller Setup

*From WordPerfect 6.*

| Interface | Keys |
|---|---|
| 5.1 | **Ctrl-F2**, **S** Setup (an extra) |
| 6.2 | **Ctrl-F2**, **Shift-F1** (Setup... in the box **Speller**) |

Speller Setup decides which dictionaries are searched and what the Speller reports. The settings are kept with the other settings.

| Choice | What it does |
|---|---|
| **1** Chain Main Dictionaries | The main dictionary of a language is its Hunspell dictionary. Here you chain the dictionaries of other languages to it: a word that one of them knows is accepted too (for example German words in English text). Add (type the language code, for example DE), Delete, Move Up. |
| **2** Chain Supplemental Dictionaries | The supplemental files of the language, in the order they are searched. The first is the **general** one: **3 Add** of the Speller puts words there. Add a file, Delete one (the last one stays), Move Up (to the top makes a file the general one). |
| **3** Check for Numbers in Words | *No* skips words with digits (as 6 Ignore Numbers does for one check). |
| **4** Check for Double Words | *No*: "the the" is not reported. |
| **5** Check for Irregular Capitalization | *No*: "THis" is not reported. |
| **6** Prompt on Auto-Replace | *Yes*: a replacement from a supplemental dictionary is offered, not made. |
| **7** Disable Document Dictionary | *Yes*: the document's own dictionary is neither used nor added to. |

In both chain lists the choices are `1 Add; 2 Delete; 3 Move Up: 0` in the 5.1 interface and the buttons **Add**, **Delete**, **Move Up** in the 6.2 interface. The chains are those of the language the Speller is set to when you open Setup (the screen says, for example, `The chains are those of English US.`).

## Adding or replacing dictionaries

The dictionaries are **Hunspell** dictionaries, the same as in LibreOffice and Firefox. Each language needs two files, `xx_YY.aff` and `xx_YY.dic`.

The program looks for them, in this order:

1. in the `dict` folder next to `bsw51.exe`: `dict\xx_YY\xx_YY.aff` and `.dic` (or directly `dict\xx_YY.aff` and `.dic`);
2. in the `dict` folder of the settings folder (on Windows `%APPDATA%\Blue Screen Writer 51\dict`) in the same arrangement.

**To add Hebrew:** get a Hebrew Hunspell dictionary (for example from the LibreOffice dictionaries), and put `he_IL.aff` and `he_IL.dic` into a new folder `dict\he_IL`. Then choose language 9 (HE) in the speller, or let detection find Hebrew paragraphs.

**To add any other language** (Catalan, Dutch, Portuguese, Polish …): get its Hunspell dictionary (for example from the LibreOffice dictionaries) and put the two files into a folder of the same name, for example `dict\ca_ES\ca_ES.aff` and `ca_ES.dic`. At the next start the language is in the speller's list (**Ctrl-F2**, **7** Change Language; *6.2 interface: **Ctrl-F2**, **N***) after the built-in ones, with a letter as its key: `… 9 HE; A CA; B NL`. Its two-letter code is the language's (CA for `ca_ES`); if that code is already in use, the country's (BR for `pt_BR` when PT exists; CA for `fr_CA`, AU for `en_AU`); if that is in use too, the first letters of both (FC for `fr_CA` when Catalan has CA). So further kinds of French or English are added in the same way and stand in the list as languages of their own. A newer dictionary for a built-in language replaces the built-in one when its files have the built-in name (`fr_FR`, `en_US`, `en_GB` …); the code stays the same. An added language is not detected automatically: choose it in the speller, or mark the text with a Language code (**Shift-F8**, **4** Other, **4** Language) using its code. A thesaurus is used if a file `th_ca_ES_v2.dat` is in the `thes` folder.

**To use a different dictionary** for one of the languages above (for example Swiss German or Austrian rules), replace the files in its folder, keeping the folder and file names listed in the table.

## Thesaurus (Alt-F1)

1. Put the cursor on a word.
2. Press **Alt-F1**.

The thesaurus shows the word's meanings with synonyms (and antonyms where available) in columns, each word with a letter. The bottom line shows:

```
1 Replace Word; 2 View Doc; 3 Look Up Word; 4 Clear Column; 5 History: 0
```

(**5 History** is an extra of this program; with the extras hidden the line ends at 4 Clear Column, as in 5.1.) **0**, the **Space bar**, **Enter**, **F7** or **Esc** leave the thesaurus.

When the cursor is on no word, or the word is not found, the bottom line asks for one: `Word:`. **Enter** or the **Space bar** without a word brings the line of choices, and pressed once more they go back to the document, as in 5.1.

| Choice | What it does |
|---|---|
| **1 Replace Word** | Then press the letter of a word to put it into the document in place of the word at the cursor. |
| **2 View Doc** | Lets you look at the document (move with the arrow keys); F7 returns to the thesaurus. |
| **3 Look Up Word** | Type another word to look up. |
| **4 Clear Column** | Removes a column of results. If it was the only column, **3** looks up a new word (6.2 interface: you are asked for it at once). |
| **5 History** | The list of all words looked up since the program was started, each with a letter. Press the letter (or Up/Down and Enter) to look that word up again; F7 returns without one. |
| a letter | Looks up the words for that entry (a new column appears). |
| **Left/Right arrow** | Move between columns. |
| **Up/Down**, **Page Up/Down** | Scroll a long column. |

**F7**, **Esc**, **Enter** or **0** leave the thesaurus.

*6.2 interface:* **Alt-F1** opens the box **Writing Tools** (1 Speller, 2 Thesaurus, 3 Grammar, 4 Document Information, 5 Disable Speller/Grammar, 6 QuickCorrect); **2** opens the thesaurus. **Tools**, **Writing Tools** on the menu bar opens the same box. The thesaurus is the box **Thesaurus** under the text, as in 6.2: three columns with the headword on top of each, the field **Word**, and the buttons **Replace**, **View**, **Look Up**, **History...**, **Clear Column** and **Close**. The words carry no letters here: **Up** and **Down** choose a word in the column, **Left** and **Right** go to another column, **Enter** looks the chosen word up in a new column (so does a double click). `<--` and `-->` above the columns say that there are more columns to that side. The buttons have the keys **R** (replace the word of the text with the chosen word), **V**, **L** (type the word in the field Word, then Enter), **H**, **C**, and F7 or Esc for Close. **H** History opens the box **Thesaurus History List**: choose a word with Up and Down (or the mouse) and press Enter or **S** Select to look it up again. The numbers 1 to 5 of the 5.1 screen work too.

The thesaurus is available in German, English, French, Italian, Spanish, Russian and Arabic (UK English uses the English thesaurus). It uses the language of the paragraph. The files are LibreOffice "MyThes" files (`th_xx_YY_v2.dat`) in the `thes` folder.

## Grammar checking

*From WordPerfect 6.* (WordPerfect 6 came with the grammar checker Grammatik. This program uses LanguageTool instead.)

| Interface | Keys |
|---|---|
| 5.1 | **Ctrl-F2**, **G** Grammar; or on the menu bar (**Alt-=**): **Tools**, **Grammar** |
| 6.2 | **Ctrl-F2**, **G** Grammar; or **Alt-F1**, **3** Grammar; or on the menu bar: **Tools**, **Writing Tools**, **3** Grammar |

The program can check grammar and style with **LanguageTool**. LanguageTool is a free, open-source grammar checker for many languages. It is a separate program. It is not part of Blue Screen Writer 51, and Blue Screen Writer 51 does not download it. You install it yourself, once. Then the program shows you each problem LanguageTool finds, with suggestions, much as the Speller does for words.

> **Not tested with the real thing.** Grammar checking has been tested only with a stand-in that answers as LanguageTool should. **It has never been run against a real LanguageTool server.** Expect rough edges.

1. Install Java and LanguageTool (see *What you need*).
2. Tell the program where LanguageTool is, or start LanguageTool yourself (see *Two ways to connect*).
3. Press **Ctrl-F2**, **G**, then **1** Page or **2** Document (see *Checking*).
4. For each problem, press the letter of a suggestion or choose from the menu (see *When a problem is found*).

**In other programs and files:** grammar checking changes only the text. Nothing about it is saved in a document.

**Limits:**

- Never run against a real LanguageTool server (see above). What was checked: the keys, the menus and the message when no LanguageTool answers.
- Footnotes, endnotes, headers and footers are not checked.
- Hebrew, Chinese, Japanese and Korean paragraphs are not checked.
- The program talks only to a LanguageTool on this computer. It cannot use a LanguageTool server elsewhere.

### What you need

1. **Java** (version 17 or newer is a safe choice), for example from adoptium.net. LanguageTool is a Java program.
2. **LanguageTool for the desktop** from languagetool.org (the download for offline use, a ZIP file of about 250 MB). Unpack the ZIP into a folder, for example `C:\LanguageTool`. The folder contains a file `languagetool-server.jar`.

### Privacy

Your text stays on this computer. The program sends it only to the LanguageTool that runs on this computer (the address `localhost`). It never sends text to the internet, and it cannot be set to use a server elsewhere.

### Two ways to connect

**A. Let the program start LanguageTool (easiest).**

1. Press **Shift-F1** (Setup), **6** Location of Files, **G** Grammar Checker. *6.2 interface: **Shift-F1**, **5** Location of Files, **3** Writing Tools: Grammar Checker.*
2. Type the folder where you unpacked LanguageTool (for example `C:\LanguageTool`) and press Enter. The folder inside the ZIP (`LanguageTool-6.x`) may be inside it; the program finds it.
3. Leave the port at `8081` unless you know you need another one. Press Enter.

When you ask for a grammar check, the program starts LanguageTool in the background (no window appears). The first start takes a while; the status line shows `* Starting LanguageTool *`. LanguageTool is stopped again when you leave the program.

**B. Start LanguageTool yourself.**

Open a command prompt in the LanguageTool folder and type:

```
java -cp languagetool-server.jar org.languagetool.server.HTTPServer --port 8081
```

Leave that window open while you write. The program finds LanguageTool on port 8081 and uses it. It does not stop a LanguageTool that you started. If you use another port, set it in Setup (**Shift-F1**, **6**, **G**; press **Enter** on the folder line to get to the port).

If nothing answers and no folder is set, the screen says `ERROR: No LanguageTool on port 8081 (Setup, Location of Files, G; see manual)`. In the 6.2 interface the message names **3** instead of G.

### Checking

Press **Ctrl-F2** (Spell), then **G**. Then choose:

```
Grammar: 1 Page; 2 Document: 0
```

**With a Block on**, choose Grammar from the menu bar (5.1 interface: **Alt-=**, **Tools**, **Grammar**; 6.2 interface: **Tools**, **Writing Tools**, **3** Grammar, or **Alt-F1**, **3**): only the Block is checked, at once. (Ctrl-F2 with a Block on checks the spelling of the Block, as always.)

While LanguageTool is working, the status line shows `* Checking grammar *   (Cancel to stop)`. **Esc** (Cancel) or **F7** stops the check.

### When a problem is found

The text in question is highlighted in the upper half of the screen. Below it you see what LanguageTool says, and its suggestions, each with a letter (A, B, C…).

- **Press the letter** of a suggestion to put it into the text.

Or choose from the menu:

```
Grammar: 1 Skip; 2 Skip Rule; 3 Replace; 4 Edit; 5 Explain: 0
```

| Choice | What it does |
|---|---|
| **1 Skip** | Leaves the text as it is and goes on. |
| **2 Skip Rule** | Leaves it, and does not report this kind of problem again until you leave the program. |
| **3 Replace** | Uses the first suggestion (the same as pressing **A**). Not shown when there is no suggestion. |
| **4 Edit** | Lets you correct the text yourself. Press **F7** when done. The paragraph is then checked again. |
| **5 Explain** | Shows the name of the rule, its category and description, and a web address with more about it if LanguageTool gives one. |

Bold, underline and other codes inside the replaced text stay where they are.

**Esc** (Cancel) or **F7** stops the check. At the end the status line shows a count, for example `Grammar: 4 found, 3 replaced  Press any key to continue`.

### Languages

Each paragraph is checked in its own language, found in the same way as for the speller (a **[Lang:XX]** code wins). German, English (US and UK), French, Italian, Spanish, Russian and Arabic are passed to LanguageTool, and so are languages you added dictionaries for. Hebrew, Chinese, Japanese and Korean paragraphs are not checked. If LanguageTool does not know a language, those paragraphs are left out and counted at the end (`2 paragraphs not checked (language)`).

### Switching rules off for good

To never see a rule again, add its name to the line `grammar_rules_off=` in `settings.txt` (**Shift-F1**, **6**, **8** opens the settings folder, in the 6.2 interface **Shift-F1**, **5**, **E**; close the program before you change the file). The name is shown by **5 Explain**, for example:

```
grammar_rules_off=WHITESPACE_RULE,EN_QUOTES
```

`grammar_timeout=60` in the same file is the number of seconds the program waits for an answer.

### If it does not work

| Message | What to do |
|---|---|
| `No LanguageTool on port …` | Start LanguageTool yourself (way B), or give its folder (way A). |
| `languagetool-server.jar not found in …` | The folder is not the one LanguageTool was unpacked into. |
| `Java not found` | Install Java, then start the program again. |
| `LanguageTool stopped right after starting` | Java may be too old for this LanguageTool, or another program uses the port. Try way B to see what Java reports. |
| `LanguageTool did not answer within … seconds` | LanguageTool is very slow the first time it sees a language. Try again. |

If the program ends unexpectedly, a LanguageTool it started may keep running. It is then simply used the next time; to stop it, end the `java` process in the Task Manager of Windows (on Linux or a Mac, in the system's process list).

## Hyphenation

Hyphenation patterns are included for German, English, French, Italian, Spanish and Russian (not for Arabic). Switch hyphenation on with **Shift-F8**, **1**, **1**, **Y** (*6.2 interface: **Shift-F8**, **1** Line, **6** Hyphenation*); see [Formatting](Formatting). The language of each paragraph decides which rules are used.

## Smart quotes, autocorrect and typing aids

**Shift-F1**, **3** Environment, **T** Typing Aids has these settings. *6.2 interface: **Shift-F1**, **3** Environment, **Q** Typing Aids; the five settings have the same numbers.*

| Option | What it does |
|---|---|
| **1 Smart Quotes** | Typing `"` or `'` gives the correct quotation marks for the language: „German“, “English”, « French » (with spaces), «Italian», «Spanish», «Russian». Standard: Yes. The line shows `Double only` or `Single only` when the QuickCorrect box of the 6.2 interface or a macro has switched only one kind on, and the marks when others were chosen there; **1**, then **Y** or **N**, switches both kinds and goes back to the marks of the language. |
| **2 Quote Style Language** | Auto (follows the language of the paragraph, the standard; the screen shows it as *Same as spelling language*), or always Deutsch, Français, Italiano, Español, Russian, US English or UK English. A [Lang] code in the text always wins. |
| **3 Spell Check As You Type** | The red underline. Standard: Yes. |
| **4 Autocorrect Typing Errors** | Fixes common typing errors when you finish a word (for example "teh" becomes "the", "wich" becomes "which"). A small list is built in for each language. Standard: Yes. |
| **5 Add to Autocorrect List** | Adds your own correction: type the `Wrong word:`, press Enter, type the `Replace with:` text, press Enter. |

Your own list is kept in the settings folder (on Windows `%APPDATA%\Blue Screen Writer 51\autocorrect.txt`), one entry per line in the form `wrong=right`, or `XX:wrong=right` for one language only (for example `DE:dsa=das`). You can edit it with Notepad.

Smart quotes and autocorrect are not applied in Typeover mode or while a Block is on. Autocorrect is also not applied while Track Changes is on or while a macro plays (what a macro types stays as it is). A correction can be taken back with Undo (Ctrl-Z): the first Undo takes back the space typed after the word, the second the correction.

### QuickCorrect

*6.2 interface:* **Alt-F1**, **6** QuickCorrect (also **Tools**, **Writing Tools**, **6**) opens the box **QuickCorrect** with the corrections made while you type. A number or the letter switches a choice on or off; **OK** (Enter, F7) keeps the choices, **Cancel** (Esc) leaves them as they were.

| Choice | What it does | Standard |
|---|---|---|
| **1 Capitalize First Letter** | The first word of a sentence (after `.`, `!` or `?` and a space, or at the start of a paragraph) gets a capital letter when you finish it. | Off |
| **2 Correct TWo IRregular CApitals** | `THe` becomes `The` (a word of three letters or more with two capitals and then small letters). | On (as before: with Replace Words) |
| **3 Double Space to Single Space** | A second space between two words of a sentence is left out. | Off |
| **4 None**, **5 Single Space to Two Spaces**, **6 Two Spaces to Single Space** | The spaces after the end of a sentence: as typed; one space becomes two when the next sentence begins; a second space is left out. | None |
| **7 Turn on Single Quotes** | `'` typed gives a typographic mark. The fields Open and Close show which. | On |
| **8 Turn on Double Quotes** | The same for `"`. (1 Smart Quotes of Typing Aids switches both kinds together.) | On |
| **9 Use Regular Quotes with Numbers** | After a digit `'` and `"` stay straight (5' 10") when you type them. (A macro of 6.x that types a quotation mark behind a digit always gets the straight mark, as in 6.2.) | Off |
| **R Replace Words as You Type** | The list below. The same setting as 4 Autocorrect Typing Errors of Typing Aids. | On |
| **Replacement Word List... F5** | The list: the built-in slips of the spelling language and your own entries, the word and its replacement. **A** Add Entry asks for the word and the replacement, **E** Edit Entry (or Enter) changes the entry with the bar, **D** Delete Entry (or Del) takes it off. A built-in entry you delete or change stays so (the file gets a line `!word`). | |

Switching 7 or 8 on puts the cursor in its field **Open**; **Enter** or **Tab** goes on to **Close**. In these fields **F5** is **List Quotes...**: the marks of 6.2 (Typographic, Inverted Typographic, Heavy Dingbat, Neutral) and, first, **By the Language of the Text**, which is the standard and gives „German“, “English” and so on as before. A character typed there becomes the mark (the numbers and letters of the box work again when you have left the field with Tab); one made with Compose (**Ctrl-2**) is taken too. A mark chosen here is used in every language.

The list is the file `autocorrect.txt` described above; the options are kept in `settings.txt` (`qc_single_quotes`, `qc_open_single`, `qc_close_single`, `qc_open_double`, `qc_close_double`, `qc_capitalize`, `qc_two_caps`, `qc_double_space`, `qc_sentence_spaces`, `qc_regular_quotes_numbers`). In the 5.1 interface the same list is set with Typing Aids.

### Disable Speller/Grammar

*6.2 interface:* **Alt-F1**, **5** Disable Speller/Grammar (in this part of the document) puts the code `[Speller/Grammatik:Off]` at the cursor. The text after it is not checked: the Speller skips its words, it has no red underline, and the grammar check leaves it out. Where the checking is off, the Writing Tools box shows `5. [X] Disable Speller/Grammar`; choosing **5** there puts `[Speller/Grammatik:On]`, and the text after that is checked again. With a Block on, **5** puts the two codes around the Block. The codes are kept in the program's own format; in a Word file the text between them is marked "Do not check spelling or grammar" (`w:noProof`), and such text in a Word file gets the codes when it is opened. Other formats leave them out. Delete a code in Reveal Codes to undo it.

## Typing accents and other alphabets

- Use your normal **Windows keyboard layout**, including the German, French, Russian, Arabic or any other layout. Add layouts in Windows Settings, *Time & Language*, *Language & region*; switch with **Windows key + Space**.
- Or use **Compose**: **Ctrl-V** (or **Ctrl-2**), then two characters (a and " gives ä). See [The Screen and Keyboard](The-Screen-and-Keyboard).
- Cyrillic text works everywhere: on screen, in the speller, in print and in Word files.

## Arabic and Hebrew (right to left)

Arabic text is shown the way it is read: **from right to left, with the letters joined**. Hebrew is shown right to left too.

- A paragraph that **starts** in Arabic or Hebrew is set against the **right** margin.
- An Arabic name inside an English or German sentence simply reads right to left within the line.
- **Numbers and Latin words** inside Arabic text stay left to right.
- The **cursor keys** move through the text in the order it was typed: in Arabic, Right arrow moves to the next letter, which is on its left on the screen.
- **Reveal Codes** shows the text in typed order with the letters unjoined, just as it shows all other codes.
- Word, LibreOffice and printing show Arabic paragraphs right to left as well.
- Spell checking and the thesaurus work for Arabic; hyphenation does not.

Type Arabic with the Windows Arabic keyboard (add it in Windows Settings, then switch with Windows key + Space).

## Chinese, Japanese and Korean

Chinese, Japanese and Korean documents open, show and print correctly.

- Each of these characters takes **two columns** on the blue screen, as on an Asian DOS screen.
- **Line breaking:** lines break between characters (there are no spaces), and never before a closing mark such as 。 or 」. Korean breaks at spaces.
- **Fonts:** Microsoft YaHei for Chinese, Yu Gothic for Japanese, Malgun Gothic for Korean, from Windows. A paragraph that contains Japanese kana is shown with the Japanese font.
- When a document contains these characters, the screen uses a few more columns so that whole lines stay visible; the letters get only a little smaller. The zoom keys still work as usual.
- **Typing:** add the language in Windows (Settings, *Time & Language*, *Language & region*) and switch with **Windows key + Space**. The input method's candidate list appears right next to the cursor; the text being composed is shown underlined until you confirm it.
- **Word counts:** every Chinese or Japanese character counts as one word, as in Word. Korean words are counted by spaces. See [Document Information](Document-Information).
- **Old text files** in GBK, Big5, Shift-JIS and EUC encodings are recognised automatically.
- There is no spell checking for these languages.
