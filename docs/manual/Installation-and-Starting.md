# Installation and Starting

Blue Screen Writer 51 needs no installation and no administrator rights. You unzip it and start it.

**Requirements:** Windows 10 or Windows 11, 64-bit. There are also packages for Linux and for the Mac (see [Linux and macOS](#linux-and-macos)).

The keys on this page are those of the 5.1 interface. Where the 6.2 interface differs, its keys are given as *6.2 interface: …*; the complete list is in [The 6.2 Interface](The-6.2-Interface).

## Downloading

On Windows:

1. Open the project's **Releases** page on GitHub.
2. Under the newest release, download the file named `BlueScreenWriter51-…-windows-x64.zip`.
3. In Windows Explorer, right-click the downloaded zip file and choose **Extract All…**.
4. Choose a place you can easily find again, for example your *Documents* folder, and click **Extract**.

You now have a folder called *Blue Screen Writer 51*.

### Linux and macOS

Blue Screen Writer 51 is made for Windows first. The Releases page also has packages for Linux and for the Mac.

**Linux** (64-bit PC; Ubuntu 22.04, Debian 12, Fedora 36 or newer, and similar; X11 or Wayland):

1. Download `BlueScreenWriter51-…-linux-x64.tar.gz` and unpack it anywhere.
2. In the folder *Blue Screen Writer 51*, run `./bsw51` (or `./bsw51 "My Letter.docx"` to open a document).
3. For a menu entry, edit the included `bsw51.desktop` (put the full path of the folder into the `Exec=` and `Icon=` lines) and copy it to `~/.local/share/applications/`.

If your desktop uses a function key or an Alt key for itself (for example Alt-F4 to close a window), switch that shortcut off in the desktop's keyboard settings.

**macOS 11 or newer** (Apple Silicon and Intel):

1. Download `BlueScreenWriter51-…-macos-universal.zip` and open it.
2. Drag *Blue Screen Writer 51.app* into *Applications*.
3. The app is not signed by Apple, so macOS refuses it at first. Before the first start, open *Terminal* (in *Applications → Utilities*), type `xattr -rc ` (with the space after it), drag the app from *Applications* into the Terminal window so that its path appears, and press Return. This removes the mark macOS puts on downloaded files; it is needed only once.
4. Open the app.

If you opened it before doing step 3 and macOS refused it, *System Settings → Privacy & Security* may also offer **Open Anyway** further down. Right-clicking the app and choosing **Open** no longer helps on current macOS.

On a Mac the **Option** key is Alt, and the function keys need the **fn** key unless you switch on "Use F1, F2, etc. keys as standard function keys". Some function keys are used by macOS itself (Mission Control, Show Desktop); switch those shortcuts off in *System Settings → Keyboard → Keyboard Shortcuts* if you need the keys in the program.

What differs from Windows:

| | Linux | Mac |
|---|---|---|
| Printing | Through CUPS (the `lp` command) | To the printers set up in System Settings |
| PDF files | Made by the program itself | Made by macOS |
| Registering as the program for documents (Setup 7) | Not available | Not available |
| Settings, revisions, recovery copies | `~/.config/blue-screen-writer-51` | `~/Library/Application Support/Blue Screen Writer 51` (a folder from an earlier version in `~/.config` is moved there at the first start) |
| Your macros and keyboards | The `WPM` folder next to the program | The `WPM` folder inside the settings folder |

On a Mac, a document dropped on the app's icon (or opened with "Open With") is not opened yet; drop it on the program's window instead.

See [Printing, View Document and PDF](Printing-View-Document-and-PDF) for printing on Linux and on a Mac.

**Not tested:** the Linux and Mac versions are built and checked by automatic tests on those systems. Printing on Linux has never been run on a real print queue, and the Mac version has not been tried on a real Mac.

## What is in the folder

| Item | What it is |
|---|---|
| `bsw51.exe` | The program. |
| `dict` | Spelling dictionaries (German, English US and UK, French, Italian, Spanish, Russian, Arabic). |
| `thes` | Thesaurus files for the same languages. |
| `hyph` | Hyphenation patterns (all of the above except Arabic). |
| `WPM` | Your macros (`.WPM`) and keyboard files (`.WPK`). At first it holds only a short README; copy your own files into it. |
| `Guide - What Is New.docx` | A short guide for WordPerfect 5.1 users (it opens in the program or in Word). |
| `READ ME.txt` | A one-page summary. |
| `LICENSE.txt`, `DejaVu-LICENSE.txt` | The licence of the program (public domain) and of the screen font. The licences of the dictionaries, thesauri and hyphenation patterns are inside their folders. |

**Keep the folders `dict`, `thes`, `hyph` and `WPM` next to `bsw51.exe`.** The program looks for them there. If you move the program, move the whole folder.

## Starting the program

Double-click **bsw51.exe**. The blue editing screen appears, with the status line at the bottom right:

```
Doc 1 Pg 1 Ln 1" Pos 1"
```

Tip: to start it more easily, right-click `bsw51.exe` and choose **Show more options**, then **Send to**, **Desktop (create shortcut)**. Or right-click it and choose **Pin to Start** or **Pin to taskbar**.

You can also start the program with a document: drag a document file onto `bsw51.exe`, or set it up as the Windows program for documents (see below). A name without a folder after the program (in a shortcut, or typed at a command prompt, for example `bsw51.exe LETTER.WP`) is opened from the folder the program was started in if the file is there; otherwise from the Documents folder of Location of Files (Setup), where a new document gets that name if it does not exist yet.

To have one icon that starts the program like WordPerfect 5.1 and another that starts it like WordPerfect 6.2, see [Two icons: one for 5.1, one for 6.2](Two-Interfaces-One-Program#two-icons-one-for-51-one-for-62).

### The first start

On the first start, the program uses its standard settings:

- the **5.1 interface**: menus that look and are numbered as in WordPerfect 5.1, with the features from WordPerfect 6 as extra choices on letters. If you come from WordPerfect 6, you can switch to the 6.2 interface: **Shift-F1**, **2** Display, **I** Interface, **2**. See [Two Interfaces, One Program](Two-Interfaces-One-Program);
- the **Alternate keyboard** (F1 = Help, Esc = Cancel, F3 = Repeat);
- large letters that fill the window (80 columns);
- a recovery copy of unsaved work every 30 seconds, automatic saving of named Word documents every 5 minutes, and a revision history of every save.

The settings you change in **Shift-F1** Setup are kept for next time. See [Setup](Setup).

### If you are asked to recover a document

If the computer crashed or lost power while a document had unsaved changes, the program asks at the next start:

```
Recover <document name> (autosaved <date> <time>)? Yes (No)
```

Press **Y** to get your work back (at most about 30 seconds are lost). Press **N** if you do not want it. Even then the text is not thrown away: it is kept in the document's revision history. See [Safety: Undo, Recovery and Revisions](Safety-Undo-Recovery-and-Revisions).

## Making Windows open documents with Blue Screen Writer 51

You can make Windows open documents in Blue Screen Writer 51 when you double-click them in Explorer or in an e-mail.

1. Start Blue Screen Writer 51.
2. Press **Shift-F1** (Setup).
3. Press **7** (Windows: open .docx/.wpd… files). *6.2 interface: **W**.*
4. Press **1** (Register and choose as default).
5. The Windows **Default apps** window opens. Choose *Blue Screen Writer 51* for `.docx`, `.doc`, and any other file types you want.

Windows does not allow a program to make itself the default without asking you, so step 5 is needed once.

The registration is made for your Windows user only and needs no administrator rights. It offers the program for these file types: .docx, .doc, .dotx, .dot, .docm, .rtf, .odt, .ott, .fodt, .wpd, .wp, .wp5, .wp6, .wp4, .wpt, .wri, .wps, .bsw, .abw, .sam, .txt, .md, .htm, .html and .pdf.

**If you move the program folder**, register again (Shift-F1, 7, 1), because Windows remembers where the program was.

**To undo the registration:** press **Shift-F1**, **7**, **2** (Remove registration).

## Where your settings are kept

Settings, recovery copies, revisions and your own lists are kept in this folder (on Linux and macOS see [Linux and macOS](#linux-and-macos)):

```
%APPDATA%\Blue Screen Writer 51
```

To open it, type that line into the address bar of Windows Explorer and press Enter. Or press **Shift-F1**, **6** Location of Files, **8** Settings Folder in the program (*6.2 interface: **Shift-F1**, **5**, **S***). Most of these files and folders appear only once you use the feature they belong to. Inside you can find:

| File or folder | Contents |
|---|---|
| `settings.txt` | All Setup settings, the recent documents list, the typing aids settings, the speller setup, your personal information (for templates) and the other choices the program remembers. |
| `startup.txt` | Start-up switches such as `/ss=43,80` or `/m-REMINDER` (a macro played at every start), one or more per line (see [Building from Source](Building-from-Source#other-command-line-options)). You write this file yourself. |
| `Recovery` | Crash recovery copies of unsaved work, one folder for each program window that is running (with the files `owner.lock` and `open.txt`). |
| `History` | The revision history of your documents (one folder per document). |
| `Backup` | Timed backup files (Setup, Backup Options), unless you chose another folder there. |
| `Templates` | Your templates, unless you chose another folder (**Shift-F1**, **6**, **T**). |
| `WPM` | Macros and keyboards kept in the settings folder (on a Mac the place where new ones are recorded; see [Macros and Keyboard Layouts](Macros-and-Keyboard-Layouts)). |
| `autocorrect.txt` | Your own autocorrect list (the QuickCorrect list of the 6.2 interface): `wrong=right` lines, `DE:wrong=right` for one language, `!word` for a built-in entry you deleted. |
| `spell_lang.txt` | The speller language you chose last. |
| `sup_xx.txt` | Words you added to the speller, one file per language (for example `sup_de.txt`): the supplemental dictionary of that language, unless Speller Setup names others. |
| `hyph_prompt.txt` | The setting Prompt for Hyphenation. |
| `papers.txt` | Paper sizes and label definitions you made or changed. |
| `paperfeed.txt` | How each paper is fed (Location, Prompt to Load). |
| `quicklist.txt` | Your QuickList. |
| `quickfinder.txt`, `qfgroups.txt`, `qflocations.txt`, folder `quickfinder` | Your QuickFinder indexes: their definitions, their groups, the folders of the Personal and Shared lists, and the index files themselves (`.qfx`; the Personal ones, unless you chose another folder; the Shared list keeps its definitions and index files in its own folder). |
| `tutorial.txt` | Where you are in the Tutorial. |
| `bars` | Button Bars you made (`.bar` files). |
| `Palettes` | Colour printing palettes you made (`.pal` files). |
| `schemes` | Colour schemes you made (`.txt` files). |
| `dict`, `thes`, `hyph` | Dictionaries, thesaurus files and hyphenation patterns you add yourself (optional; see [Spelling, Thesaurus and Languages](Spelling-Thesaurus-and-Languages)). |
| `bsw51.ico` | The icon Windows shows for documents, written when you register the program (Shift-F1, 7). |

Your documents are kept wherever you save them.

## Updating to a new version

1. Download the new zip file from the Releases page.
2. Unzip it over the old folder (or into a new folder).
3. If you put your own macros or keyboards into the `WPM` folder, make sure they are still there.

Your settings and revision history are in `%APPDATA%\Blue Screen Writer 51` and are not touched by an update.

## Uninstalling

1. If you registered the program for documents, start it and press **Shift-F1**, **7**, **2** (Remove registration).
2. Close the program and delete the *Blue Screen Writer 51* folder.
3. If you also want to remove your settings and revision history, delete the folder `%APPDATA%\Blue Screen Writer 51`. **This deletes all saved revisions and recovery copies.** Your own documents are not affected.

## Running from a USB stick

The program can keep its settings in a folder of your choice instead of `%APPDATA%`. Start it with the `--config` option followed by the folder, for example from a shortcut whose target is:

```
"E:\Blue Screen Writer 51\bsw51.exe" --config "E:\Blue Screen Writer 51\Settings"
```
