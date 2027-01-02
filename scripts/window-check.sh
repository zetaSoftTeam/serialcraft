#!/usr/bin/env bash
# Opens SerialCraft's real window as after it was closed maximized, and checks that it opens so. Linux,
# through X11 (in a Wayland session too), whose window managers do not hear a window ask to be
# maximized before it shows. The Windows counterpart is window-check.ps1, which goes further.
#
#   ./scripts/window-check.sh                       the program of ./build.sh
#   ./scripts/window-check.sh --exe <serialcraft>   another one
#   ./scripts/window-check.sh --captures <folder>   then walks through it, light then dark, by the mouse: a
#                                                   simulated device connected, its curves, the profile's
#                                                   menu, the settings; each step captured, to be looked at
#
# It takes xdotool and xprop (packages xdotool and x11-utils), and a window manager; the captures,
# ImageMagick and Python too. The settings and the window's place are in a temporary folder: the
# user's are not read. The captures move the mouse: nobody works on that screen meanwhile.
#
# The walk clicks at places of a window of 1100 x 720 points, its size at the first start: a click that
# changes nothing on the screen stops it.
set -euo pipefail

# The tool's folder, above this one: build/ is there.
root=$(cd "$(dirname "$0")/.." && pwd)
# Ends with the code $1, saying why.
stop() {
    echo "$2" >&2
    exit "$1"
}

case "$(uname -m)" in aarch64) exe="$root/build/linux-arm64/serialcraft" ;; *) exe="$root/build/linux-x86/serialcraft" ;; esac
captures=""
while [ $# -gt 0 ]; do
    case "$1 $#" in
        "--exe "[!1]*) exe=$2 ;;
        "--captures "[!1]*) captures=$2 ;;
        *) stop 2 "usage: $0 [--exe <serialcraft>] [--captures <folder>]" ;;
    esac
    shift 2
done
[ -x "$exe" ] || stop 2 "No $exe: run ./build.sh first."
tools=(xdotool xprop)
[ -z "$captures" ] || tools+=(import compare python3)
for tool in "${tools[@]}"; do
    command -v "$tool" >/dev/null || stop 2 "$tool is not installed."
done

work=$(mktemp -d)
serialcraft=""
device=""
# Ends what this script started, and waits for it.
end() {
    for started in $serialcraft $device; do
        kill "$started" 2>/dev/null || true
        kill -CONT "$started" 2>/dev/null || true
        wait "$started" 2>/dev/null || true
    done
    serialcraft=""
    device=""
}
trap 'end; rm -rf "$work"' EXIT
mkdir "$work/serialcraft"
# Its place, as eframe writes it in app.ron: smaller than the screen, or SerialCraft would maximize it as
# one too high for it.
cat >"$work/serialcraft/app.ron" <<'RON'
{"window":"(inner_position_pixels:Some((x:200.0,y:228.0)),outer_position_pixels:Some((x:200.0,y:200.0)),fullscreen:false,maximized:true,inner_size_points:Some((x:1100.0,y:720.0)))"}
RON
echo '{"general":{},"check_at_start":false}' >"$work/settings.json"

# Starts SerialCraft on the settings $1, its data in the folder $2, and waits for its window.
open_window() {
    env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET XDG_DATA_HOME="$2" SERIALCRAFT_SETTINGS="$1" "$exe" 2>"$work/err" &
    serialcraft=$!
    window=""
    for _ in $(seq 150); do
        window=$(xdotool search --onlyvisible --pid "$serialcraft" 2>/dev/null | tail -n 1) || true
        [ -z "$window" ] || break
        kill -0 "$serialcraft" 2>/dev/null || break
        sleep 0.2
    done
    [ -n "$window" ] || stop 1 "No window of SerialCraft within 30 s: $(cat "$work/err")"
}

open_window "$work/settings.json" "$work"
# Past the first image, and the window manager's answer.
sleep 2
state=$(xprop -id "$window" _NET_WM_STATE)
echo "the opening of a maximized window: $(xdotool getwindowgeometry "$window" | tail -n 1 | xargs), $state"
case "$state" in
    *_NET_WM_STATE_MAXIMIZED_VERT*_NET_WM_STATE_MAXIMIZED_HORZ* | *_NET_WM_STATE_MAXIMIZED_HORZ*_NET_WM_STATE_MAXIMIZED_VERT*) ;;
    *) stop 1 "A window closed maximized does not open so." ;;
esac
end
[ -n "$captures" ] || exit 0

mkdir -p "$captures"
# Keeps the window as the step $1, which must not look as the step before it.
last=""
keep() {
    local picture="$captures/linux-$look-$1.png"
    import -window "$window" "$picture"
    if [ -n "$last" ] && compare -metric AE "$last" "$picture" null: 2>/dev/null; then
        stop 1 "The step $1 changed nothing on the screen."
    fi
    last=$picture
    echo "  -> $picture"
}
# Clicks at $1,$2 of the window, with the button $3, the left one by default, then leaves the pointer at the bottom.
press() {
    xdotool mousemove --window "$window" "$1" "$2" sleep 0.3 click "${3:-1}" sleep 0.8 mousemove --window "$window" 700 690 sleep 0.4
}
escape() { xdotool key Escape sleep 0.5; }

for look in light dark; do
    echo "== $look"
    last=""
    python3 -I "$root/scripts/fake-device.py" >"$work/port" &
    device=$!
    for _ in $(seq 50); do
        [ ! -s "$work/port" ] || break
        sleep 0.1
    done
    printf '{"general":{"plot":true,"plot_below":["hum"]},"profiles":[{"name":"GPS 9600","values":{"baud_rate":9600}}],"tabs":[{"port":"%s"}],"theme":"%s","language":"fr","check_at_start":false}\n' \
        "$(cat "$work/port")" "$look" >"$work/settings-$look.json"
    mkdir "$work/$look"
    open_window "$work/settings-$look.json" "$work/$look"
    xdotool windowactivate --sync "$window"
    sleep 2
    keep 1-ouverte
    press 1018 72
    sleep 5
    keep 2-connectee
    # Silent from there: what moves on the screen comes from the clicks alone.
    kill -STOP "$device"
    sleep 0.5
    last=""
    keep 2b-silence
    press 284 428
    keep 3-courbe-masquee
    press 969 428
    keep 4-pause
    press 705 72
    keep 5-profil
    escape
    press 400 250 3
    keep 6-clic-droit
    escape
    press 32 684
    keep 7-reglages
    press 180 412
    keep 8-profils
    kill -0 "$serialcraft" 2>/dev/null || stop 1 "SerialCraft ended on the way: $(cat "$work/err")"
    [ ! -s "$work/err" ] || cat "$work/err"
    end
done
