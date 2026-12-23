#!/bin/sh
# Downloads the parts of Path of Building for PoE2 that the app runs, into ./pob.
set -e
COMMIT=4ca8cb203a5220c38c9be970bf7124c62391b790 # version 0.27.0
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
curl -fsSL "https://codeload.github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2/tar.gz/$COMMIT" |
  tar -xz -C "$tmp" --strip-components=1 --wildcards '*/LICENSE.md' '*/src' '*/runtime/lua'
# Pictures and data export tools are not needed to do the maths.
rm -rf "$tmp/src/Assets" "$tmp/src/Export"
find "$tmp" -type f \( -name '*.zst' -o -name '*.png' -o -name '*.jpg' \) -delete
rm -rf pob
mkdir -p pob/runtime
cp "$tmp/LICENSE.md" pob/
cp -r "$tmp/src" pob/src
cp -r "$tmp/runtime/lua" pob/runtime/lua
