#!/usr/bin/env bash
# Lab 12: ask Loki about Friday with LogQL. Loki must be running on 127.0.0.1:3100 and ch12_push.py must have run.
L=http://127.0.0.1:3100; T=2028-11-17T10:30:30Z
inst() { echo; echo "# $1"; curl -s -G "$L/loki/api/v1/query" --data-urlencode "query=$2" --data-urlencode "time=$T" \
         | jq -r '.data.result[] | "  " + ((.metric | to_entries | map(.value) | join(" / ")) // "") + "  =>  " + .value[1]'; }
inst "1. how many log lines, in all?"                                  'sum(count_over_time({service="checkout"}[31m]))'
inst "2. requests over 3 s, by region (parse the JSON at query time)"  'sum by (region) (count_over_time({service="checkout"} | json | ms > 3000 [31m]))'
inst "3. the exact p99 in ms, straight from the logs"                  'quantile_over_time(0.99, {service="checkout"} | json | unwrap ms [31m]) by (service)'
inst "4. the same p99 for the slice: Madrid on android-5.3.0"          'quantile_over_time(0.99, {service="checkout"} | json | region="ES-Madrid" | app="android-5.3.0" | unwrap ms [31m]) by (service)'
inst "5. 5xx lines by region and app (level label is indexed)"        'sum by (region, app) (count_over_time({service="checkout", level="error"} | json [31m]))'
echo; echo "# 6. three of the slowest Madrid / android-5.3.0 lines (the raw log lines, with their trace ids as structured metadata)"
curl -s -G "$L/loki/api/v1/query_range" --data-urlencode 'query={service="checkout"} | json | region="ES-Madrid" | app="android-5.3.0" | ms > 14000' \
     --data-urlencode "start=2028-11-17T10:00:00Z" --data-urlencode "end=$T" --data-urlencode "limit=3" --data-urlencode "direction=forward" \
     | jq -r '.data.result[] | .stream.trace_id as $t | .values[] | "  " + .[1] + "   trace_id=" + $t' | head -3
TID=$(curl -s -G "$L/loki/api/v1/query_range" --data-urlencode 'query={service="checkout"} | json | region="ES-Madrid" | app="android-5.3.0" | ms > 14000' --data-urlencode "start=2028-11-17T10:00:00Z" --data-urlencode "end=$T" --data-urlencode "limit=1" --data-urlencode "direction=forward" | jq -r '.data.result[0].stream.trace_id')
echo; echo "# 7. find that one request again by its trace id (structured metadata: filtered after the index, no extra index)"
curl -s -G "$L/loki/api/v1/query_range" --data-urlencode "query={service=\"checkout\"} | trace_id=\"$TID\"" --data-urlencode "start=2028-11-17T10:00:00Z" --data-urlencode "end=$T" \
     | jq -r '.data.result[].values[] | "  " + .[1]'
echo; echo "# 8. cost of labels: active streams in the ingester, and the label that broke it"
curl -s $L/metrics | grep -E '^loki_ingester_memory_streams\{' | sed 's/^/  /'
curl -s -G "$L/loki/api/v1/series" --data-urlencode 'match[]={service=~"checkout.*"}' --data-urlencode "start=2028-11-17T10:00:00Z" --data-urlencode "end=$T" | jq -r '"  series returned for service=~checkout.*: " + (.data | length | tostring)'
