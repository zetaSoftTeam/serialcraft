#!/usr/bin/env bash
# Opens SerialCraft's real window as after it was closed maximized, and checks that it opens so. Linux,
# through X11 (in a Wayland session too), whose window managers do not hear a window ask to be
# maximized before it shows. The Windows counterpart is window-check.ps1, which goes further.
#
#   ./scripts/window-check.sh                      the program of ./build.sh
#   ./scripts/window-check.sh --exe <serialcraft>  another one
#
# It takes xdotool and xprop (packages xdotool and x11-utils), and a window manager. The settings and
# the window's place are in a temporary folder: the user's are not read.
set -euo pipefail

# The tool's folder, above this one: build/ is there.
root=$(cd "$(dirname "$0")/.." && pwd)
# Ends with the code $1, saying why.
stop() {
    echo "$2" >&2
    exit "$1"
}

case "$(uname -m)" in aarch64) exe="$root/build/linux-arm64/serialcraft" ;; *) exe="$root/build/linux-x86/serialcraft" ;; esac
if [ $# -eq 2 ] && [ "$1" = --exe ]; then
    exe=$2
elif [ $# -ne 0 ]; then
    stop 2 "usage: $0 [--exe <serialcraft>]"
fi
[ -x "$exe" ] || stop 2 "No $exe: run ./build.sh first."
for tool in xdotool xprop; do
    command -v "$tool" >/dev/null || stop 2 "$tool is not installed."
done

work=$(mktemp -d)
serialcraft=""
trap '[ -z "$serialcraft" ] || kill "$serialcraft" 2>/dev/null || true; rm -rf "$work"' EXIT
mkdir "$work/serialcraft"
# Its place, as eframe writes it in app.ron: smaller than the screen, or SerialCraft would maximize it as
# one too high for it.
cat >"$work/serialcraft/app.ron" <<'RON'
{"window":"(inner_position_pixels:Some((x:200.0,y:228.0)),outer_position_pixels:Some((x:200.0,y:200.0)),fullscreen:false,maximized:true,inner_size_points:Some((x:1100.0,y:720.0)))"}
RON
echo '{"general":{},"check_at_start":false}' >"$work/settings.json"

env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET XDG_DATA_HOME="$work" SERIALCRAFT_SETTINGS="$work/settings.json" "$exe" 2>"$work/err" &
serialcraft=$!
window=""
for _ in $(seq 150); do
    window=$(xdotool search --onlyvisible --pid "$serialcraft" 2>/dev/null | tail -n 1) || true
    [ -z "$window" ] || break
    kill -0 "$serialcraft" 2>/dev/null || break
    sleep 0.2
done
[ -n "$window" ] || stop 1 "No window of SerialCraft within 30 s: $(cat "$work/err")"
# Past the first image, and the window manager's answer.
sleep 2
state=$(xprop -id "$window" _NET_WM_STATE)
echo "the opening of a maximized window: $(xdotool getwindowgeometry "$window" | tail -n 1 | xargs), $state"
case "$state" in
    *_NET_WM_STATE_MAXIMIZED_VERT*_NET_WM_STATE_MAXIMIZED_HORZ* | *_NET_WM_STATE_MAXIMIZED_HORZ*_NET_WM_STATE_MAXIMIZED_VERT*) ;;
    *) stop 1 "A window closed maximized does not open so." ;;
esac
