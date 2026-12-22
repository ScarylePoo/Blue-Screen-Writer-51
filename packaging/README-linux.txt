Blue Screen Writer 51 for Linux
===============================

Unpack the archive anywhere, open a terminal in that place and type:

    cd "Blue Screen Writer 51"
    ./install.sh

This puts the program in its place in your home folder (~/.local/opt/bsw51),
makes a menu entry under Office and, if you say yes, an icon on the desktop
and a second menu entry that starts in the 6.2 interface.  No administrator
rights are needed.  To install for everybody, in /opt/bsw51:

    sudo ./install.sh --system

./install.sh --help shows the other choices.  To update, unpack the new
version and run its install.sh again.  To remove the program, run
~/.local/opt/bsw51/uninstall.sh (or: sudo /opt/bsw51/uninstall.sh).
./install.sh --no-62 takes a 6.2 entry away again.
Settings, macros and documents are not touched by either script.  After
installing, your own macros (.WPM) and keyboards (.WPK) belong in
~/.config/blue-screen-writer-51/WPM

Without installing: start ./bsw51 (or: ./bsw51 "My Letter.docx") in the
unpacked folder, and keep dict, thes, hyph and WPM next to it.  It runs on
X11 and Wayland desktops (64-bit, glibc 2.35 or newer: Ubuntu 22.04,
Debian 12, Fedora 36 and later, and similar).

Menu entry by hand, instead of install.sh: edit bsw51.desktop (put the full
path of this folder into the Exec= and Icon= lines), copy it to
~/.local/share/applications/ and make it executable.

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
hides them).  Shift-F1, O "Work Like": choice 2 makes the program work like
6.2 (dialog boxes, 6.2 menu numbers, Ctrl-B/Ctrl-I/Ctrl-C/Ctrl-V, 6.x macro
recording); choice 1 brings everything back to 5.1.
Two launchers, 5.1 and 6.2: ./install.sh --with-62 makes both.
By hand: one with  --like 62  after the program name
starts like 6.2 for that session only; bsw62.png is its icon.

Settings, revisions and recovery copies: ~/.config/blue-screen-writer-51

Full manual: https://github.com/ScarylePoo/Blue-Screen-Writer-51/wiki
The program is public domain (Unlicense); dictionaries, thesauri,
hyphenation patterns and the font have their own licences in their folders.
