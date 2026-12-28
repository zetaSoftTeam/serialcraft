#!/bin/sh
# Installs zetaSerial for this user from the folder this script is in, as a release archive lays it out:
# the program in ~/.local/bin, its entry in the menus, its icon in every size. No root needed.
#
#   ./install.sh               install, or install again over an earlier version
#   ./install.sh --uninstall   take those files away again
set -eu

here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
bin="$HOME/.local/bin"
apps="$HOME/.local/share/applications"
icons="$HOME/.local/share/icons/hicolor"
sizes="16 24 32 48 64 128 256"

case "${1:-}" in
    "") ;;
    --uninstall)
        rm -f "$bin/zetaserial" "$apps/zetaserial.desktop"
        for size in $sizes; do rm -f "$icons/${size}x${size}/apps/zetaserial.png"; done
        echo "zetaSerial removed from $bin, $apps and $icons"
        exit 0
        ;;
    *)
        echo "usage: $0 [--uninstall]" >&2
        exit 2
        ;;
esac

# What an installation under the former name, RSC, left (0.2.1 and earlier). Only when its entry
# names this program: another one may be called rsc.
if grep -qxF "Exec=$bin/rsc" "$apps/rsc.desktop" 2>/dev/null; then
    rm -f "$bin/rsc" "$apps/rsc.desktop"
    for size in $sizes; do rm -f "$icons/${size}x${size}/apps/rsc.png"; done
    echo "RSC, its former name, removed; its settings are kept."
fi

mkdir -p "$bin" "$apps"
cp "$here/zetaserial" "$bin/zetaserial"
chmod 755 "$bin/zetaserial"
# Its full path: ~/.local/bin is not always on the menus' PATH.
sed "s|^Exec=.*|Exec=$bin/zetaserial|" "$here/zetaserial.desktop" >"$apps/zetaserial.desktop"
for size in $sizes; do
    mkdir -p "$icons/${size}x${size}/apps"
    cp "$here/icons/zetaserial-$size.png" "$icons/${size}x${size}/apps/zetaserial.png"
done
# The menus see it at once where these tools are installed; at the next session otherwise.
if command -v update-desktop-database >/dev/null 2>&1; then update-desktop-database "$apps" || true; fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then gtk-update-icon-cache -q -t "$icons" || true; fi

echo "zetaSerial installed: $bin/zetaserial, in the menus as zetaSerial."
echo "To open serial ports, be in their group, then log out and in again:"
echo "    sudo usermod -aG dialout \"\$USER\"    (uucp on Arch Linux)"
