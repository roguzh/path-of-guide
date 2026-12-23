#!/bin/sh
# Builds the app and packs the Windows installer into ./dist.
# Needs mingw-w64, NSIS, zip and the x86_64-pc-windows-gnu Rust target.
set -e
cd "$(dirname "$0")/.."
[ -d pob ] || ./scripts/fetch-pob.sh
version=$(sed -n 's/.*"version": *"\([^"]*\)".*/\1/p' src-tauri/tauri.conf.json)
(cd src-tauri && cargo build --release --target x86_64-pc-windows-gnu)
built=src-tauri/target/x86_64-pc-windows-gnu/release
app=dist/app
rm -rf dist && mkdir -p "$app"
cp "$built/path-of-guide.exe" "$built/WebView2Loader.dll" "$app/"
cp -r pob knowledge "$app/"
cp docs/README.txt "$app/README.txt"
cp LICENSE "$app/LICENSE.txt"
makensis -V2 "-DSOURCE=$PWD/$app" "-DOUT=$PWD/dist/Path-of-Guide-Setup-$version.exe" installer/setup.nsi
(cd dist && zip -q "Path-of-Guide-Setup-$version.zip" "Path-of-Guide-Setup-$version.exe")
