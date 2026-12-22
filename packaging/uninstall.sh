#!/bin/sh
# Removes what install.sh of Blue Screen Writer 51 has put on this computer,
# and nothing else: settings, macros and documents stay.

set -eu

MARK_SH="# made by install.sh of Blue Screen Writer 51"
MARK_DT="X-BSW51-Installer=yes"

say() { printf '%s\n' "$*"; }
die() { printf '%s\n' "$@" >&2; exit 1; }

# remove FILE: one that cannot be removed does not stop the rest
failed=no
remove() {
    rm -f "$1" 2>/dev/null && return 0
    say "Could not be removed: $1"
    failed=yes
    return 1
}

main() {
    HERE=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd -P)
    APP=${HOME:-}/.local/opt/bsw51
    # the copy in the program's folder removes that program
    [ ! -f "$HERE/installed-files.txt" ] || APP=$HERE
    for a in "$@"; do
        case $a in
            --system) APP=/opt/bsw51 ;;
            -h | --help)
                say "Removes Blue Screen Writer 51 as install.sh installed it."
                say ""
                say "  ./uninstall.sh                  the installation for you only"
                say "  sudo ./uninstall.sh --system    the one in /opt/bsw51"
                say ""
                say "Settings, macros and documents stay."
                exit 0
                ;;
            *) die "Unknown option: $a (--help shows what there is)" ;;
        esac
    done
    LIST=$APP/installed-files.txt
    if [ ! -f "$LIST" ]; then
        say "No installation made by install.sh was found in $APP."
        [ ! -f /opt/bsw51/installed-files.txt ] || say "There is one for everybody:  sudo /opt/bsw51/uninstall.sh"
        exit 1
    fi
    [ -w "$APP" ] || die "Removing $APP needs administrator rights.  Nothing was removed." "Run it like this:" "" "    sudo $APP/uninstall.sh"

    TMP=$(mktemp)
    trap 'rm -f "$TMP"' EXIT
    cp "$LIST" "$TMP"
    cd /
    REAL=$(CDPATH='' cd -- "$APP" && pwd -P)

    # menu entries, icons, commands: only files that are still install.sh's own
    while IFS= read -r line; do
        case $line in out:/*) f=${line#out:} ;; *) continue ;; esac
        [ -f "$f" ] || continue
        case ${f##*/} in
            bsw51.desktop | bsw62.desktop) grep -qF -- "$MARK_DT" "$f" || { say "Kept (not made by install.sh): $f"; continue; } ;;
            bsw51 | bsw62) grep -qF -- "$MARK_SH" "$f" || { say "Kept (not made by install.sh): $f"; continue; } ;;
            bsw51.png | bsw62.png)
                # (a picture has no mark in it: only where install.sh puts them)
                case ${f%/*} in
                    */../* | */./*) continue ;;
                    */icons/hicolor/48x48/apps | */icons/hicolor/128x128/apps | */icons/hicolor/256x256/apps) ;;
                    *) say "Kept (not made by install.sh): $f"; continue ;;
                esac
                ;;
            *) continue ;;
        esac
        remove "$f" || continue
        case $f in
            *.png) ;;
            *) say "Removed: $f" ;;
        esac
        case $f in
            */applications/bsw51.desktop)
                ! command -v update-desktop-database >/dev/null 2>&1 || update-desktop-database -q "${f%/*}" >/dev/null 2>&1 || true
                ;;
            */hicolor/*/apps/*.png)
                icons=${f%/*/apps/*}
                touch "$icons" 2>/dev/null || true
                if [ -f "$icons/icon-theme.cache" ] && command -v gtk-update-icon-cache >/dev/null 2>&1; then
                    gtk-update-icon-cache -q -f -t "$icons" >/dev/null 2>&1 || true
                fi
                ;;
        esac
    done < "$TMP"

    # the program itself
    while IFS= read -r line; do
        case $line in
            app:/* | *..*) continue ;;
            app:?*) f=$APP/${line#app:} ;;
            *) continue ;;
        esac
        # (a link in the way may lead out of the program's folder)
        dir=$(CDPATH='' cd -- "${f%/*}" 2>/dev/null && pwd -P) || continue
        case $dir/ in
            "$REAL"/*) remove "$f" || true ;;
            *) say "Kept (outside the program's folder): $f" ;;
        esac
    done < "$TMP"
    remove "$LIST" || true
    find "$APP" -depth -type d -exec rmdir {} \; 2>/dev/null || true
    if [ "$failed" = yes ]; then
        say ""
        say "Not everything could be removed; delete by hand what is named above."
        say "Your documents and settings are where they were."
        exit 1
    fi
    if [ -d "$APP" ]; then
        say "Removed: the program in $APP"
        say "Kept there, because install.sh did not put it there:"
        find "$APP" ! -type d
    else
        say "Removed: $APP"
    fi
    say ""
    say "Blue Screen Writer 51 is removed.  Your documents are where they were."
    say "Your settings, macros and revisions stay in the folder"
    say "    .config/blue-screen-writer-51"
    say "in your home folder; delete it yourself if you do not want them any more."
}

main "$@"
exit 0
