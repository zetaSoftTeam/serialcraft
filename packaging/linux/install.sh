#!/bin/sh
# Installs SerialCraft for this user from the folder this script is in, as a release archive lays it out:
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

# Takes away the program of this name, its entry and its icons; settings are elsewhere.
take_away() {
    rm -f "${bin:?}/${1:?}" "${apps:?}/${1:?}.desktop"
    for size in $sizes; do rm -f "${icons:?}/${size}x${size}/apps/${1:?}.png"; done
}

case "${1:-}" in
    "") ;;
    --uninstall)
        take_away serialcraft
        echo "SerialCraft removed from $bin, $apps and $icons"
        exit 0
        ;;
    *)
        echo "usage: $0 [--uninstall]" >&2
        exit 2
        ;;
esac

# What an installation under a former name left: RSC (0.2.1 and earlier), then zetaSerial. Only when
# its entry names this program: another one may be called rsc.
for former in rsc zetaserial; do
    if grep -qxF "Exec=$bin/$former" "$apps/$former.desktop" 2>/dev/null; then
        take_away "$former"
        echo "$former, its former name, removed; its settings are kept."
    fi
done

mkdir -p "$bin" "$apps"
cp "$here/serialcraft" "$bin/serialcraft"
chmod 755 "$bin/serialcraft"
# Its full path: ~/.local/bin is not always on the menus' PATH.
sed "s|^Exec=.*|Exec=$bin/serialcraft|" "$here/serialcraft.desktop" >"$apps/serialcraft.desktop"
for size in $sizes; do
    mkdir -p "$icons/${size}x${size}/apps"
    cp "$here/icons/serialcraft-$size.png" "$icons/${size}x${size}/apps/serialcraft.png"
done
# The menus see it at once where these tools are installed; at the next session otherwise.
if command -v update-desktop-database >/dev/null 2>&1; then update-desktop-database "$apps" || true; fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then gtk-update-icon-cache -q -t "$icons" || true; fi

echo "SerialCraft installed: $bin/serialcraft, in the menus as SerialCraft."
# Through X11, the window cannot open without this library. Said only when ldconfig can tell.
libraries=$(PATH="$PATH:/usr/sbin:/sbin" ldconfig -p 2>/dev/null) || libraries=""
case "$libraries" in
    "" | *libxkbcommon-x11.so.0*) ;;
    *)
        echo "On an X11 desktop and under WSL, SerialCraft also needs libxkbcommon-x11, not found here:"
        echo "    package libxkbcommon-x11-0 on Debian and Ubuntu, libxkbcommon-x11 on Fedora and Arch Linux"
        ;;
esac
echo "To open serial ports, be in their group, then log out and in again:"
echo "    sudo usermod -aG dialout \"\$USER\"    (uucp on Arch Linux)"
