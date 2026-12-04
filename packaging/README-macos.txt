Blue Screen Writer 51 for macOS
===============================

Drag "Blue Screen Writer 51.app" into Applications (or anywhere) and open
it.  It runs natively on Apple Silicon and Intel Macs (macOS 11 or newer).

First start: the app is not signed by Apple, so macOS refuses it ("cannot
be opened", "damaged" or "cannot check it for malicious software").
Before the first start:
  - open Terminal (Applications > Utilities), type   xattr -rc   and a
    space, drag the app into the Terminal window so that its path
    appears, and press Return.
That removes the mark macOS puts on downloaded files; it is needed once.
(After a refused start, System Settings > Privacy & Security may also
offer "Open Anyway" further down.  Right-clicking the app and choosing
Open no longer works on current macOS.)

Keys: the Option key is Alt.  For F1-F12 hold the fn key, or turn on
"Use F1, F2, etc. keys as standard function keys" in System Settings >
Keyboard.  Some function keys are used by macOS itself (Mission Control,
Show Desktop ...): switch those shortcuts off in System Settings >
Keyboard > Keyboard Shortcuts if you need the keys here.

Printing: Shift-F7 prints to any printer set up in System Settings; choose
one with S, Select Printer.  The last entry there, "macOS: PDF to Desktop",
saves a PDF on your Desktop instead.  Ctrl-F5, 3, 2 also saves a PDF.
If macOS asks whether the program may use your Desktop folder, allow it.

Registering as the default program (Setup 7) is Windows only.

Your macros (.WPM) and keyboards (.WPK) go into the WPM folder inside
~/Library/Application Support/Blue Screen Writer 51 ; settings, revisions
and recovery copies are in that folder too.  Shift-F1, 6, 8 opens it.

Two copies, 5.1 and 6.2: a copy of the app named "Blue Screen Writer 62"
starts like 6.2 (only for that session; settings are shared).  An icon
with 62 on it is in the app: right-click it, Show Package Contents,
Contents > Resources > bsw62.icns.  Open that in Preview, press Cmd-A and
Cmd-C, select the 62 copy, press Cmd-I and click the small icon at the top
left of the Info window, then Cmd-V.

WordPerfect 6.2: version 2 has nearly everything WordPerfect 6.2 for DOS
had.  In the 5.1 menus these are extra choices on letters (Shift-F1, 2, X
hides them).  Shift-F1, L "Work Like": choice 2 makes the program work like
6.2 (dialog boxes, 6.2 menu numbers, Ctrl-B/Ctrl-I/Ctrl-C/Ctrl-V, 6.x macro
recording); choice 1 brings everything back to 5.1.

Full manual: https://github.com/ScarylePoo/Blue-Screen-Writer-51/wiki
The program is public domain (Unlicense); dictionaries, thesauri,
hyphenation patterns and the font have their own licences in their folders.
