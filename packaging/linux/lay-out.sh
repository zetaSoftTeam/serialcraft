#!/usr/bin/env bash
# Lays a folder out as a Linux archive holds it: the program, install.sh, the entry of the menus, the
# icons and the licences. For a release, and for build.sh --install, which then runs that install.sh.
#
#   packaging/linux/lay-out.sh <program> <folder>
set -euo pipefail

if [ "$#" -ne 2 ]; then
    echo "usage: $0 <program> <folder>" >&2; exit 2
fi
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
mkdir -p "$2/icons"
cp "$1" "$2/serialcraft"
cp "$root/packaging/linux/install.sh" "$root/packaging/linux/serialcraft.desktop" "$root/LICENSE" \
    "$root/assets/licences/THIRD-PARTY-LICENSES.txt" "$2/"
cp "$root"/assets/linux/serialcraft-*.png "$2/icons/"
