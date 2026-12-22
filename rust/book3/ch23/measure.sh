#!/bin/bash
# Book 3, chapter 23 · load tests the back office before and after the chapter's two changes, on the same data,
# and saves what the chapter shows. Not one of the replayed sessions: timings differ on every run, so the book
# shows one run of this script, from the machine it was built on (4 CPUs). Needs Postgres, oha, perf, rustfilt and inferno.
#   rust/book3/ch23/measure.sh BEFORE_BINARY AFTER_BINARY
set -euo pipefail
cd "$(dirname "$0")/../../.."                       # the repository
OUT=content/rust/web/out IMG=content/rust/web/img
PERF=${PERF:-$(ls /usr/lib/linux-tools/*/perf | head -n 1)}
export PGPASSWORD=workshop
work=$(mktemp -d)
psql() { command psql -q -h 127.0.0.1 -U workshop "$@"; }

# ANCHOR: seed
# 200,000 products: a catalogue far bigger than the shop's, so that costs which grow with it show.
seed() {
  psql -d "$1" -c "INSERT INTO products (barcode, name, price_centavos, vat)
    SELECT (4900000000000 + g)::text,
           (ARRAY['Cappuccino','Latte','Ensaymada','Pandesal','Ube cake','Barako beans','Banana bread','Tablea'])
             [1 + g % 8] || ' ' || g,
           5000 + g % 50000, 'V'
    FROM generate_series(1, 200000) g" -c "ANALYZE products"
}
# ANCHOR_END: seed

summary() {  # one line from oha's JSON: requests per second, then latency percentiles in milliseconds
  jq -r '"\(.summary.requestsPerSec | floor) requests/s, p50 \(.latencyPercentiles.p50 * 1000 * 10 | round / 10) ms, p99 \(.latencyPercentiles.p99 * 1000 * 10 | round / 10) ms"' "$1"
}

run() {
  local label=$1 bin=$2 db=back_office_ch23_$1
  psql -d postgres -c "DROP DATABASE IF EXISTS $db WITH (FORCE)" -c "CREATE DATABASE $db"
  local url=postgres://workshop:workshop@127.0.0.1/$db
  DATABASE_URL=$url "$bin" migrate > /dev/null 2>&1
  seed "$db"
  DATABASE_URL=$url BACK_OFFICE_PASSWORD='ensaymada at seven' "$bin" add-staff ana manager > /dev/null 2>&1
  local token; token=$(DATABASE_URL=$url "$bin" new-till-token "Counter 1" 2>/dev/null | tail -n 1)
  DATABASE_URL=$url RUST_LOG=warn "$bin" > "$work/$label.log" 2>&1 & local pid=$!
  until curl -sf -o /dev/null http://127.0.0.1:3000/health; do sleep 0.5; done

  # ANCHOR: search
  oha -z 15s -c 32 --no-tui --output-format json -H "authorization: Bearer $token" \
      'http://127.0.0.1:3000/v1/products?q=Tablea%20187655' > "$work/$label-search.json"
  # ANCHOR_END: search
  echo "$label: $(summary "$work/$label-search.json")" >> "$work/search.txt"
  psql -d "$db" -c "EXPLAIN ANALYZE SELECT barcode, name, price_centavos, vat FROM products
                    WHERE name ILIKE '%Tablea 187655%' ORDER BY barcode LIMIT 20" \
    | grep -E 'Scan|Execution Time' | sed -E 's/\(cost=[^)]*\) //; s/^ +/  /' > "$work/$label-plan.txt"

  # ANCHOR: storm
  # Eight people signing in at once, again and again, while a monitor asks /health.
  oha -z 12s -c 8 --no-tui --output-format json -m POST -H 'content-type: application/json' \
      -d '{"username":"ana","password":"ensaymada at seven"}' http://127.0.0.1:3000/v1/sign-in \
      > "$work/$label-signin.json" & local storm=$!
  sleep 1
  oha -z 10s -c 2 --no-tui --output-format json http://127.0.0.1:3000/health > "$work/$label-health.json"
  wait "$storm"
  # ANCHOR_END: storm
  echo "$label: sign-ins $(summary "$work/$label-signin.json")" >> "$work/storm.txt"
  echo "$label: /health  $(summary "$work/$label-health.json")" >> "$work/storm.txt"

  if [ "$label" = before ]; then  # where the time goes, while sign-ins run
    oha -z 12s -c 8 --no-tui --output-format quiet -m POST -H 'content-type: application/json' \
        -d '{"username":"ana","password":"ensaymada at seven"}' http://127.0.0.1:3000/v1/sign-in & local storm=$!
    sleep 2
    "$PERF" record -F 499 -g -p "$pid" -o "$work/perf.data" -- sleep 8 2> /dev/null
    wait "$storm"
    "$PERF" script -i "$work/perf.data" 2> /dev/null | rustfilt | inferno-collapse-perf > "$work/folded.txt"
    inferno-flamegraph --title "back office during a sign-in storm (before)" --width 1100 \
      < "$work/folded.txt" > "$IMG/ch23-flamegraph.svg"
    # The profile in one line: how many samples were inside Argon2.
    awk '{n=$NF; total+=n; if ($0 ~ /argon2/) a+=n} END {printf "time on CPU inside argon2: %.0f%%\n", 100*a/total}' \
      "$work/folded.txt" > "$work/profile.txt"
  fi
  kill "$pid"; wait "$pid" 2>/dev/null || true
}

run before "$1"
run after "$2"
{ echo "# product search, 32 connections for 15 s"; cat "$work/search.txt"
  echo "# before: the plan"; cat "$work/before-plan.txt"; echo "# after: the plan"; cat "$work/after-plan.txt"; } \
  > "$OUT/ch23-search.txt"
{ echo "# 8 connections signing in for 12 s, and a monitor on /health"; cat "$work/storm.txt"
  echo "# profile of the server during the storm (before)"; cat "$work/profile.txt"; } > "$OUT/ch23-storm.txt"
cat "$OUT/ch23-search.txt" "$OUT/ch23-storm.txt"
rm -rf "$work"
