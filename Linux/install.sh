#!/bin/sh
# Installs the released Linux app, its desktop entry, and icons for the current user.
# PREFIX overrides the default ~/.local. Settings and downloads are never changed.
set -eu

id=com.milescoviello.jellymc
prefix=${PREFIX:-$HOME/.local}
root=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
sizes='64 128 256 512'
applications="$prefix/share/applications"
icons="$prefix/share/icons/hicolor"

refresh() {
    if command -v update-desktop-database >/dev/null && [ -d "$applications" ]; then
        update-desktop-database -q "$applications" 2>/dev/null || true
    fi
    [ ! -d "$icons" ] || touch "$icons"
}

case "$#:${1:-}" in
    0:) ;;
    1:--update|1:--check)
        if [ "$1" = --update ]; then
            PREFIX="$prefix" sh "$root/jellymc-update"
            install -m 755 "$root/jellymc-update" "$prefix/bin/jellymc-update"
        else
            PREFIX="$prefix" sh "$root/jellymc-update" --check
        fi
        exit 0
        ;;
    1:--uninstall)
        rm -f -- "$prefix/bin/jellymc" "$prefix/bin/jellymc-update" "$applications/$id.desktop"
        for size in $sizes; do rm -f -- "$icons/${size}x$size/apps/$id.png"; done
        refresh
        printf 'Removed the application; settings and downloads are unchanged.\n'
        exit 0
        ;;
    1:--help|1:-h)
        printf 'Usage: Linux/install.sh [--update | --check | --uninstall]\n'
        exit 0
        ;;
    *) printf 'Usage: Linux/install.sh [--update | --check | --uninstall]\n' >&2; exit 2 ;;
esac

PREFIX="$prefix" sh "$root/jellymc-update"
install -m 755 "$root/jellymc-update" "$prefix/bin/jellymc-update"
mkdir -p -- "$applications"
escaped=$(printf '%s' "$prefix/bin/jellymc" | sed 's/["\\`$]/\\&/g;s/[&|\\]/\\&/g')
sed "s|^Exec=jellymc$|Exec=\"$escaped\"|" "$root/Resources/$id.desktop" > "$applications/$id.desktop"
for size in $sizes; do
    install -Dm644 "$root/Resources/icons/hicolor/${size}x$size/apps/$id.png" "$icons/${size}x$size/apps/$id.png"
done
refresh
printf 'Update with jellymc-update.\n'
