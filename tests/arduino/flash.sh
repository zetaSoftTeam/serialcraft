#!/usr/bin/env bash
# Flashes SerialCraft's test program onto a board, an Arduino Leonardo unless another is named. macOS and
# Linux; the Windows counterpart is flash.ps1.
#
#   tests/arduino/flash.sh --port /dev/cu.usbmodem1101 --keep <file.hex>   reads the program a Leonardo holds into a file
#   tests/arduino/flash.sh --port /dev/cu.usbmodem1101                     compiles and flashes serialcraft_test
#   tests/arduino/flash.sh --board esp32 --port /dev/cu.usbserial-0001     the same on an ESP32 (esp32s3, esp32c3...)
#   tests/arduino/flash.sh --board nucleo_f401re --port <port>             the same on a Nucleo, by the name printed on it
#   tests/arduino/flash.sh [--board <board>] --build-only                  compiles serialcraft_test, no board needed
#   ... --tools <folder>                                                   arduino-cli's folder, ~/.cache/serialcraft-arduino by default
#
# Flashing erases the program the board holds. The port must carry a USB vendor of the board named:
# 2341 for the Leonardo, a USB bridge's or Espressif's for an ESP32, the ST-Link's for a Nucleo; any
# other is refused. Under Linux, the group dialout may open the ports.
#
# arduino-cli is taken from <tools>/bin, else from the PATH, else under macOS from the Arduino IDE;
# this script never downloads it. Its data are kept in <tools>, with a configuration of their own:
# the board's core, at a pinned version, is installed there the first time (arduino:avr: some 50 MB
# downloaded; the ST one: some 360 MB; the ESP32 one: several GB installed), and the user's own
# Arduino folders are neither read nor written. The program is copied and compiled in a temporary
# folder.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
tools="${XDG_CACHE_HOME:-$HOME/.cache}/serialcraft-arduino"
board="leonardo"
indexes="https://espressif.github.io/arduino-esp32/package_esp32_index.json,https://github.com/stm32duino/BoardManagerFiles/raw/main/package_stmicroelectronics_index.json"
ide_cli="/Applications/Arduino IDE.app/Contents/Resources/app/lib/backend/resources/arduino-cli"
port=""
keep=""
build_only=0

usage() {
    echo "usage: $0 [--board <board>] --port <port> [--tools <folder>]" >&2
    echo "       $0 --port <port> --keep <file.hex> [--tools <folder>]" >&2
    echo "       $0 [--board <board>] --build-only [--tools <folder>]" >&2
    echo "boards: leonardo (by default), esp32, esp32s3, esp32c3..., nucleo_f401re, nucleo_f411re..." >&2
    exit 2
}

while [ $# -gt 0 ]; do
    case "$1" in
        --board)
            [ $# -ge 2 ] || usage
            board=$(printf '%s' "$2" | tr '[:upper:]' '[:lower:]'); shift 2
            ;;
        --port)
            [ $# -ge 2 ] || usage
            port=$2; shift 2
            ;;
        --keep)
            [ $# -ge 2 ] || usage
            keep=$2; shift 2
            ;;
        --tools)
            [ $# -ge 2 ] || usage
            tools=$2; shift 2
            ;;
        --build-only)
            build_only=1; shift
            ;;
        *) usage ;;
    esac
done
if [ "$build_only" = 1 ]; then
    [ -z "$port$keep" ] || usage
else
    [ -n "$port" ] || usage
fi

# The board's core, and the USB vendors its port may carry.
case "$board" in
    leonardo) core="arduino:avr@1.8.8" vendors="2341" ;;
    esp32*) core="esp32:esp32@3.3.12" vendors="10C4 1A86 0403 303A" ;; # CP210x, CH34x, FTDI, Espressif
    nucleo_*) core="STMicroelectronics:stm32@3.1.0" vendors="0483" ;;
    *) usage ;;
esac
if [ -n "$keep" ] && [ "$board" != leonardo ]; then
    echo "--keep reads a Leonardo only." >&2
    exit 2
fi

# arduino-cli: the folder's own, the PATH's, or the Arduino IDE's under macOS.
if [ -x "$tools/bin/arduino-cli" ]; then
    cli="$tools/bin/arduino-cli"
elif command -v arduino-cli >/dev/null 2>&1; then
    cli=$(command -v arduino-cli)
elif [ -x "$ide_cli" ]; then
    cli=$ide_cli
else
    echo "arduino-cli not found: install it (https://arduino.github.io/arduino-cli/latest/installation/)," >&2
    echo "or put it in $tools/bin." >&2
    exit 1
fi

# The Arduino tools for macOS are Intel programs: on Apple silicon, they need Rosetta 2.
if [ "$(uname -s)-$(uname -m)" = Darwin-arm64 ] && ! arch -x86_64 /usr/bin/true 2>/dev/null; then
    echo "The Arduino tools need Rosetta 2 on this Mac: softwareupdate --install-rosetta" >&2
    exit 1
fi

# A configuration of its own: neither the user's arduino-cli.yaml nor the user's folders.
config="$tools/arduino-cli.yaml"
mkdir -p "$tools"
if [ ! -f "$config" ]; then
    printf 'directories:\n  data: "%s"\n  downloads: "%s"\n  user: "%s"\n' \
        "$tools/data" "$tools/staging" "$tools/user" >"$config"
fi
arduino() { "$cli" --config-file "$config" --additional-urls "$indexes" "$@"; }

name=${core%@*}
hardware="$tools/data/packages/${name%:*}/hardware/${name#*:}/${core#*@}"
if [ ! -d "$hardware" ]; then
    echo "First run for this board: $core and its tools go into $tools."
    arduino core update-index
    arduino core install "$core"
fi

# The board as arduino-cli names it. A Nucleo is a part of a family, Nucleo_32, _64 or _144, read from
# its core; it is flashed through its ST-Link by the OpenOCD of the core.
case "$board" in
    nucleo_*)
        part=$(printf '%s' "$board" | tr '[:lower:]' '[:upper:]')
        family=$(sed -n "s/^\(Nucleo_[0-9]*\)\.menu\.pnum\.$part=.*/\1/p" "$hardware/boards.txt" | head -n 1)
        [ -n "$family" ] || {
            echo "$part: no such Nucleo in $core." >&2; exit 1
        }
        fqbn="$name:$family:pnum=$part,upload_method=OpenOCDSTLink"
        ;;
    *) fqbn="$name:$board" ;;
esac

work=$(mktemp -d "${TMPDIR:-/tmp}/serialcraft-test.XXXXXX")
trap 'rm -rf "$work"' EXIT

# The machine's serial ports, one a line: "<address> <vid>:<pid>", the USB identity in capitals,
# "none" for a port that is not USB.
ports() {
    arduino board list --json "$@" | python3 -I -c '
import json, sys
for found in json.load(sys.stdin).get("detected_ports", []):
    port = found.get("port", {})
    properties = port.get("properties", {})
    try:
        usb = "%04X:%04X" % (int(properties["vid"], 16), int(properties["pid"], 16))
    except (KeyError, ValueError):
        usb = "none"
    if port.get("address"):
        print(port["address"], usb)
'
}

if [ "$build_only" = 0 ]; then
    usb=$(ports | awk -v port="$port" '$1 == port { print $2 }')
    case " $vendors " in
        *" ${usb%%:*} "*) echo "$port : $board, USB $usb" ;;
        *)
            echo "$port carries no $board (USB '${usb:-none}'): refused." >&2
            echo "USB ports here:" >&2
            ports | awk '$2 != "none" { print "  " $1, $2 }' >&2
            exit 1
            ;;
    esac
    if [ ! -w "$port" ]; then
        echo "$port cannot be opened for writing: under Linux, join the group dialout" >&2
        echo "(sudo usermod -aG dialout \$USER), then log in again." >&2
        exit 1
    fi
fi

if [ -n "$keep" ]; then
    # The Leonardo's bootloader starts when its port is opened at 1200 bauds and closed, on a port of
    # its own (USB 2341:0036), for 8 seconds.
    case "$(uname -s)" in
        Darwin) stty -f "$port" 1200 ;;
        *) stty -F "$port" 1200 ;;
    esac
    boot=""
    start=$SECONDS
    while [ -z "$boot" ] && [ $((SECONDS - start)) -lt 10 ]; do
        boot=$(ports --discovery-timeout 500ms | awk '$2 == "2341:0036" { print $1; exit }')
    done
    [ -n "$boot" ] || {
        echo "No bootloader port within 10 s." >&2; exit 1
    }
    echo "bootloader on $boot"
    avrdude=$(find "$tools/data/packages/arduino/tools/avrdude" -type f -path '*/bin/avrdude' | head -n 1)
    conf=$(find "$tools/data/packages/arduino/tools/avrdude" -type f -name avrdude.conf | head -n 1)
    "$avrdude" -C "$conf" -p atmega32u4 -c avr109 -P "$boot" -b 57600 -D -U "flash:r:$work/kept.hex:i"
    cp "$work/kept.hex" "$keep"
    echo "kept: $keep ($(wc -c <"$keep" | tr -d ' ') bytes)"
    exit 0
fi

mkdir -p "$work/serialcraft_test"
cp "$here/serialcraft_test/"* "$work/serialcraft_test/"
arduino compile --fqbn "$fqbn" --build-path "$work/build" "$work/serialcraft_test"
if [ "$build_only" = 1 ]; then
    echo "serialcraft_test compiled for $board: the tools work."
    exit 0
fi
arduino upload -p "$port" --fqbn "$fqbn" --input-dir "$work/build" "$work/serialcraft_test"
echo "serialcraft_test flashed on $port ($board)"
