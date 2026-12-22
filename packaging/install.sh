#!/bin/sh
# Installs Blue Screen Writer 51 on Linux: copies the program to its place and
# makes the menu entry (section Office), the commands and, if wanted, an icon
# on the desktop.  Run it from the unpacked folder:  ./install.sh
# It never touches settings or documents, and can be run again to update.

set -eu
umask 022

NAME="Blue Screen Writer 51"
MARK_SH="# made by install.sh of Blue Screen Writer 51"
MARK_DT="X-BSW51-Installer=yes"

usage() {
    cat <<'END'
Installs Blue Screen Writer 51.  Run it from the unpacked folder.

  ./install.sh                  for you only; no administrator rights needed
  sudo ./install.sh --system    for everybody on this computer, in /opt/bsw51

Options:
  --desktop, --no-desktop   with / without an icon on the desktop
                            (an icon that is there already stays)
  --with-62, --no-62        with / without a second menu entry that starts
                            in the 6.2 interface (--no-62 removes the one
                            an earlier run made)
  --documents               offer the program for Word, OpenDocument, RTF and
                            text files too, not only for WordPerfect files
                            (it may then open them by a double click)
  --help                    this text

What you do not say is asked.  Run it again at any time to update.
To remove the program: uninstall.sh (it is copied to the program's folder).
END
}

say() { printf '%s\n' "$*"; }
die() { printf '%s\n' "$@" >&2; exit 1; }

# ask QUESTION DEFAULT(y|n): only when somebody sits at the terminal
ask() {
    [ -t 0 ] && [ -t 1 ] || return 1
    if [ "$2" = y ]; then hint="(Y/n)"; else hint="(y/N)"; fi
    printf '%s %s ' "$1" "$hint"
    answer=
    read -r answer || true
    case "${answer:-$2}" in [Yy]*) return 0 ;; *) return 1 ;; esac
}

# has FILE MARK: is it a file this script made?
has() { [ -f "$1" ] && grep -qF -- "$2" "$1" 2>/dev/null; }

# A file of the same name that this script did not make is kept as NAME.old
keep_old() {
    if { [ -e "$1" ] || [ -L "$1" ]; } && ! has "$1" "$2"; then
        old="$1.old"
        n=2
        while [ -e "$old" ] || [ -L "$old" ]; do old="$1.old$n"; n=$((n + 1)); done
        mv "$1" "$old"
        say "  (there was one already; it is kept as $old)"
    fi
}

# put SOURCE TARGET MODE: a running program or an open file is no obstacle
put() {
    mkdir -p "${2%/*}"
    cp "$1" "$2.new"
    chmod "$3" "$2.new"
    mv -f "$2.new" "$2"
}

outside() { printf 'out:%s\n' "$1" >> "$LIST"; }

# drop FILE [MARK]: remove what an earlier run made (with its mark in it)
drop() {
    [ -f "$1" ] || return 0
    [ -z "${2:-}" ] || has "$1" "$2" || return 0
    if rm -f "$1" 2>/dev/null; then
        printf 'out:%s\n' "$1" >> "$TMP/gone"
        [ -z "${2:-}" ] || say "Removed:     $1"
    else
        say "Could not be removed: $1"
    fi
}

# a path as an argument of an Exec= line, and as a plain value
exec_path() { printf '%s' "$1" | sed -e 's/[\\"`$]/\\&/g' -e 's/\\/\\\\/g' -e 's/%/%%/g'; }
value_path() { printf '%s' "$1" | sed -e 's/\\/\\\\/g'; }

# desktop_entry NUMBER > file
desktop_entry() {
    if [ "$1" = 62 ]; then title="$NAME (6.2 interface)"; switch=" --like 62"; else title=$NAME; switch=; fi
    cat <<END
[Desktop Entry]
Type=Application
Name=$title
GenericName=Word Processor
Comment=Word processor with the WordPerfect for DOS experience
Exec="$(exec_path "$APP/bsw51")"$switch %f
Icon=$(value_path "$APP/bsw$1.png")
Terminal=false
StartupNotify=false
StartupWMClass=bsw51
Categories=Office;WordProcessor;
END
    if [ "$1" = 51 ]; then say "MimeType=$MIME"; fi
    say "$MARK_DT"
}

launcher() {
    if [ "$1" = 62 ]; then switch=" --like 62"; else switch=; fi
    say "#!/bin/sh"
    say "$MARK_SH"
    printf "exec '%s'%s \"\$@\"\n" "$(printf '%s' "$APP/bsw51" | sed "s/'/'\\\\''/g")" "$switch"
}

# A desktop asks "do you trust this file?" before it starts an icon that lies
# on it.  Each keeps the answer elsewhere; where one does not know a mark, the
# mark does nothing.
trust() {
    command -v gio >/dev/null 2>&1 || return 0
    gio set "$1" metadata::trusted true >/dev/null 2>&1 || true # GNOME, Ubuntu
    gio set "$1" metadata::trust true >/dev/null 2>&1 || true   # LXQt (Lubuntu)
    if command -v sha256sum >/dev/null 2>&1; then               # Xfce
        sum=$(sha256sum < "$1" | cut -d ' ' -f 1)
        gio set "$1" metadata::xfce-exe-checksum "$sum" >/dev/null 2>&1 || true
    fi
}

entry() {
    # menu entry, icon and command for 51 or 62
    say "Menu entry:  $APPS/bsw$1.desktop"
    mkdir -p "$APPS" "$BIN"
    keep_old "$APPS/bsw$1.desktop" "$MARK_DT"
    desktop_entry "$1" > "$TMP/entry"
    put "$TMP/entry" "$APPS/bsw$1.desktop" 755
    outside "$APPS/bsw$1.desktop"

    for size in 48 128 256; do
        if "$APP/bsw51" --icon-png "$TMP/icon.png" "$size" "$1" >/dev/null 2>&1; then
            put "$TMP/icon.png" "$ICONS/${size}x$size/apps/bsw$1.png" 644
            outside "$ICONS/${size}x$size/apps/bsw$1.png"
        fi
    done

    say "Command:     $BIN/bsw$1"
    keep_old "$BIN/bsw$1" "$MARK_SH"
    launcher "$1" > "$TMP/launcher"
    put "$TMP/launcher" "$BIN/bsw$1" 755
    outside "$BIN/bsw$1"
}

# An entry in the user's own menu folder goes before the one for everybody:
# the menu would go on starting that program, an older one perhaps.
own_entry_hint() {
    home=${HOME:-}
    if [ -n "${SUDO_USER:-}" ] && [ "$SUDO_USER" != root ]; then
        home=
        ! command -v getent >/dev/null 2>&1 || home=$(getent passwd "$SUDO_USER" | cut -d : -f 6) || home=
    fi
    [ -n "$home" ] && [ -f "$home/.local/share/applications/bsw51.desktop" ] || return 0
    say ""
    say "Note: there is also a menu entry for you only, and it hides the new one:"
    say "    $home/.local/share/applications/bsw51.desktop"
    if [ -f "$home/.local/opt/bsw51/installed-files.txt" ]; then
        say "It belongs to an installation in your home folder.  To remove that one,"
        say "type this without sudo (settings and documents stay):"
        say "    \"$home/.local/opt/bsw51/uninstall.sh\""
    else
        say "To use the new one, remove it; type this without sudo:"
        say "    rm \"$home/.local/share/applications/bsw51.desktop\""
    fi
}

shortcut() {
    say "On the desktop:  $DESK/bsw$1.desktop"
    keep_old "$DESK/bsw$1.desktop" "$MARK_DT"
    put "$APPS/bsw$1.desktop" "$DESK/bsw$1.desktop" 755
    trust "$DESK/bsw$1.desktop"
    outside "$DESK/bsw$1.desktop"
}

main() {
    system=no user=no desktop=ask with62=ask
    MIME="application/vnd.wordperfect;"
    for a in "$@"; do
        case $a in
            --system) system=yes ;;
            --user) user=yes ;;
            --desktop) desktop=yes ;;
            --no-desktop) desktop=no ;;
            --with-62) with62=yes ;;
            --no-62) with62=no ;;
            --documents) MIME="application/vnd.wordperfect;application/vnd.openxmlformats-officedocument.wordprocessingml.document;application/msword;application/rtf;application/vnd.oasis.opendocument.text;text/plain;" ;;
            -h | --help) usage; exit 0 ;;
            *) usage >&2; die "" "Unknown option: $a" ;;
        esac
    done

    SRC=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd -P)
    for f in bsw51 bsw51.png bsw62.png uninstall.sh dict thes hyph; do
        [ -e "$SRC/$f" ] || die "\"$f\" is missing in $SRC." "Unpack the whole archive and run install.sh from the unpacked folder."
    done

    if [ "$system" = yes ]; then
        [ "$(id -u)" = 0 ] || die "--system installs in /opt for everybody and needs administrator rights." \
            "Nothing was installed.  Run it like this:" "" "    sudo ./install.sh --system" "" \
            "Or leave --system out to install for yourself only, without such rights."
        APP=/opt/bsw51 BIN=/usr/local/bin DATA=/usr/share
    else
        if [ "$(id -u)" = 0 ] && [ "$user" = no ]; then
            die "You are running this as administrator (root).  Nothing was installed." "" \
                "    ./install.sh                  for yourself, without sudo" \
                "    sudo ./install.sh --system    for everybody, in /opt/bsw51" "" \
                "(If root is your own user on this computer: ./install.sh --user)"
        fi
        case ${HOME:-} in /*) ;; *) die "HOME does not name your home folder.  Nothing was installed." ;; esac
        DATA=${XDG_DATA_HOME:-}
        case $DATA in /*) ;; *) DATA=$HOME/.local/share ;; esac
        APP=$HOME/.local/opt/bsw51 BIN=$HOME/.local/bin
    fi
    case "$APP$DATA" in *"
"*) die "The name of the home folder has a line break in it.  Nothing was installed." ;; esac
    APPS=$DATA/applications ICONS=$DATA/icons/hicolor
    LIST=$APP/installed-files.txt

    TMP=$(mktemp -d)
    trap 'rm -rf "$TMP"' EXIT
    trap 'exit 1' HUP INT TERM

    mkdir -p "$APP"
    same=no
    [ "$(CDPATH='' cd -- "$APP" && pwd -P)" != "$SRC" ] || same=yes

    # does the program run here at all?  (writing an icon needs no window)
    cp "$SRC/bsw51" "$APP/bsw51.new"
    chmod 755 "$APP/bsw51.new"
    if ! "$APP/bsw51.new" --icon-png "$TMP/try.png" 48 51 >/dev/null 2>"$TMP/why" || [ ! -s "$TMP/try.png" ]; then
        rm -f "$APP/bsw51.new"
        rmdir "$APP" 2>/dev/null || true
        cat "$TMP/why" >&2
        die "" "The program does not run on this computer.  Nothing was installed." \
            "It needs a 64-bit PC (x86-64) and glibc 2.35 or newer" \
            "(Ubuntu 22.04, Debian 12, Fedora 36 or later, and similar)."
    fi

    say "Installing $NAME"
    say ""
    say "Program:     $APP"
    mv -f "$APP/bsw51.new" "$APP/bsw51"
    say "app:bsw51" >> "$LIST"
    (
        cd -- "$SRC"
        for f in dict thes hyph uninstall.sh bsw51.png bsw62.png "READ ME.txt" LICENSE.txt DejaVu-LICENSE.txt "Guide - What Is New.docx" "Guide - What Is New.md"; do
            [ ! -e "$f" ] || find "$f" -type f
        done
    ) > "$TMP/files"
    while IFS= read -r f; do
        mode=644
        [ "$f" != uninstall.sh ] || mode=755
        if [ "$same" = yes ]; then chmod "$mode" "$APP/$f"; else put "$SRC/$f" "$APP/$f" "$mode"; fi
        printf 'app:%s\n' "$f" >> "$LIST"
    done < "$TMP/files"
    # No WPM folder here: macros then go to the user's own settings folder,
    # which is not replaced by an update and can be written to under /opt too.
    # (One that already lies here with macros in it stays.)
    if [ -d "$APP/WPM" ] && [ "$(ls -A "$APP/WPM")" = README.txt ]; then
        rm -f "$APP/WPM/README.txt"
        rmdir "$APP/WPM"
    fi

    # what an earlier run made is renewed without asking
    [ "$with62" = no ] || ! has "$APPS/bsw62.desktop" "$MARK_DT" || with62=yes
    if [ "$with62" = ask ]; then
        with62=no
        ! ask "Add a second menu entry that starts in the 6.2 interface?" n || with62=yes
    fi
    entry 51
    : > "$TMP/gone"
    if [ "$with62" = no ]; then
        drop "$APPS/bsw62.desktop" "$MARK_DT"
        drop "$BIN/bsw62" "$MARK_SH"
        # (a picture has no mark in it: only one that an earlier run listed)
        for size in 48 128 256; do
            f=$ICONS/${size}x$size/apps/bsw62.png
            ! grep -qxF -- "out:$f" "$LIST" 2>/dev/null || drop "$f"
        done
    else
        entry 62
    fi

    if [ "$system" = no ]; then
        DESK=
        ! command -v xdg-user-dir >/dev/null 2>&1 || DESK=$(xdg-user-dir DESKTOP 2>/dev/null) || DESK=
        [ -n "$DESK" ] || DESK=$HOME/Desktop
        if [ ! -d "$DESK" ] || [ "${DESK%/}" = "${HOME%/}" ]; then
            [ "$desktop" != yes ] || say "No desktop folder was found, so no icon was put there."
            desktop=no
        fi
        [ "$with62" = yes ] || drop "$DESK/bsw62.desktop" "$MARK_DT"
        if [ "$desktop" = no ]; then
            for n in 51 62; do
                ! has "$DESK/bsw$n.desktop" "$MARK_DT" || say "The icon on the desktop stays; delete it if you do not want it: $DESK/bsw$n.desktop"
            done
        fi
        [ "$desktop" = no ] || ! has "$DESK/bsw51.desktop" "$MARK_DT" || desktop=yes
        if [ "$desktop" = ask ]; then
            desktop=no
            ! ask "Put an icon on the desktop too?" y || desktop=yes
        fi
        if [ "$desktop" = yes ]; then
            shortcut 51
            [ "$with62" = no ] || shortcut 62
        fi
    fi
    LC_ALL=C sort -u "$LIST" | grep -vxF -f "$TMP/gone" > "$TMP/list"
    put "$TMP/list" "$LIST" 644

    # tell the desktop (where these commands do not exist it looks by itself)
    ! command -v update-desktop-database >/dev/null 2>&1 || update-desktop-database -q "$APPS" >/dev/null 2>&1 || true
    touch "$ICONS" 2>/dev/null || true
    if [ -f "$ICONS/icon-theme.cache" ] && command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -q -f -t "$ICONS" >/dev/null 2>&1 || true
    fi

    say ""
    say "Done.  You find $NAME in the menu, under Office."
    say "(If it is not there yet, log out and in again.)"
    case ":$PATH:" in
        *":$BIN:"*) say "In a terminal the command is:  bsw51" ;;
        *) say "In a terminal the command is bsw51, usually after the next login; until then $BIN/bsw51" ;;
    esac
    if [ "$system" = yes ]; then
        [ "$desktop" != yes ] || say "" "With --system no icon is put on a desktop: that belongs to each user."
        say ""
        say "For an icon on your desktop, type this without sudo:"
        # shellcheck disable=SC2016
        say '    install -m 755 /usr/share/applications/bsw51.desktop "$(xdg-user-dir DESKTOP)"'
        own_entry_hint
    fi
    say ""
    # macros the user put into the unpacked folder
    if [ "$same" = no ] && [ -d "$SRC/WPM" ] && [ -n "$(find "$SRC/WPM" -type f ! -name README.txt)" ]; then
        say "Your own macros and keyboards in  $SRC/WPM  were not copied."
        say "Put them into the folder  .config/blue-screen-writer-51/WPM  in your home folder."
    elif [ "$same" = no ]; then
        say "The folder you unpacked is no longer needed."
    fi
    say "Your settings and documents were not touched."
    if [ "$system" = yes ]; then say "To remove the program:  sudo $APP/uninstall.sh"; else say "To remove the program:  \"$APP/uninstall.sh\""; fi
}

main "$@"
exit 0
