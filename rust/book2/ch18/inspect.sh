#!/usr/bin/env bash
# Builds the till's Linux installers and saves what chapter 18 shows, to content/rust/desktop/out/ch18-*.txt.
#   bash rust/book2/ch18/inspect.sh
# Separate from scripts/rust_outputs.py because a release build and three bundles take minutes.
set -euo pipefail
till="$(cd "$(dirname "$0")/../../crates/pos-till" && pwd)"
out="$till/../../../content/rust/desktop/out"
bundle="$till/../../target/release/bundle"
cd "$till"
ui/node_modules/.bin/tauri build --bundles deb,rpm,appimage 2>&1 \
  | sed -n '/Finished [0-9]* bundles/,$p' | sed "s|$till/../../|~/oni-alien/rust/|; s|/home/[^ ]*/oni-alien|~/oni-alien|" > "$out/ch18-bundles.txt"
deb=$(ls "$bundle"/deb/*.deb)
{
  echo "\$ dpkg-deb --info Kape*.deb"
  dpkg-deb --info "$deb" | grep -vE '^ (new Debian|size|\s+[0-9]+ bytes)'
  echo "\$ dpkg-deb --contents Kape*.deb   (files only)"
  dpkg-deb --contents "$deb" | grep -v '^d' | sed -E 's/^.{48}//'
} > "$out/ch18-deb.txt"
cat "$out"/ch18-bundles.txt "$out"/ch18-deb.txt
