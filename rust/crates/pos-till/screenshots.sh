#!/usr/bin/env bash
# Screenshots of the real till for Book 2, taken on a virtual display (Xvfb) with real clicks and keystrokes (xdotool).
#   bash crates/pos-till/screenshots.sh OUT_DIR SCENARIO      e.g.  screenshots.sh content/rust/desktop/img ch04
# Each scenario writes OUT_DIR/<scenario>-*.png. Needs: the Tauri Linux libraries, xvfb, xdotool, imagemagick.
# Builds the web pages and the app (with the pages embedded) first. Each scenario clicks where the buttons are in the
# till as at the end of that chapter; after later chapters move things, an old scenario needs its coordinates updated.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
out="$(realpath -m "${1:?usage: screenshots.sh OUT_DIR SCENARIO}")"
scenario="${2:?usage: screenshots.sh OUT_DIR SCENARIO}"
mkdir -p "$out"
(cd "$here/ui" && npm run build --silent >/dev/null)
ws="$here/../.."
export WEBKIT_DISABLE_DMABUF_RENDERER=1 LIBGL_ALWAYS_SOFTWARE=1

# Runs the app on a fresh virtual display, then the given steps (a bash snippet), then stops it.
with_till() {
  local app="$1" steps="$2"
  xvfb-run -a -s "-screen 0 900x600x24" bash -c '
    "$0" >/dev/null 2>&1 &
    pid=$!
    sleep 6
    xdotool windowmove "$(xdotool search --sync --name "Till" | head -1)" 0 0
    sleep 1
    shot() { import -window root "$@"; }
    tap() { xdotool mousemove $1 $2 click 1; sleep 0.6; }
    key_in() { xdotool type --delay 15 "$1"; xdotool key Return; sleep 0.8; }
    eval "$1"
    kill $pid 2>/dev/null || true  # it may have stopped by itself (chapter 20)
  ' "$app" "$steps"
}

case "$scenario" in
  ch03)
    (cd "$ws" && cargo build --quiet -p pos-till)
    cp "$ws/target/debug/pos-till" "$out/.pos-till-no-pages"
    with_till "$out/.pos-till-no-pages" "shot -crop 900x120+0+0 '$out/ch03-till-no-dev-server.png'"
    rm -f "$out/.pos-till-no-pages"
    (cd "$ws" && cargo build --quiet -p pos-till --features custom-protocol)
    # product grid: three columns, two rows. Cappuccino twice, the ensaymada, then the bananas.
    with_till "$ws/target/debug/pos-till" "
      shot '$out/ch03-till-empty.png'
      tap 100 110; tap 100 110; tap 440 110; tap 270 215
      sleep 1; shot '$out/ch03-till-sale.png'"
    ;;
  ch04)
    (cd "$ws" && cargo build --quiet -p pos-till --features custom-protocol)
    # The scan box has focus at start, as for a keyboard-wedge scanner.
    with_till "$ws/target/debug/pos-till" "
      key_in 4801000000031
      shot '$out/ch04-misread.png'
      key_in 4801000000030
      tap 100 160; tap 100 160
      xdotool mousemove 0 0; sleep 0.5
      shot '$out/ch04-sale.png'"
    ;;
  ch05)
    (cd "$ws" && cargo build --quiet -p pos-till --features custom-protocol)
    # Four taps, then Pay (bottom right). The printer takes 1.5 s: one shot while printing, one after.
    with_till "$ws/target/debug/pos-till" "
      tap 100 160; tap 100 160; tap 440 160; tap 270 265
      xdotool mousemove 780 558 click 1; sleep 0.4
      xdotool mousemove 0 0
      shot '$out/ch05-printing.png'
      sleep 2.2
      shot '$out/ch05-printed.png'"
    ;;
  ch06)
    (cd "$ws" && cargo build --quiet -p pos-till --features custom-protocol)
    # A fresh data folder, one sale, quit; then start again: the sale is remembered and the numbers carry on.
    export XDG_DATA_HOME="$(mktemp -d)"
    with_till "$ws/target/debug/pos-till" "
      tap 100 185; tap 440 185
      xdotool mousemove 780 558 click 1; sleep 2.5"
    with_till "$ws/target/debug/pos-till" "
      tap 270 185
      xdotool mousemove 780 558 click 1; sleep 2.5
      xdotool mousemove 0 0
      shot '$out/ch06-after-restart.png'"
    ls -la "$XDG_DATA_HOME"/dev.rustworkshop.till >&2
    rm -rf "$XDG_DATA_HOME"
    ;;
  ch07)
    (cd "$ws" && cargo build --quiet -p pos-till --features custom-protocol)
    # A settings file naming a printer device that isn't plugged in: the sale is saved, the print fails visibly.
    export XDG_DATA_HOME="$(mktemp -d)" XDG_CONFIG_HOME="$(mktemp -d)"
    mkdir -p "$XDG_CONFIG_HOME/dev.rustworkshop.till"
    printf '{ "printer": "/dev/usb/lp9", "receiptWidth": 32 }\n' > "$XDG_CONFIG_HOME/dev.rustworkshop.till/settings.json"
    with_till "$ws/target/debug/pos-till" "
      tap 100 185; tap 440 185
      xdotool mousemove 780 558 click 1; sleep 1.5
      xdotool mousemove 0 0
      shot '$out/ch07-printer-failed.png'"
    rm -rf "$XDG_DATA_HOME" "$XDG_CONFIG_HOME"
    ;;
  ch08)
    (cd "$ws" && cargo build --quiet -p pos-till --features custom-protocol)
    # A product name with HTML in it, as if the catalogue had been tampered with: it must show as text, never run.
    export XDG_DATA_HOME="$(mktemp -d)"
    with_till "$ws/target/debug/pos-till" "true"
    python3 -c 'import sqlite3, sys; db = sqlite3.connect(sys.argv[1]); db.execute("UPDATE products SET name = ? WHERE barcode = ?", ("<img src=x onerror=alert(1)>Pandesal", "4801000000047")); db.commit()' \
      "$XDG_DATA_HOME/dev.rustworkshop.till/till.db"
    with_till "$ws/target/debug/pos-till" "
      tap 100 290; tap 100 185
      xdotool mousemove 780 558 click 1; sleep 2.2
      xdotool mousemove 0 0
      shot '$out/ch08-escaped.png'"
    rm -rf "$XDG_DATA_HOME"
    ;;
  ch09)
    # The egui till: same logic crate, no web view. Scan the ensaymada, tap the cappuccino, then pay.
    (cd "$ws" && cargo build --quiet -p pos-till-egui)
    with_till "$ws/target/debug/pos-till-egui" "
      xdotool windowfocus \$(xdotool search --name Till | head -1)
      key_in 4801000000030
      tap 80 120
      xdotool mousemove 0 0; sleep 0.5
      shot '$out/ch09-egui-sale.png'
      tap 573 210
      xdotool mousemove 0 0; sleep 0.5
      shot '$out/ch09-egui-receipt.png'"
    ;;
  ch10)
    # The Slint till: scan the ensaymada, tap the cappuccino, pay; then the About box its licence asks for.
    (cd "$ws" && cargo build --quiet -p pos-till-slint)
    with_till "$ws/target/debug/pos-till-slint" "
      xdotool windowfocus \$(xdotool search --name Till | head -1)
      key_in 4801000000030
      tap 95 150
      xdotool mousemove 0 0; sleep 0.5
      shot '$out/ch10-slint-sale.png'
      tap 633 237
      xdotool mousemove 0 0; sleep 0.5
      shot '$out/ch10-slint-receipt.png'
      tap 720 65; tap 720 563
      xdotool mousemove 0 0; sleep 0.5
      shot '$out/ch10-slint-about.png'"
    ;;
  ch12)
    # Three bags of ground coffee (₱1,185) for a business buyer: refused without details, then issued with them.
    (cd "$ws" && cargo build --quiet -p pos-till --features custom-protocol)
    export XDG_DATA_HOME="$(mktemp -d)" TILL_CLOCK="2026-12-15 10:05"
    with_till "$ws/target/debug/pos-till" "
      tap 440 290; tap 440 290; tap 440 290
      xdotool mousemove 0 0; sleep 0.5
      tap 568 493
      tap 776 547
      xdotool mousemove 0 0; sleep 0.5
      shot '$out/ch12-refused.png'
      tap 720 410; xdotool type --delay 15 'Cafe Uno Inc.'
      tap 720 448; xdotool type --delay 15 '88 Ayala Ave., Makati City'
      tap 720 486; xdotool type --delay 15 '987-654-321-00000'
      tap 776 547
      xdotool mousemove 0 0; sleep 0.8
      shot '$out/ch12-business-invoice.png'"
    sleep 1; rm -rf "$XDG_DATA_HOME"
    ;;
  ch13)
    # Two sales, then the second is voided with a reason.
    (cd "$ws" && cargo build --quiet -p pos-till --features custom-protocol)
    export XDG_DATA_HOME="$(mktemp -d)" TILL_CLOCK="2026-12-15 10:20"
    with_till "$ws/target/debug/pos-till" "
      tap 100 170; tap 776 547; sleep 2
      tap 720 558
      tap 270 170; tap 776 547; sleep 2
      tap 683 506; xdotool type --delay 15 'Rang up iced; customer wanted hot'
      tap 847 506
      xdotool mousemove 0 0; sleep 0.8
      shot '$out/ch13-voided.png'"
    sleep 1; rm -rf "$XDG_DATA_HOME"
    ;;
  ch14)
    # Three sales, one voided, then the day's Z reading.
    (cd "$ws" && cargo build --quiet -p pos-till --features custom-protocol)
    export XDG_DATA_HOME="$(mktemp -d)" TILL_CLOCK="2026-12-15 21:05"
    with_till "$ws/target/debug/pos-till" "
      tap 100 170; tap 776 547; sleep 2; tap 720 558
      tap 270 285; tap 776 547; sleep 2; tap 720 558
      tap 270 170; tap 776 547; sleep 2
      tap 683 506; xdotool type --delay 15 'Wrong item'
      tap 847 506; sleep 0.5; tap 720 558
      tap 212 366
      xdotool mousemove 0 0; sleep 0.8
      shot '$out/ch14-z-reading.png'"
    sleep 1; rm -rf "$XDG_DATA_HOME"
    ;;
  ch15)
    # Two sales and a journal check; then the database is edited behind the till's back, and checked again.
    (cd "$ws" && cargo build --quiet -p pos-till --features custom-protocol)
    export XDG_DATA_HOME="$(mktemp -d)" TILL_CLOCK="2026-12-15 11:30"
    with_till "$ws/target/debug/pos-till" "
      tap 100 170; tap 776 547; sleep 2; tap 720 558
      tap 270 170; tap 776 547; sleep 2; tap 720 558
      tap 380 366
      xdotool mousemove 0 0; sleep 0.8
      shot '$out/ch15-intact.png'"
    sleep 1
    python3 -c 'import sqlite3, sys
db = sqlite3.connect(sys.argv[1])
db.execute("DROP TRIGGER journal_no_update")
db.execute("UPDATE journal SET document = replace(document, \"165.00\", \"16.50\") WHERE seq = 2")
db.commit()' "$XDG_DATA_HOME/dev.rustworkshop.till/till.db"
    with_till "$ws/target/debug/pos-till" "
      tap 380 366
      xdotool mousemove 0 0; sleep 0.8
      shot '$out/ch15-broken.png'"
    sleep 1; rm -rf "$XDG_DATA_HOME"
    ;;
  ch19)
    # A local "update server" offers 0.1.1. During a sale the till only says so; after the Z reading it may install.
    (cd "$ws" && cargo build --quiet -p pos-till --features custom-protocol)
    site="$(mktemp -d)"
    cp "$here/tests/fixtures/update-demo.bin" "$site/"
    printf '{"version":"0.1.1","notes":"Fixes the receipt columns on 80 mm paper.","pub_date":"2026-12-16T08:00:00Z","platforms":{"linux-x86_64":{"signature":"%s","url":"http://127.0.0.1:8787/update-demo.bin"}}}\n' \
      "$(cat "$here/tests/fixtures/update-demo.bin.sig")" > "$site/latest.json"
    (cd "$site" && exec python3 -m http.server 8787 --bind 127.0.0.1 >/dev/null 2>&1) &
    server=$!
    export XDG_DATA_HOME="$(mktemp -d)" TILL_CLOCK="2026-12-15 21:10" TILL_UPDATE_ENDPOINT="http://127.0.0.1:8787/latest.json"
    with_till "$ws/target/debug/pos-till" "
      tap 100 170
      tap 480 366
      xdotool mousemove 0 0; sleep 1
      shot '$out/ch19-update-waits.png'
      tap 776 547; sleep 2; tap 720 558
      tap 212 366; sleep 1; tap 720 558
      tap 480 366
      xdotool mousemove 0 0; sleep 1
      shot '$out/ch19-update-ready.png'"
    kill $server; sleep 1; rm -rf "$XDG_DATA_HOME" "$site"
    ;;
  ch20)
    # A deliberate crash just after a sale (debug builds only), then the restart that reports it.
    (cd "$ws" && cargo build --quiet -p pos-till --features custom-protocol)
    export XDG_DATA_HOME="$(mktemp -d)" TILL_CLOCK="2026-12-15 10:40"
    TILL_PANIC_AFTER_SALE=1 with_till "$ws/target/debug/pos-till" "
      tap 100 170; tap 776 547; sleep 2"
    with_till "$ws/target/debug/pos-till" "
      xdotool mousemove 0 0; sleep 0.5
      shot '$out/ch20-crash-notice.png'"
    logs="$XDG_DATA_HOME/dev.rustworkshop.till/logs"
    sed -E 's/^\[[0-9-]+\]\[[0-9:.]+\]/[…]/; s#'"$XDG_DATA_HOME"'#~/.local/share#' "$logs/till.log" > "$out/ch20-till-log.txt"
    sed -n '1,8p' "$logs"/crash-*.seen > "$out/ch20-crash-report.txt"
    sleep 1; rm -rf "$XDG_DATA_HOME"
    ;;
  *) echo "unknown scenario $scenario" >&2; exit 2 ;;
esac
echo "wrote $out/$scenario-*.png"
