# Macros and Keyboard Layouts

A **macro** records a series of keystrokes (and, if you like, programming commands) and plays them back with one key. A **keyboard layout** (`.WPK` file) changes what the keys do. Blue Screen Writer 51 reads and writes the real WordPerfect 5.1 file formats for both, so **your old macros and keyboards work unchanged** in the 5.1 interface, including the macro programming language.

The keys on this page are those of the 5.1 interface. Where the 6.2 interface differs, its keys are given as *6.2 interface: …*; the complete list is in [The 6.2 Interface](The-6.2-Interface). If you use both interfaces, read [Macros and the two interfaces](#macros-and-the-two-interfaces) before you record a macro.

This page is about **keystroke macros**, the macros of WordPerfect 5.1. The program also plays, records and edits the **command macros** of WordPerfect 6.x, which do not depend on the menus at all: see [WordPerfect 6 Macros](WordPerfect-6-Macros). Both kinds are `.WPM` files and are played the same way; the program tells them apart by their content.

## Where macros and keyboards are kept

Put your `.WPM` and `.WPK` files into the **WPM** folder next to `bsw51.exe`. The program looks for macros:

1. in the current folder, if you type a name there;
2. in the folder set in **Shift-F1**, **6** Location of Files, **2** Keyboard/Macro Files (*6.2 interface: **Shift-F1**, **5** Location of Files, **2** Macros/Keyboards*) — or, if none is set, in the `WPM` folder next to the program, in the program folder itself, and in the `WPM` folder of the settings folder.

New macros you record and new keyboards are saved in the folder set in Location of Files. If none is set, they go to the `WPM` folder next to the program; if that folder does not exist, to the `WPM` folder of the settings folder, which the program makes. They are never written into the program folder itself or the current folder. Files that already lie there are still found. On a Mac it is always the `WPM` folder of the settings folder, `~/Library/Application Support/Blue Screen Writer 51/WPM`.

## Running a macro

### Alt-F10

1. Press **Alt-F10** (Macro). *6.2 interface: the same key, or **Tools**, **Macro**, **Play** on the menu bar.*
2. Type the macro name at `Macro:` (without `.WPM`) and press **Enter**.

The names you gave before are offered again (the last nine, also after a restart). Press **Up** to see the last one in the prompt, **Up** again for the one before, **Down** to go back; **Enter** plays it. *6.2 interface: the field has an arrow at its right end. **Down** opens the list of names under the field; choose one with **Down** and **Up** and press **Enter** to put it into the field, then **Enter** again to play it.* `Define macro:` works the same way, with a list of its own: the macros you recorded or edited.

If the file cannot be found: `ERROR: File not found -- NAME.WPM`.

### Alt-letter macros

Macros named `ALTA.WPM` to `ALTZ.WPM` run directly with **Alt** and that letter. For example, **Alt-S** runs `ALTS.WPM`.

In the 5.1 interface an Alt-letter pressed while a menu is open plays its macro there, as in 5.1: the keys of the macro go to the menu (a key that is no choice of the menu leaves it, as when you press it yourself). If there is no such macro, `ERROR: File not found -- ALTZ.WPM` appears and the menu stays.

### Stopping a macro

Press **Esc** (Cancel) while a macro runs. (A macro can switch this off with its own commands, as in 5.1.)

## Recording a macro (Ctrl-F10)

1. Press **Ctrl-F10** (Macro Define). *6.2 interface: the same key, or **Tools**, **Macro**, **Record** on the menu bar; **Tools**, **Macro**, **Stop** ends the recording.* What Ctrl-F10 records, keys or commands, is the Work Like row **M** *Macros Recorded as* (standard: `5.1 keystrokes`); see [WordPerfect 6 Macros](WordPerfect-6-Macros).
2. At `Define macro:` type a name and press **Enter** — or press **Alt** and a letter to make an Alt-letter macro.
3. At `Description:` type a short description (optional) and press **Enter**.
4. *Macro Def* blinks on the status line. Everything you type and every key you press is now recorded — and also carried out, so you see what happens.
5. Press **Ctrl-F10** again to finish recording.

In the 5.1 interface Ctrl-F10 also ends the recording while a menu is open; the menu stays open, and the key that leaves it is not part of the macro. Played back, the macro opens the menu and leaves it open, as in 5.1.

If a macro with that name already exists, you are asked:

```
LETTER.WPM is Already Defined.  1 Replace; 2 Edit; 3 Description: 0
```

**1** records a new macro in its place, **2** opens the macro editor, **3** changes only the description. For a keystroke macro the line also offers **4** Convert to commands (see [WordPerfect 6 Macros](WordPerfect-6-Macros#converting-a-keystroke-macro)). In the 6.2 interface the same choices stand in a box.

### Macro commands while recording (Ctrl-PgUp)

While recording, press **Ctrl-PgUp**:

```
1 Pause; 2 Display; 3 Assign; 4 Comment
```

| Choice | Effect when the macro runs |
|---|---|
| **1 Pause** | The macro stops and lets the user type (for example a name); pressing **Enter** continues. |
| **2 Display** | Whether the screen is updated while the macro runs. |
| **3 Assign** | Puts a value into a variable (1–9). |
| **4 Comment** | A note in the macro that does nothing when it runs. |

Outside recording, **Ctrl-PgUp** lets you assign a value to a variable directly.

## The macro editor

Open it with **Home**, **Ctrl-F10** (and type the macro name), or with **Ctrl-F10**, name, **2** Edit.

The screen shows:

```
Macro: Edit

     File            LETTER.WPM

  1 - Description    Letter heading

  2 - Action
     ╔══════════════════════════════════════════════╗
     ║{DISPLAY OFF}{Home}{Home}{Up}Dear {Enter}     ║
     ║...                                           ║
     ╚══════════════════════════════════════════════╝

Ctrl-PgUp for macro commands;  Press Exit when done
```

The macro editor looks the same in both interfaces.

- **1** edits the description, **2** the action (the macro's contents).
- In the action box, the macro is shown as text and **key codes** in braces, for example `{Enter}`, `{Bold}`, `{Format}`, `{Home}`.
- The **arrow keys** move over whole codes. Home, End, Page Up/Down, Ctrl-Left/Right and Home, Home, Up/Down work as usual.
- Typing inserts text. **Backspace** and **Del** delete one character or one whole code.
- **Function keys** insert their codes (for example pressing F6 inserts `{Bold}`).
- **Enter** and **Tab** only arrange the layout of the box, as in 5.1. To insert the *key* Enter or Tab, press **Ctrl-V** first, then the key: Ctrl-V, Enter gives `{Enter}`. Ctrl-V works for any key, including Esc and F7.
- **Ctrl-F10** switches recording on inside the editor: every key you press is inserted as its code until you press Ctrl-F10 again.
- **Ctrl-PgUp** shows the list of **programming commands** (`{IF}`, `{ELSE}`, `{END IF}`, `{ASSIGN}`, `{CHAR}`, `{LABEL}`, `{GO}`, `{WHILE}`, `{PROMPT}`, `{WAIT}`, `{SYSTEM}`…). Type the start of a name to jump to it, and press **Enter** to insert it.
- **F7** (Exit) saves the macro. **Esc** leaves without saving.

The programming commands work as in the WordPerfect 5.1 macro language.

## Macros and the two interfaces

A macro stores the keys you pressed, not what they did. Many menus are numbered differently in the 5.1 interface and in the 6.2 interface. So a macro that presses menu **numbers** was recorded for one interface. Where the numbers differ, it does something else in the other interface.

An example: **Shift-F8**, **2**, **1**, **Y** centres the page in the 5.1 interface. In the 6.2 interface the same keys open Margins, because Page is **3** there. The page is not centred, and the macro ends with the Margin Format box still open.

What to do:

- **Play a macro in the interface it was recorded in.** Macros from WordPerfect 5.1 belong to the 5.1 interface. Before you play one, switch to it: **Shift-F1**, **2** Display, **I** Interface, **1**.
- **Or use the letters.** A choice can also be made with its highlighted letter, as in WordPerfect 5.1 (**P** for Page, **C** for Center Page). These letters are the same in both interfaces: **Shift-F8**, **P**, **C**, **Y** centres the page in both. A macro recorded with letters plays in both interfaces.
- Some choices are *listed* under a letter instead of a number: the extras from WordPerfect 6 and the program's own additions (for example **T** Typing Aids in Setup, Environment). A few of these have another letter in the 6.2 interface (Typing Aids is **Q** there). Look them up in [The 6.2 Interface](The-6.2-Interface).
- Function keys (**F6** Bold, **Alt-F4** Block, **Shift-F7** Print and so on) and typed text are the same in both interfaces.
- **Ctrl-letter keys** do not depend on the interface but on the Work Like row **C** Ctrl-Letter Keys (**Shift-F1**, **O**, **C**; 6.2 interface: **Shift-F1**, **O**, **C**; see [Setup](Setup#o-work-like)). A macro that presses, say, **Ctrl-B** does what that key does under the current setting.
- **Or convert it.** A keystroke macro can be turned into a command macro, which does the same in both interfaces: **Ctrl-F10**, the name, **4** Convert to commands (see [WordPerfect 6 Macros](WordPerfect-6-Macros#converting-a-keystroke-macro)). There is no need to convert a macro you play only in the 5.1 interface.

## Keyboard layouts (Shift-F1, 5)

*6.2 interface: **Shift-F1**, **4** Keyboard Layout. The list stands in a box with the choices beside it; they have other numbers, given in the table below.*

Press **Shift-F1** (Setup), **5** (Keyboard Layout). You see the list of `.WPK` keyboard files in your macro folder:

```
1 Select; 2 Delete; 3 Rename; 4 Create; 5 Copy; 6 Original;
7 Edit; 8 Map; A Alternate (built in); N Name search: 0
```

| Choice (5.1 interface) | 6.2 interface | What it does |
|---|---|---|
| **1 Select** (or Enter, or a double-click) | **1** Select | Uses the highlighted keyboard from now on; the message line names it. A file that cannot be used is named with the reason, and the list stays. |
| **2 Delete** (or the **Delete** key) | **4** Delete | Deletes the keyboard file (after asking). |
| **3 Rename** | **6** Rename | Gives the keyboard file a new name. |
| **4 Create** | **2** Create | Makes a new, empty keyboard file. Type its name; the Edit screen opens. |
| **5 Copy** | **5** Copy | Copies the highlighted keyboard to a new name. |
| **6 Original** | **O** Original | Goes back to the original keyboard (F1 Cancel, F3 Help, Esc Repeat), with no keyboard file. |
| **7 Edit** | **3** Edit | Opens the *Keyboard: Edit* screen for the highlighted keyboard. |
| **8 Map** | **7** Map | Opens the *Keyboard: Map* screen for the highlighted keyboard. |
| **A Alternate (built in)** | **A** | Uses the built-in Alternate keyboard (F1 Help, Esc Cancel, F3 Repeat), with no keyboard file. This is the standard. |
| **N Name search** | **N** | Type the start of a keyboard name. |

In the 5.1 interface **Home**, **Home**, **Up** / **Down** goes to the first / last keyboard and **Home**, **Up** / **Down** to the first / last one on the screen, as in 5.1.

The current choice is shown in the Setup menu next to "Keyboard Layout" (for example *ALTRNAT (built in)*, *Original*, or the file name). It is kept for next time.

When a keyboard file is selected, it decides all keys; the setting "Alternate Keyboard" in Setup, Environment then has no effect.

**Keyboard files of WordPerfect 6.2** are listed too and can be selected: their characters, commands and macros work (see [For WordPerfect 6 Users](For-WordPerfect-6-Users#keyboards-of-62)). The keys they leave alone are those of 6.2 (F1 Help, Esc Cancel, F3 Switch To), or with the original keyboard of Setup F1 Cancel, F3 Help, Esc Repeat. Edit, Map, Copy, Rename and Delete work on them as well; an edited keyboard of 6.2 is saved as a keyboard of WordPerfect 6 again, and the first time the file as it was is kept as `NAME.WPK.original`.

### Keyboard: Edit

*6.2 interface: the box is called **Edit Keyboard** (**Shift-F1**, **4**, **3** Edit); it is laid out as in 6.2, its keys are edited in the boxes Create Key and Edit Key (Text, Command or Macro), see [The 6.2 Interface](The-6.2-Interface).*

Shows a list of the keys this keyboard changes, with **Key**, **Action** and **Description**:

```
1 Action; 2 Dscrptn; 3 Original; 4 Create; 5 Move; Macro: 6 Save; 7 Retrieve: 0
```

| Choice (5.1 interface) | 6.2 interface | What it does |
|---|---|---|
| **1 Action** (or Enter) | **2** or **E** Edit (or Enter) | Edits what the highlighted key does, in the macro editor (6.2: the box Edit Key: a text, a command or a macro). A key can do anything a macro can. |
| **2 Dscrptn** | Edit Key, **2** Description | Changes the description. |
| **3 Original** | **3** or **D** Delete Mapping | Returns the highlighted key to its normal function (6.2 asks first). |
| **4 Create** | **1** or **C** Create | Press the key you want to change, then define its action. A key the keyboard file has no place for (Shift with an arrow key, Home, End, PgUp or PgDn: the PC gives it the code of the key alone) is refused with a message. Shift with these keys selects text with every keyboard (Windows-style), so you do not need to define it. |
| **5 Move** | **M** Move | Moves the highlighted definition to another key (press the new key). |
| **6 Save** | Edit Key, **5** Macro, **3** Save Macro | Saves the key's action as a macro file. If a macro of that name exists, you are asked `Replace NAME.WPM? No (Yes)` first (6.2 interface: in a box); No keeps the old file. |
| **7 Retrieve** | Edit Key, **5** Macro, **2** Retrieve Macro | Type a macro name: the macro becomes the key's action. |
| — | **N** Key Name Search | Press a key: the bar goes to it in the list. |

**F7** saves the keyboard. **Esc** asks `Save changes to the keyboard?` (6.2 interface: `Cancel changes?`) if you changed something.

### Keyboard: Map

*6.2 interface: the box is called **Keyboard Map** (**Shift-F1**, **4**, **7** Map).*

Shows the whole keyboard as a map: rows of keys (Alt with a key, Ctrl with a key, and the plain characters) with the action of each under it. **C** marks a command, **M** a macro. The key under the cursor is shown below the rows with its action and description. Move to a key with the arrow keys, then:

```
1 Key; 2 Macro; 3 Description; 4 Original; 5 Compose: 0
```

| Choice (5.1 interface) | 6.2 interface | What it does |
|---|---|---|
| **1 Key** | **K** Key | Press another key: the highlighted key then does what that key normally does. |
| **2 Macro** | **1** Create or **2** Edit | Edit the highlighted key's action in the macro editor. |
| **3 Description** | **P** Description | Change the description. |
| **4 Original** | **3** or **D** Delete Mapping | Return the key to its normal function. |
| **5 Compose** | **O** Compose | Type a character: the key then types that character. |
| — | **N** Key Name Search | Press a key: the cursor goes to it. |

**F7** saves the keyboard.

### Selecting text with a key macro

Shift with the arrow keys already selects (Windows-style) with any keyboard. If you want a key of its own for it in a keyboard of 5.1 (say Alt-Right), give it a macro that turns Block on only when it is off, then moves: `{IF}{STATE}&128~{ELSE}{Block}{END IF}{Right}` (128 in `{STATE}` means Block is on). A macro of only `{Block}{Right}` turns Block off again at its second press, as in 5.1.

### Damaged keyboard files and key macros that do not end

A keyboard file that is empty, cut short or no keyboard at all (a macro, a document) is not selected: the message line names the file and the reason, and the keyboard in use stays. A keyboard of 5.1 holds at most 255 keys with a macro of more than one key; with more, saving says so and writes nothing. A key macro that calls itself, or two that call each other, stop after 64 levels with `ERROR: Macros nested too deeply`; a macro that chains to itself runs until you press Cancel, as in 5.1.

### The {Keyboard} key

A macro or keyboard can contain the `{Keyboard}` code, which opens Setup, Keyboard Layout directly.

## Tips

- Copy your old `.WPM` and `.WPK` files from the WordPerfect folder (often `C:\WP51`) into the `WPM` folder, then select your keyboard in **Shift-F1**, **5** (*6.2 interface: **Shift-F1**, **4***).
- In the 5.1 interface the menus you know from WordPerfect 5.1 are numbered exactly as before, so old macros that type menu numbers keep working. The extra choices from WordPerfect 6 are on letters and do not move the numbers. In the 6.2 interface such macros may go wrong; see [Macros and the two interfaces](#macros-and-the-two-interfaces).
- Macros can also be used to automate the new features (for example Ctrl-F5, 3 Save As).
