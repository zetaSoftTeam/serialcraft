#!/usr/bin/env bash
# Opens SerialCraft's real window under macOS, light then dark, checks that the system shows it under its
# name, and captures the screen, to be looked at. Made for the machines of GitHub: on a Mac of one's own,
# the terminal needs the right to control the computer and the one to record the screen.
#
#   ./scripts/window-check-macos.sh <folder>    the program of ./build.sh, its captures into <folder>
#
# The settings and the window's place are in a temporary folder: the user's are not read.
set -euo pipefail

# The tool's folder, above this one: build/ is there.
root=$(cd "$(dirname "$0")/.." && pwd)
# Ends with the code $1, saying why.
stop() {
    echo "$2" >&2
    exit "$1"
}

exe="$root/build/macos/SerialCraft.app/Contents/MacOS/serialcraft"
[ $# -eq 1 ] || stop 2 "usage: $0 <folder>"
[ -x "$exe" ] || stop 2 "No $exe: run ./build.sh first."
captures=$1
mkdir -p "$captures"

work=$(mktemp -d)
serialcraft=""
end() {
    [ -z "$serialcraft" ] || kill "$serialcraft" 2>/dev/null || true
    [ -z "$serialcraft" ] || wait "$serialcraft" 2>/dev/null || true
    serialcraft=""
}
trap 'end; rm -rf "$work"' EXIT

for look in light dark; do
    printf '{"general":{},"theme":"%s","language":"fr","check_at_start":false}\n' "$look" >"$work/settings.json"
    mkdir "$work/$look"
    HOME="$work/$look" SERIALCRAFT_SETTINGS="$work/settings.json" "$exe" 2>"$work/err" &
    serialcraft=$!
    shown=""
    for _ in $(seq 60); do
        shown=$(osascript -e "tell application \"System Events\" to get name of window 1 of (first process whose unix id is $serialcraft)" 2>"$work/asked") || true
        [ "$shown" != SerialCraft ] || break
        kill -0 "$serialcraft" 2>/dev/null || break
        sleep 0.5
    done
    [ "$shown" = SerialCraft ] || stop 1 "No window of SerialCraft within 30 s: '$shown' $(cat "$work/err" "$work/asked")"
    # Past the first image, and macOS's animation.
    sleep 2
    screencapture -x "$captures/macos-$look.png"
    kill -0 "$serialcraft" 2>/dev/null || stop 1 "SerialCraft ended by itself: $(cat "$work/err")"
    echo "$look: window '$shown' -> $captures/macos-$look.png"
    end
done
