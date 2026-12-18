# Building from Source

This page is for people who want to build Blue Screen Writer 51 themselves or work on it. You do not need any of this to use the program; download it from the Releases page instead (see [Installation and Starting](Installation-and-Starting)).

The program is written in Rust. Its source code is public domain ([The Unlicense](https://unlicense.org)).

## Requirements

- **Rust** (stable), installed with [rustup](https://rustup.rs).
- The **`x86_64-pc-windows-gnu`** toolchain. It uses the toolchain's own bundled linker, so **no Visual Studio and no MSYS2** are needed. The program uses pure-Rust libraries only; no C compiler is required.

```
rustup toolchain install stable-x86_64-pc-windows-gnu
```

On **Linux**: Rust stable, a C compiler for linking (`build-essential`) and the windowing headers: `sudo apt-get install pkg-config libx11-dev libxkbcommon-dev libwayland-dev` (Debian/Ubuntu names; the automatic builds also install `libxrandr-dev libxi-dev libxcursor-dev`). On **macOS**: Rust stable and the Xcode command line tools. Then `cargo build --release` and `cargo test` as below; the program is `target/release/bsw51`.

## Building

From the repository folder:

```
cargo +stable-x86_64-pc-windows-gnu build --release
```

The program is then `target\release\bsw51.exe`. When run from the repository, it finds the dictionaries, thesauri and hyphenation patterns in `assets\`.

`build.rs` embeds the program icon (`assets\bsw51.ico`, made by `tools\make_icon.py`) and the version information into the executable.

A debug build (`cargo build`, without `--release`) is faster to compile and is written to `target\debug\bsw51.exe`.

### Building from WSL

The program is a Windows program. Under WSL (Windows Subsystem for Linux), run the **Windows** `cargo.exe` rather than a Linux cargo. The helper script `tools/cargo.sh` does this for the repository it lives in:

```
./tools/cargo.sh build -j 16
./tools/cargo.sh test -j 16
```

(Edit the path to `cargo.exe` in the script to match your Windows user folder.)

## Running the tests

```
cargo +stable-x86_64-pc-windows-gnu test
```

There are about 1,300 tests. Test documents are in `tests/data`. They come from the test suites of open-source document-import projects (LibreOffice, libwpd, libmwaw and others) or were made for this project.

## Headless test mode

For automated testing, the program can run without a window: it plays a list of keys, then writes the screen as text and/or as a picture.

```
bsw51.exe --config TESTDIR some.docx --keys "{Ctrl-F5}\"6\"" --dump screen.txt --png screen.png
```

| Option | Meaning |
|---|---|
| `--config DIR` | Use `DIR` for settings, history and recovery instead of `%APPDATA%\Blue Screen Writer 51`. **Always use this for tests**, so your real settings are not touched. |
| `--keys "…"` | The keys to play (see below). No window opens. |
| `--script FILE` | Read the keys from a file. No window opens. |
| `--dump FILE` | Write the final screen as text, plus the cursor position and the document's full code stream. |
| `--png FILE` | Write a screenshot of the final screen. |
| a file name | Open this document first. |

`--dump` and `--png` do something only together with `--keys` or `--script`. Without `--keys` or `--script` the program opens its normal window.

To test the 6.2 interface, put a file `settings.txt` with the line `interface=62` into the `--config` folder before the run. The line `show_extras=no` hides the WordPerfect 6 extras in the 5.1 menus.

**What a headless run does not do.** It never prints (the status line says what would have been printed), never reads the print queue, and opens no system dialog, link, shell or clipboard. Everything else happens for real: keys that save, copy or delete files do so. Use `--config` with a folder of its own, and save only into a folder for tests.

Key syntax: text in double quotes is typed as it is (`"Hello"`; a double quote itself cannot be typed this way); keys are written in braces, for example `{F6}`, `{Shift-F8}`, `{Alt-F4}`, `{Ctrl-Home}`, `{Enter}`, `{Tab}`, `{Left}`, `{Bksp}`, `{Del}`, `{Ins}`, `{Esc}`, `{Space}`, `{PgDn}`, `{Alt-=}`. Mouse actions: `{Click c,r}`, `{DClick c,r}`, `{TClick c,r}` (three clicks), `{QClick c,r}` (four), `{Drag c,r}`, `{Up c,r}`, `{Right c,r}`, `{Wheel n}` (column and row on the screen).

Remember that the standard keyboard is the **Alternate** keyboard: in scripts, `{F1}` is Help, `{Esc}` is Cancel and `{F3}` is Repeat.

## Other command-line options

| Option | Meaning |
|---|---|
| `bsw51.exe FILE` | Start and open `FILE`. If it does not exist, the new document gets that name. |
| `--config DIR` | Keep settings in `DIR` (also useful for a portable installation on a USB stick). |
| `--register` | Register the program for document file types (like Shift-F1, 7, 1, but without opening the Default apps window). |
| `--unregister` | Remove the registration. |
| `--icon-png FILE [SIZE]` | Write the program icon as a PNG image (standard size 1024). |
| `--like 51` or `--like 62` (also `--like=62`) | This session works like WordPerfect 5.1 or 6.2 throughout (the two presets of Work Like). Nothing of it is saved. A copy of the program named `bsw62`, or an app whose name ends in 62, starts like 6.2 without the switch. |
| `--recover FILE` | Open one recovery copy. The program uses this itself when it opens a recovered document in a window of its own. |
| `/m-NAME` | Plays the macro `NAME` (`NAME.WPM` in the macro folder or the current folder) when the program has started, as the `/m-` switch of WordPerfect 5.1 and 6.2: for example a daily reminder, `/m-REMINDER`. Macros of 5.1 and of 6.x both work. The macro starts once the questions of the start are answered (a copy to recover after a crash, …): its keys never answer them. If a copy was recovered after a crash, the macro is not played (the message line says so, after what the recovery said; play it with **Alt-F10**), so that it cannot change the recovered text. A key typed while the program starts, or another macro, never keeps it from playing. A `NAME` with a folder in it (`/m-dir/doc.txt`) is not a macro but a file to open. With several `/m-` the last one counts, so one on the command line wins over `startup.txt`. |
| `/ss=ROWS,COLUMNS` (or `--ss=ROWS,COLUMNS`) | A fixed text screen of that size, as the `/ss` switch of WordPerfect 5.1, for example `/ss=43,80`. At least 25 rows and 80 columns. |
| `/m-NAME` also as `--m-NAME` | The same start macro, written as the switches of Linux and macOS are. |
| `/saveto<format>` (or `--saveto<format>`, `--saveto=<format>`) | Opens the file given, and writes it in that format: `/savetodocx`, `/savetopdf`, `/savetoodt`, `/savetortf`, `/savetohtml`, `/savetotxt` (UTF-8), `/savetotxt1252`, `/savetotxt850`, `/savetotxt1251`, `/savetobsw`, `/savetowp5` (WordPerfect 5.1), `/savetowpd` (WordPerfect 6), `/savetofodt`, `/savetoott` (the formats of Save As). The new file is the old name with the new extension added: `letter.wp` gives `letter.wp.docx`, beside it. The switch decides the format, whatever the new file is called: `/savetodocx /out-b.rtf` writes a Word document named `b.rtf`. A start macro (`/m-NAME`) plays first, then the file is written. An existing file is never replaced without `/overwrite`. Without `/silent` the document then stays open in the window, and the message line says what was written. |
| `/silent` (or `--silent`) | No window: for a batch file. Needs `/m-NAME` or `/saveto<format>`. The program ends when the macro has ended (or left the program) and the file is written. See [Converting documents without a window](#converting-documents-without-a-window). |
| `/out-PATH` (or `--out=PATH`) | With `/saveto…`: write to this file, or into this folder (a folder that exists, or a name ending in `\` or `/`) under the name described above. |
| `/overwrite` (or `--overwrite`) | With `/saveto…`: replace a file that is already there. |
| `/timeout-SECONDS` (or `--timeout=SECONDS`) | With `/silent`: the longest a run may take (standard 120 seconds); then it stops with exit code 5. A whole number above 0; more than 86400 (a day) counts as a day. `0`, a negative number or text is a wrong switch (exit code 1). |
| `/log-FILE` (or `--log=FILE`) | Every message of the run is also added to this file, with the date and time. |

A file name on the command line without a folder (or with a relative one): in a run with `/silent` or a `/saveto…` switch it is taken from the folder the program was started in (the folder of the batch file or command prompt), not from the Documents folder of Location of Files; the same for `/out-` and `/log-`. When the program starts with its window (no `/silent`, no `/saveto…`), such a name is opened from the folder the program was started in if the file is there (`bsw51 letter.wp` typed in a folder opens the letter there); otherwise it is taken from the Documents folder of Location of Files, and if it exists nowhere a new, empty document gets that name in the Documents folder (so a shortcut `bsw51.exe LETTER.WP` opens and saves `LETTER.WP` in the Documents folder). A program started by a double-click gets full names anyway.

`--register` and `--unregister` work on Windows only. The `/ss` and `/m-` switches (and `--like=62`, in that form) can also stand in a file `startup.txt` in the settings folder (useful on a Mac, where a program is not easily started with switches). A macro name with spaces goes in quotation marks there: `/m-"DAILY NOTE"`.

## Converting documents without a window

With `/silent` the program opens no window: a batch file (or a shortcut) can convert documents or run a macro on them, and learns from the exit code whether it worked.

```
bsw51 letter.wp /silent /savetodocx
bsw51 letter.wp /silent /m-CLEANUP /savetodocx /out-C:\Converted\
```

The first writes `letter.wp.docx` beside `letter.wp`. The second plays the macro `CLEANUP` on the document first, then writes `C:\Converted\letter.wp.docx`.

**Several files.** Several file names can be given; each is opened, the macro plays on it, and it is written. With `/out-` several files need a folder. A run never replaces a file it has written itself: two documents of the same name (from two folders) into one `/out-` folder give the first file; the second is not written and reported (exit code 3), even with `/overwrite`.

**Folders.** Every name of the command line, and every name the macro uses without a folder (to open or save a file), is in the folder the run was started in (the current folder of the batch file), not in the Documents folder of Location of Files.

**A macro in a silent run** may do anything it does in the window, but nobody can answer it: a macro that stops at a question, a prompt, a box or `PAUSE`/`GETSTRING`/`CHAR` ends the run at once with exit code 4 and the text that was waiting on the screen. If it ends and leaves a question open, that is the same. A macro that ends inside a header, footer, note or the codes of a style: the editor of it is closed as **F7** closes it, the menus it was opened from (5.1: Format and Format: Page under a header) are left as **F7** leaves them in the window, and the whole document is saved (if it cannot be closed that way, exit code 4). A macro that ends in a menu it opened itself (not under such an editor) has not finished: exit code 4. A macro that leaves the program itself (5.1: **F7**, **N**, **Y**; 6.x: `ExitWordPerfect`) ends there, without a question: whatever follows in the macro is not played; a `/saveto…` then writes the document as the macro left it, and the run goes on with the next document (where the macro plays again from its start). `WAIT` is fine: the run waits. After the time limit (`/timeout-SECONDS`, standard 120) the run stops in any case, even in the middle of a long job.

**What a silent run does not do:** it writes no settings, no list of last opened files, no revision history, no recovery copies and no backup (`.bk!`) files; it uses an internal clipboard, not the one of the system; it prints nothing and opens no other program. A password-protected document is not opened (exit code 2): open it in the window. PDF is written by the program's own PDF writer.

**Exit codes**

| Code | Meaning |
|---|---|
| 0 | Done. Each file written is named on the normal output. |
| 1 | A switch is wrong (an unknown format, a time limit that is no number of seconds, `/silent` with nothing to do). |
| 2 | A document cannot be opened (not found, a folder, password-protected, not readable). |
| 3 | The new file cannot be written (it exists and `/overwrite` was not given, this run has written it already, its folder is missing, no permission). |
| 4 | The macro is not found, fails, or waits for an answer nobody can give. |
| 5 | The time limit was reached. |

Every problem is one line on the error output, starting with `bsw51:`. On Windows the program is a window program: a **batch file** waits for it and gets `%ERRORLEVEL%`, and its messages appear in the console window. Typed by hand at a command prompt, Windows does not wait for a window program: use `start /wait bsw51 …` there, or `/log-FILE`.

**Example: a batch file that converts every WordPerfect file of a folder to Word**

```bat
@echo off
rem convert.bat: every .wp file of this folder to .docx
for %%f in (*.wp) do (
    "C:\Programs\BSW51\bsw51.exe" "%%f" /silent /savetodocx /log-convert.log
    if errorlevel 1 echo %%f was not converted
)
```

**Example: a macro and a check of the result**

```bat
@echo off
"C:\Programs\BSW51\bsw51.exe" "report.wpd" /silent /m-FIXHEAD /savetopdf /out-C:\Out\report.pdf /overwrite /timeout-60
if errorlevel 5 (echo took too long & goto :eof)
if errorlevel 4 (echo the macro FIXHEAD did not finish & goto :eof)
if errorlevel 1 (echo not converted & goto :eof)
echo report.pdf written
```

On Linux and macOS a word starting with `/` is a path, so the switches are written with `--` there:

```sh
for f in *.wp; do bsw51 "$f" --silent --savetodocx || echo "$f not converted"; done
```

(The `/` forms are taken there too, as long as no file or folder of that name exists.) On Windows the same rule holds: a name such as `/savetoday.txt` is a file when that file exists (`\savetoday.txt` on the current drive), otherwise a switch.

## Making a release

Releases are built automatically by the GitHub Actions workflow `.github/workflows/release.yml`. It starts when:

- a release is created on GitHub (Releases, *Draft a new release*, with a new tag such as `v2.0.3`), or
- a tag starting with `v` is pushed:

```
git tag v2.0.3
git push origin v2.0.3
```

- or it is started by hand from the **Actions** tab (you type the version number).

The workflow builds three packages at the same time — Windows (zip), Linux x64 (tar.gz, built on Ubuntu 22.04) and macOS (a universal app for Apple Silicon and Intel, zipped) — and then attaches all three to the release. A **dry run** (tick *dry_run* when starting it by hand) only builds the packages; you can download them from the run's page.

The Windows part:

1. puts the version number into `Cargo.toml` (so it appears in the program's Windows properties);
2. installs the `stable-x86_64-pc-windows-gnu` toolchain;
3. runs the tests (`cargo test --release`);
4. builds `bsw51.exe` (`cargo build --release`);
5. packages the program, the `dict`, `thes` and `hyph` folders, an empty `WPM` folder, the licences and `READ ME.txt`;
6. converts `docs/GUIDE.md` into `Guide - What Is New.docx` using the program itself;
7. zips everything as `BlueScreenWriter51-<version>-windows-x64.zip`.

Linux and macOS do the same with `cargo build --release` (macOS twice, for `aarch64-apple-darwin` and `x86_64-apple-darwin`, joined with `lipo`, put into an `.app` bundle with its icon and an ad-hoc signature). A last job attaches the three packages to the release (creating the release if it does not exist yet).

Every push is also built and tested on all three systems by `.github/workflows/ci.yml`.

## Developer documentation

In the repository:

- `docs/ARCHITECTURE.md` — architecture and conventions (the document model, the layout pipeline, screens, keys, and the checklist for adding a new code);
- `docs/formats/` — notes on the file formats;
- `docs/spec/` — the screen, key, display and Reveal Codes specifications;
- `docs/TODO.md` — open items;
- `docs/HANDOFF-RTL-CJK.md` — the plan for right-to-left and Chinese/Japanese/Korean scripts.

One rule for contributors: text the user sees must call the program **Blue Screen Writer 51**, never by the name of the program it is modelled on. Old document formats may be called by their names (for example "WP 5.x files").

## Licences of bundled data

The program's own code is public domain. Bundled third-party data keeps its own licence; the licence texts are in the respective folders:

- spelling dictionaries (`assets/dict`) and hyphenation patterns (`assets/hyph`) from the LibreOffice dictionaries project — GPL, LGPL, MPL or BSD-style, depending on the language;
- thesauri (`assets/thes`) — LGPL, and the WordNet licence for English;
- DejaVu Sans Mono font (`assets/fonts`) — Bitstream Vera / DejaVu licence.
