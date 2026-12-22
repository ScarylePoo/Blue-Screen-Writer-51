<p align="center"><img src="assets/bsw51-1024.png" width="128" alt="Blue Screen Writer 51 icon"></p>

# Blue Screen Writer 51

**A word processor for Windows, Linux and macOS that works like WordPerfect 5.1 for DOS — the blue screen, the function keys, the menus and Reveal Codes — with the safety nets and file formats of a modern editor. Version 2 adds the features and, if you want it, the look of WordPerfect 6.2 for DOS.**

People who wrote with WordPerfect 5.1 for decades often still do, inside DOSBox or vDos, because their hands know every key. Blue Screen Writer 51 lets them keep exactly that way of working, as a real program for today's systems: no emulator, no 8.3 file names, printing to the printers of the system, and documents that are ordinary Word files.

It is a clean-room re-implementation written from scratch in Rust. It contains no WordPerfect code, and all help texts are its own.

![Reveal Codes](docs/screenshots/reveal-codes.png)

## Download

From the [Releases](../../releases) page — no installation, no administrator rights:

- **Windows 10/11** (64-bit): `BlueScreenWriter51-…-windows-x64.zip`. Unzip it anywhere (for example into *Documents*) and double-click `bsw51.exe`. Keep the folders `dict`, `thes`, `hyph` and `WPM` next to the program.
- **Linux** x64 (glibc 2.35+, X11 or Wayland): `BlueScreenWriter51-…-linux-x64.tar.gz`. Unpack it, open a terminal in the unpacked folder and run `./install.sh`: it makes the menu entry (under Office) and, if you like, a desktop icon, without administrator rights. Or start `./bsw51` without installing.
- **macOS 11+** (Apple Silicon and Intel): `BlueScreenWriter51-…-macos-universal.zip` with *Blue Screen Writer 51.app*. The app is not signed by Apple: before the first start, type `xattr -rc ` in Terminal, drag the app into the window and press Return (details in the READ ME).

Windows is the main platform and the only one the program is developed and tried on. The Linux and macOS versions are built and tested automatically.

| | Windows | Linux | macOS |
|---|---|---|---|
| Printing | any installed printer | through CUPS (`lp`); written and unit-tested, **not yet run against a real print queue** | any installed printer; does not take the number of copies or the print quality from the Print screen |
| PDF | "Microsoft Print to PDF", or the built-in PDF writer when that is missing | built-in PDF writer (fonts embedded) | through macOS; the printer list also offers *PDF to Desktop* |
| Default program for documents | Setup → 7 | no | no; a file dropped on the app icon or "Open With" does not open yet (dropping on the window works) |

Not tried on the real thing: a physical printer (only Microsoft Print to PDF), Microsoft Word (files were checked with LibreOffice), the macOS app on a real Mac, a real LanguageTool server, WordPerfect 5.1 itself and WordPerfect for Windows (5.1 and 6 files, merge files and macros were checked in WordPerfect 6.2 for DOS).

## What stays the same

If you know 5.1, you already know this program:

- the blue screen, the status line (`Doc 1 Pg 1 Ln 1" Pos 1"`) and the colour scheme, including your own colours from the old setup file;
- every function key and menu: **F11/Alt-F3 Reveal Codes**, Alt-F4 Block, Ctrl-F4 Move, Shift-F8 Format, Alt-F7 Columns/Tables, Alt-F9 Graphics, Ctrl-F9 Merge/Sort, Alt-F5 Mark Text, Shift-F7 Print, F5 List Files, F10/Shift-F10 Save/Retrieve, F7 Exit, …;
- the regular and the **Alternate keyboard** (F1 Help, Esc Cancel, F3 Repeat);
- **macros (.WPM) and keyboard files (.WPK)** — existing 5.1 ones run unchanged, Ctrl-F10 records new ones and Home, Ctrl-F10 opens the macro editor;
- tables, newspaper and parallel columns, footnotes and endnotes, headers and footers, styles, outline numbering, table of contents, index, cross-references, master documents, merge, sort, math, line numbering, labels, envelopes;
- View Document, the pull-down menu bar (Alt-=), Help with the feature index and keyboard template;
- the 5.1 menus with their 5.1 numbers. The features that came from WordPerfect 6 are extra choices on letters, and one setting hides them (Setup → Display → X);
- spell check (Ctrl-F2), thesaurus (Alt-F1) and hyphenation.

## What is new

**Files**
- Documents are saved as **Word documents (.docx)** that open in Word, LibreOffice and on phones. Everything the editor knows (every code you see in Reveal Codes) is kept exactly, even after the file was edited in Word.
- **WordPerfect files in both directions**: 5.1 (.wp5) and 6 (.wpd) documents are read and written, with passwords for 5.1 files. The written files were checked in WordPerfect 6.2 for DOS.
- Opens about 25 formats: Word (.docx, .doc, Word for DOS, Word 2), WordPerfect 4.2–6+ (.wp, .wp5, .wpd, …), OpenDocument, RTF, HTML, Markdown, WordStar, Works, Write, Ami Pro, AbiWord, Outlook e-mails (.msg), plain text in any encoding, and the text of PDFs — and, like Notepad, anything else as text.
- Save As Word, **PDF**, ODT, RTF, HTML, Markdown, text, WordPerfect 5.1 or WordPerfect 6; password-protected documents compatible with Word.
- A **home directory** that F5 List Files always starts in (Setup → Location of Files → Documents).
- Long file names with spaces and accents, mapped drives and `\\server\share` paths. Shift-F10 + Up arrow recalls recent documents.
- Can be registered as the Windows program for .docx/.doc/.wpd (Setup → 7).

**Nothing gets lost**
- **Undo/Redo** (Ctrl-Z / Ctrl-Y), many steps, besides the classic Undelete.
- **Crash recovery**: unsaved work is copied every 30 seconds and offered back after a crash or power cut.
- **Automatic saving** of named documents every few minutes.
- **Revision history**: every saved version is kept and can be looked at, retrieved, compared with the current text or restored (Ctrl-F5 → 6) — and it survives the document being edited in Word in between.

![Revisions](docs/screenshots/revisions.png)

**Working with others**
- **Track changes** compatible with Word (Alt-F5 → 7): insertions and deletions are marked, accepted or rejected, and exchanged with Word in both directions. Comments too.
- Copy and paste with the Windows clipboard (Ctrl-Ins, Shift-Del, Shift-Ins).

**Writing**
- **Spell check as you type** with a red underline, with automatic **per-paragraph language detection** (English, German, French, Italian, Spanish, Russian, Arabic); smart quotes per language; autocorrect.
- Latin, **Cyrillic** and **Arabic** text (right to left, joined letters, mixed with left-to-right text, on the classic text screen as well as in print and Word files), typed with any Windows keyboard layout or the classic Compose key.
- **Chinese, Japanese and Korean**: double-width characters on the text screen, line breaking with kinsoku rules, Windows CJK fonts on screen and in print, input methods (IME), CJK word counts, GBK/Big5/Shift-JIS/EUC text files.
- **Printing** to any installed printer with TrueType/OpenType fonts, pictures in PNG/JPEG/BMP/GIF as well as WPG, on Windows and macOS, and through CUPS on Linux (see the table above). A **built-in PDF writer** embeds the fonts.
- Spreadsheet import and links (Ctrl-F5 → 5) from **Excel** (.xlsx, .xls), Lotus 1-2-3, Quattro Pro, DIF and CSV, as tables or tabbed text.
- Document information for translators: words, characters, standard lines and pages, invoice amount.
- Large, clear letters that grow with the window; Ctrl + = / Ctrl + Shift + minus / Ctrl + 0 to zoom.
- Optional mouse: click, drag to mark a Block, double-click a word, right-click for the menu bar.

**From WordPerfect 6.2** (new in version 2; all optional)
- **Two interfaces**: the 5.1 menus (the standard), or the menus as **6.2 dialog boxes** with the 6.2 menu bar and 6.2 numbering. Same documents, same function keys, the same features in both.
- **Work Like** (Setup → O): where 5.1 and 6.2 do the same thing in two ways, one row each, set to the 5.1 way or the 6.2 way: the interface, the Ctrl-letter keys (Ctrl-B, Ctrl-I, Ctrl-C, Ctrl-V …), how macros are recorded, how merge codes are written, the order and the display of table formulas, the right mouse button, Auto Code Placement, the justification of new documents. Two presets set all rows: *Everything like WordPerfect 5.1* (how the program starts) and *Everything like WordPerfect 6.2*.
- **Page Mode** and **Graphics Mode**: write on the real page with the real fonts (Ctrl-F3), besides the classic text screen. Button Bars of your own, Ribbon, Outline Bar, ruler, scroll bars, framed windows, Tile and Cascade.
- Watermarks, paragraph, page and column borders with fill styles, drop caps, hidden text, paragraph margins, the page numbering of 6.2 with chapters and volumes, counters, bar codes, Make It Fit, QuickFormat, envelopes, built-in label sheets, subdivided pages, booklets, double-sided printing, delay codes, balanced columns, the styles of 6.2.
- Tables with more than a hundred functions, named cells, number types, data fill, Point Mode and floating cells; cell, column and row formats; a table from text.
- The graphics box editor of 6.2, box styles, line, border and fill styles, the Equation Editor with its palettes, moving and sizing boxes with the mouse.
- **The merge of WordPerfect 6** (form files, data files and data tables, named fields, the Run Merge box) and **the macro language of WordPerfect 6** (macros are played, recorded, edited; 5.1 keystroke macros keep working and can be converted).
- QuickFinder (full-text search with or without an index), QuickList, templates, bookmarks, hypertext, QuickMark, QuickMenu, outline editing with collapsing.
- Help with Contents, Index, How Do I, Coaches, a tutorial and help inside every menu. Optional grammar checking through a local LanguageTool server (not yet tried against a real server).
- Old spreadsheets (Lotus 1-2-3, Quattro Pro, Excel 2 to 2003, DIF), old pictures (PCX, TIFF, TGA, CGM, WMF, HPGL, DXF, EPS previews) and more old word processors are read.
- Not included from 6.2: Grammatik, fax, sound clips, printer and screen drivers (the system does that work), its clip art and its own help texts, and a number of smaller options. The manual page *For WordPerfect 6 Users* has the full and exact list.

**The full manual is in the [wiki](../../wiki)** — start with *What Is New in Version 2*, *Two Interfaces, One Program* or *For WordPerfect 6 Users*. A shorter guide for 5.1 users that explains every new feature is included as `Guide - What Is New.docx` ([source](docs/GUIDE.md)).

## Building from source

Windows: requires Rust (stable) with the `x86_64-pc-windows-gnu` toolchain; it uses the toolchain's own bundled linker, so no Visual Studio or MSYS2 is needed.

Linux: Rust stable plus `pkg-config libx11-dev libxkbcommon-dev libwayland-dev` (Debian/Ubuntu names); `cargo build --release`.
macOS: Rust stable (Xcode command line tools); `cargo build --release`.

Every push is built and tested on all three systems by [the CI workflow](.github/workflows/ci.yml).

```
rustup toolchain install stable-x86_64-pc-windows-gnu
cargo +stable-x86_64-pc-windows-gnu build --release
cargo +stable-x86_64-pc-windows-gnu test
```

The program is `target/release/bsw51.exe`; it finds the dictionaries in `assets/` when run from the repository. `build.rs` embeds the icon (`assets/bsw51.ico`, made by `tools/make_icon.py`) and version information into the executable.

For automated testing the program has a headless mode that plays keys and dumps the screen:

```
bsw51.exe --config TESTDIR some.docx --keys "{Ctrl-F5}\"6\"" --dump screen.txt --png screen.png
```

Developer documentation: [architecture and conventions](docs/ARCHITECTURE.md), [file format notes](docs/formats/), [screen and key specification](docs/spec/), [open items](docs/TODO.md), [plan for right-to-left and CJK scripts](docs/HANDOFF-RTL-CJK.md).

## Releases

Creating a release on GitHub (Releases → Draft a new release, with a new tag such as `v1.0.1`), or pushing such a tag, runs [the release workflow](.github/workflows/release.yml): it runs the tests, builds `bsw51.exe` with that version number, converts the guide to .docx, packages program, dictionaries and licences for Windows, Linux and macOS and attaches the three packages to the release (creating the release if it does not exist yet). It can also be started by hand from the Actions tab.

```
git tag v1.0.1
git push origin v1.0.1
```

## Licence

The program's source code is released into the public domain ([The Unlicense](LICENSE)).

Bundled third-party data keeps its own licence; the licence texts are in the respective folders:

- spelling dictionaries (`assets/dict`) and hyphenation patterns (`assets/hyph`) from the LibreOffice dictionaries project — GPL / LGPL / MPL / BSD-style depending on the language;
- thesauri (`assets/thes`) — LGPL, and the WordNet licence for English;
- DejaVu Sans Mono font (`assets/fonts`) — Bitstream Vera / DejaVu licence;
- test documents in `tests/data` come from the test suites of open-source document-import projects (LibreOffice, libwpd, libmwaw and others) or were made for this project.

WordPerfect is a trademark of Corel Corporation. This project is not affiliated with or endorsed by Corel; the name is used only to describe compatibility.
