#!/usr/bin/env bash
# Measures the three tills for Book 2, chapter 11, and writes the table to content/rust/desktop/out/ch11-measurements.txt.
#   bash rust/book2/ch11/measure.sh
# Release builds; each app is started 5 times on a virtual display (Xvfb, software rendering) and the medians are
# reported. Start-up: from launch until the window exists (polled every 10 ms); the page or first frame may come later. Memory: resident memory of the app and every process it
# started (the Tauri till's web view runs in WebKit processes of its own), after 5 seconds idle.
# Needs: the Tauri Linux libraries, xvfb, xdotool. Takes a few minutes. Numbers vary from machine to machine.
set -euo pipefail
ws="$(cd "$(dirname "$0")/../.." && pwd)"
out="$ws/../content/rust/desktop/out/ch11-measurements.txt"
export WEBKIT_DISABLE_DMABUF_RENDERER=1 LIBGL_ALWAYS_SOFTWARE=1
(cd "$ws/crates/pos-till/ui" && npm run build --silent >/dev/null)
(cd "$ws" && cargo build --quiet --release -p pos-till --features custom-protocol \
  && cargo build --quiet --release -p pos-till-egui -p pos-till-slint)

# Prints "startup_ms rss_kb" for one run of the given binary.
run_once() {
  XDG_DATA_HOME="$(mktemp -d)" xvfb-run -a -s "-screen 0 900x600x24" bash -c '
    start=$(date +%s%N)
    "$0" >/dev/null 2>&1 &
    pid=$!
    until xdotool search --name "Till" >/dev/null 2>&1; do sleep 0.01; done
    ready=$(date +%s%N)
    sleep 5
    rss=0
    for p in $pid $(pgrep -P $pid) $(for c in $(pgrep -P $pid); do pgrep -P $c; done); do
      r=$(awk "/VmRSS/ {print \$2}" /proc/$p/status 2>/dev/null || echo 0)
      rss=$((rss + ${r:-0}))
    done
    echo $(( (ready - start) / 1000000 )) $rss
    kill $pid
  ' "$1"
}

median() { sort -n | awk '{a[NR]=$1} END {print a[int((NR+1)/2)]}'; }

{
  echo "Measured $(date -u +%Y-%m-%d) on $(uname -m) Linux, Xvfb with software rendering; release builds; median of 5 runs."
  echo
  printf "%-16s %10s %10s %10s %10s %8s\n" "till" "binary" "stripped" "start-up" "memory" "crates"
  for app in pos-till pos-till-egui pos-till-slint; do
    bin="$ws/target/release/$app"
    size=$(stat -c %s "$bin")
    tmp=$(mktemp); strip -o "$tmp" "$bin"; stripped=$(stat -c %s "$tmp"); rm "$tmp"
    runs=$(for i in 1 2 3 4 5; do run_once "$bin"; done)
    start=$(echo "$runs" | awk '{print $1}' | median)
    rss=$(echo "$runs" | awk '{print $2}' | median)
    crates=$(cd "$ws" && cargo tree --quiet -p "$app" -e normal --prefix none --no-dedupe | sed 's/ (\*)//' | sort -u | wc -l)
    printf "%-16s %7.1f MB %7.1f MB %7d ms %7.0f MB %8d\n" "$app" "$(echo "$size/1048576" | bc -l)" \
      "$(echo "$stripped/1048576" | bc -l)" "$start" "$(echo "$rss/1024" | bc -l)" "$crates"
  done
} | tee "$out"
