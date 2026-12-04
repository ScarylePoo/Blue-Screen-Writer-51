Blue Screen Writer 51 for Linux
===============================

Unpack the archive anywhere and start the program:

    cd "Blue Screen Writer 51"
    ./bsw51                (or:  ./bsw51 "My Letter.docx")

Keep the folders dict, thes, hyph and WPM next to the program.  It runs on
X11 and Wayland desktops (64-bit, glibc 2.35 or newer: Ubuntu 22.04,
Debian 12, Fedora 36 and later, and similar).

Menu entry (optional): edit bsw51.desktop (put the full path of this folder
into the Exec= and Icon= lines) and copy it to ~/.local/share/applications/

The keys are the same as on Windows: F1 Help, Esc Cancel, F3 Repeat
(Alternate keyboard), Alt-F4 Block, F11 Reveal Codes, Ctrl-Z Undo ...
If your desktop uses a function key or Alt-key for itself (for example
Alt-F4 = close window, Alt-F7 = move window), switch that shortcut off in
the desktop's keyboard settings.

Printing: Shift-F7 prints through CUPS (the lp command) to any printer
set up on your system; choose one with S, Select Printer.  The entry
"PDF file (no printer)" there saves a PDF instead, and Ctrl-F5, 3, 2 saves
a PDF with the program's own PDF writer.  Printing has not been tested on
a real Linux system yet: if it fails, save a PDF and print that.
Registering as the default program (Setup 7) is Windows only.

WordPerfect 6.2: version 2 has nearly everything WordPerfect 6.2 for DOS
had.  In the 5.1 menus these are extra choices on letters (Shift-F1, 2, X
hides them).  Shift-F1, L "Work Like": choice 2 makes the program work like
6.2 (dialog boxes, 6.2 menu numbers, Ctrl-B/Ctrl-I/Ctrl-C/Ctrl-V, 6.x macro
recording); choice 1 brings everything back to 5.1.
Two launchers, 5.1 and 6.2: one with  --like 62  after the program name
starts like 6.2 for that session only; bsw62.png is its icon.

Settings, revisions and recovery copies: ~/.config/blue-screen-writer-51

Full manual: https://github.com/ScarylePoo/Blue-Screen-Writer-51/wiki
The program is public domain (Unlicense); dictionaries, thesauri,
hyphenation patterns and the font have their own licences in their folders.
