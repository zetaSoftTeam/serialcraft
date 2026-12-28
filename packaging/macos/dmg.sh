#!/usr/bin/env bash
# Makes the disk image of a release: SerialCraft.app, a link to Applications to drop it on, and the
# licences. macOS only (hdiutil).
#
#   packaging/macos/dmg.sh <SerialCraft.app> <file.dmg>
set -euo pipefail

if [ "$#" -ne 2 ]; then
    echo "usage: $0 <SerialCraft.app> <file.dmg>" >&2; exit 2
fi
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
work="$(mktemp -d)"
# mktemp keeps its folder to one user; the root of the image is for all.
chmod 755 "$work"
trap 'rm -rf "${work:?}"' EXIT
# ditto keeps the application's signature and rights.
ditto "$1" "$work/SerialCraft.app"
ln -s /Applications "$work/Applications"
cp "$root/LICENSE" "$root/assets/licences/THIRD-PARTY-LICENSES.txt" "$work/"
hdiutil create -quiet -volname SerialCraft -srcfolder "$work" -fs HFS+ -format UDZO -ov "$2"
hdiutil verify -quiet "$2"
echo "-> $2"
