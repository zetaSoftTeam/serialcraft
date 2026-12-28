#!/usr/bin/env bash
# Builds SerialCraft in release and copies it into build/. Linux and macOS; the Windows counterpart is
# build.ps1, whose serialcraft.exe carries its icon.
#
#   ./build.sh                build for this machine: build/linux-x86/serialcraft or build/linux-arm64/serialcraft
#                             under Linux, build/macos/SerialCraft.app under macOS (with its icon)
#   ./build.sh --run          then start it
#   ./build.sh --install      Linux: then install it for this user, its icon in the menus and on its
#                             window: ~/.local/bin/serialcraft, ~/.local/share/applications/serialcraft.desktop,
#                             ~/.local/share/icons/hicolor/<size>/apps/serialcraft.png
#   ./build.sh --uninstall    Linux: take those files away again (nothing is built)
#   ./build.sh --linux-arm64  for a 64-bit ARM Linux (Raspberry Pi OS 64-bit, Debian 11 and later),
#                             into build/linux-arm64/serialcraft, from a Linux x86-64 machine
#   ./build.sh --linux-x86    for a 64-bit x86 Linux older than this machine's (Ubuntu 20.04, Debian
#                             11 and later), into build/linux-x86/serialcraft: the one to hand out
#
# These two builds need: rustup target add aarch64-unknown-linux-gnu (ARM only), cargo install
# cargo-zigbuild, and zig (`pip install ziglang` in a venv; ZIG names its binary).
# They ask for glibc 2.31 at most; the build for this machine asks for its own glibc.
# Cargo's target directory stays out of the folder: scripts/verify.sh --build-folder names it.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(bash "$here/scripts/verify.sh" --build-folder)}"
export CARGO_TARGET_DIR

usage() {
    echo "usage: $0 [--run | --install | --uninstall | --linux-arm64 | --linux-x86]" >&2; exit 2
}
run=false
# The target of a build with zig, for an older glibc; empty for this machine's.
zig_target=""
install=false
uninstall=false
# ${1+"$@"}: no argument is not an unbound variable under bash 3.2 (macOS).
for arg in ${1+"$@"}; do
    case "$arg" in
        --run) run=true ;;
        --linux-arm64) zig_target=aarch64-unknown-linux-gnu ;;
        --linux-x86) zig_target=x86_64-unknown-linux-gnu ;;
        --install) install=true ;;
        --uninstall) uninstall=true ;;
        *) usage ;;
    esac
done
if [ "$#" -gt 1 ]; then usage; fi

system="$(uname -s)"
if "$install" || "$uninstall"; then
    [ "$system" = Linux ] || {
        echo "--install and --uninstall: under Linux only" >&2; exit 1
    }
fi

if "$uninstall"; then exec "$here/packaging/linux/install.sh" --uninstall; fi

if [ -n "$zig_target" ]; then
    target="$zig_target"
    case "$target" in
        aarch64-*) out="$here/build/linux-arm64" ;;
        *) out="$here/build/linux-x86" ;;
    esac
    command -v cargo-zigbuild >/dev/null || {
        echo "cargo-zigbuild is missing: cargo install cargo-zigbuild" >&2; exit 1
    }
    # Read whole before the search: under pipefail, grep -q may stop first and fail the pipe.
    installed="$(rustup target list --installed)"
    grep -qx "$target" <<<"$installed" || {
        echo "target missing: rustup target add $target" >&2; exit 1
    }
    # cargo-zigbuild finds zig on PATH, or through CARGO_ZIGBUILD_ZIG_PATH.
    if [ -n "${ZIG:-}" ]; then export CARGO_ZIGBUILD_ZIG_PATH="$ZIG"; fi
    cargo zigbuild --release --manifest-path "$here/Cargo.toml" --target "$target.2.31"
    mkdir -p "$out"
    cp "$CARGO_TARGET_DIR/$target/release/serialcraft" "$out/serialcraft"
    echo "-> $out/serialcraft"
    exit 0
fi

cargo build --release --manifest-path "$here/Cargo.toml"
case "$system-$(uname -m)" in
    Linux-x86_64) out="$here/build/linux-x86" ;;
    Linux-aarch64 | Linux-arm64) out="$here/build/linux-arm64" ;;
    Darwin-*) out="$here/build/macos" ;;
    *) out="$here/build/$system-$(uname -m)" ;;
esac
mkdir -p "$out"

if [ "$system" = Darwin ]; then
    # An application of its own: its icon in the Finder and the Dock, its name in the menu bar.
    app="$out/SerialCraft.app"
    rm -rf "$app"
    mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
    cp "$CARGO_TARGET_DIR/release/serialcraft" "$app/Contents/MacOS/serialcraft"
    cp "$here/assets/serialcraft.icns" "$app/Contents/Resources/serialcraft.icns"
    version="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$here/Cargo.toml" | head -n 1)"
    sed "s|@VERSION@|$version|" "$here/packaging/macos/Info.plist.in" >"$app/Contents/Info.plist"
    # Signed ad hoc, which costs nothing: an application with no signature at all is said
    # "damaged" once downloaded, one signed ad hoc comes from "an unidentified developer".
    codesign --force --deep --sign - "$app"
    echo "-> $app"
    if "$run"; then open "$app"; fi
    exit 0
fi

cp "$CARGO_TARGET_DIR/release/serialcraft" "$out/serialcraft"
echo "-> $out/serialcraft"

if "$install"; then
    # As a release's archive is installed: laid out the same way, then by the same script.
    "$here/packaging/linux/lay-out.sh" "$out/serialcraft" "$CARGO_TARGET_DIR/install"
    "$CARGO_TARGET_DIR/install/install.sh"
fi

if "$run"; then
    "$out/serialcraft" &
fi
