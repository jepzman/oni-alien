#!/usr/bin/env bash
# Lab 10: ask a real Prometheus about Friday's half hour. Instance A (127.0.0.1:9090) holds the backfilled block; instance B (:9091) scrapes live.
# Usage: bash ch10_run.sh
P=http://127.0.0.1:9090; T=2028-11-17T10:30:00Z       # every question is asked "as of" the end of the half hour
q() { echo; echo "# $1"; curl -s -G "$P/api/v1/query" --data-urlencode "query=$2" --data-urlencode "time=$T" \
      | jq -r '.data.result[] | "  " + ((.metric | to_entries | map(.value) | join(" / ")) // "") + "  =>  " + (.value[1] | tonumber | (. * 10000 | round / 10000 | tostring))'; }
BUCKET='http_server_request_duration_seconds_bucket'; COUNT='http_server_request_duration_seconds_count'
q "1. requests per second, averaged over the half hour"               "sum(rate($COUNT[30m]))"
q "2a. requests in the half hour: increase over a 30m window (window edge: the first 15 s fall outside it)" "sum(increase($COUNT[30m]))"
q "2b. the same with a 31m window, which reaches back to the zero sample at 10:00:00" "sum(increase($COUNT[31m]))"
q "3. p50, p95, p99 of everything (sum the buckets first, then the quantile)" "label_replace(histogram_quantile(0.5, sum by (le) (rate($BUCKET[30m]))), \"q\", \"p50\", \"\", \"\") or label_replace(histogram_quantile(0.95, sum by (le) (rate($BUCKET[30m]))), \"q\", \"p95\", \"\", \"\") or label_replace(histogram_quantile(0.99, sum by (le) (rate($BUCKET[30m]))), \"q\", \"p99\", \"\", \"\")"
q "4. p99 by app version"                                             "histogram_quantile(0.99, sum by (app_version, le) (rate($BUCKET[30m])))"
q "5. p95 for the slice: Madrid on android-5.3.0"                     "histogram_quantile(0.95, sum by (le) (rate($BUCKET{region=\"ES-Madrid\",app_version=\"android-5.3.0\"}[30m])))"
q "6. share of requests that took over 3 s (bucket arithmetic)"      "1 - sum(rate($BUCKET{le=\"3.0\"}[30m])) / sum(rate($BUCKET{le=\"+Inf\"}[30m]))"
q "7. error ratio, 5xx over all"                                      "sum(rate($COUNT{status_class=\"5xx\"}[30m])) / sum(rate($COUNT[30m]))"
q "8. WRONG: the average of per-region p99s"                          "avg(histogram_quantile(0.99, sum by (region, le) (rate($BUCKET[30m]))))"
q "9. series for one metric (cardinality of this histogram)"          "count($BUCKET)"

echo; echo "=== Live scrape: Prometheus scrapes a Python app on :8000 every 5 s ==="
python3 ch10_app.py & APP=$!; sleep 25
PL=http://127.0.0.1:9091
live() { echo; echo "# $1"; curl -s -G "$PL/api/v1/query" --data-urlencode "query=$2" | jq -r '.data.result[] | "  " + ((.metric | to_entries | map(.key + "=" + .value) | join(" ")) // "") + "  =>  " + (.value[1] | tonumber | (. * 10000 | round / 10000 | tostring))'; }
live "10. is the target up?"                                  'up{job="checkout-lab"}'
live "11. request rate by status (per second)"                'sum by (status) (rate(lab_requests_total[15s]))'
live "12. p95 duration over the last 15 s"                    'histogram_quantile(0.95, sum by (le) (rate(lab_duration_seconds_bucket[15s])))'
live "13. series the relabel rule should have dropped (process_*, python_gc_*)" 'count({job="checkout-lab", __name__=~"process_.*|python_gc_.*"}) or vector(0)'
kill $APP
