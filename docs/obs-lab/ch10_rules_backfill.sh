#!/usr/bin/env bash
# Lab 10: evaluate the recording rules over Friday's half hour with promtool, add the new block to instance A's data directory, restart A.
# Usage: bash ch10_rules_backfill.sh /path/to/prometheus /path/to/promtool
PROM=$1; PROMTOOL=$2
rm -rf rules_out
$PROMTOOL tsdb create-blocks-from rules --start 2028-11-17T10:01:00Z --end 2028-11-17T10:30:00Z --url http://127.0.0.1:9090 --output-dir rules_out ch10_rules.yml
cp -r rules_out/* pdata/
pkill -f "web.listen-address=127.0.0.1:9090"; sleep 2
$PROM --config.file=ch10_friday.yml --storage.tsdb.path=pdata --web.listen-address=127.0.0.1:9090 --storage.tsdb.retention.time=3650d > promA.log 2>&1 &
sleep 5
echo; echo "# p99 over one-minute windows for the slice, at 10:05, 10:15 and 10:29 (from the recorded series)"
for t in 10:05:00 10:15:00 10:29:00; do
  curl -s -G 127.0.0.1:9090/api/v1/query --data-urlencode 'query=region_app:http_server_request_duration_seconds:p99_1m{region="ES-Madrid",app_version="android-5.3.0"}' --data-urlencode "time=2028-11-17T${t}Z" | jq -r --arg t $t '.data.result[0] | "  " + $t + "  Madrid/android-5.3.0 p99 => " + (.value[1] | tonumber | (. * 100 | round / 100 | tostring)) + " s"'
  curl -s -G 127.0.0.1:9090/api/v1/query --data-urlencode 'query=region_app:http_server_request_duration_seconds:p99_1m{region="PT-Lisbon",app_version="web"}' --data-urlencode "time=2028-11-17T${t}Z" | jq -r --arg t $t '.data.result[0] | "  " + $t + "  Lisbon/web          p99 => " + (.value[1] | tonumber | (. * 100 | round / 100 | tostring)) + " s"'
done
