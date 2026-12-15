#!/usr/bin/env bash
# Screenshots of the real till for Book 2, taken on a virtual display (Xvfb) with real clicks (xdotool).
#   bash crates/pos-till/screenshots.sh OUT_DIR
# Needs: the Tauri Linux libraries, xvfb, xdotool, imagemagick (import). Builds the web pages and the app first.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
out="$(realpath -m "${1:?usage: screenshots.sh OUT_DIR}")"
mkdir -p "$out"
(cd "$here/ui" && npm run build --silent >/dev/null)
# First a build without the embedded pages, to show what a debug build does without the dev server.
(cd "$here/../.." && cargo build --quiet -p pos-till)
cp "$here/../../target/debug/pos-till" "$out/.pos-till-no-pages"
(cd "$here/../.." && cargo build --quiet -p pos-till --features custom-protocol)
app="$here/../../target/debug/pos-till"

export WEBKIT_DISABLE_DMABUF_RENDERER=1 LIBGL_ALWAYS_SOFTWARE=1
xvfb-run -a -s "-screen 0 900x600x24" bash -c '
  "$0" >/dev/null 2>&1 &
  pid=$!
  sleep 6
  win=$(xdotool search --sync --name "Till" | head -1)
  xdotool windowmove "$win" 0 0
  sleep 1
  import -window root "$1/till-empty.png"
  # Product buttons: three columns, two rows; click cappuccino twice, the ensaymada, then the bananas.
  for xy in "100 110" "100 110" "440 110" "270 215"; do
    xdotool mousemove $xy click 1
    sleep 0.6
  done
  sleep 1
  import -window root "$1/till-sale.png"
  kill $pid
' "$app" "$out"
xvfb-run -a -s "-screen 0 900x600x24" bash -c '
  "$0" >/dev/null 2>&1 &
  pid=$!
  sleep 6
  xdotool windowmove "$(xdotool search --sync --name "Till" | head -1)" 0 0
  sleep 1
  import -window root -crop 900x120+0+0 "$1/till-no-dev-server.png"
  kill $pid
' "$out/.pos-till-no-pages" "$out"
rm -f "$out/.pos-till-no-pages"
echo "wrote till-empty.png, till-sale.png and till-no-dev-server.png in $out"
