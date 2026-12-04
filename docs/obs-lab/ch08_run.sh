#!/usr/bin/env bash
# Lab 8: run the gateway Collector, send data, look at what came out; then run the failing-backend config.
# Usage: bash ch08_run.sh /path/to/otelcol-lab checkout.jsonl
COL=$1; DATA=$2; export OTEL_EXPORTER_OTLP_ENDPOINT=http://127.0.0.1:4318
rm -f out_traces.jsonl
$COL --config ch08_gateway.yaml > col.log 2>&1 & PID=$!; sleep 3
echo "== 1. Send 300 spans and 300 measurements"; python3 ch08_send.py "$DATA" 300; sleep 4
echo; echo "== 2. What the debug exporter logged"; grep -a -o 'info.Traces.*' col.log | sed 's/{"resource.*"otelcol.component.id"/ ... "otelcol.component.id"/' | head -2
echo; echo "== 3. One span in the file, after the processors (email hashed, token gone, cluster name added)"
jq -c '.resourceSpans[0] | {resource: [.resource.attributes[] | select(.key|test("service.name|k8s.cluster")) | {(.key): .value.stringValue}], span: (.scopeSpans[0].spans[0] | {name, attributes: [.attributes[] | {(.key): (.value.stringValue // .value.intValue)}]})}' out_traces.jsonl | head -1 | jq .
echo; echo "== 4. The Prometheus endpoint (histogram for Madrid on Android 5.3.0, selected lines)"
curl -s 127.0.0.1:8889/metrics | grep 'http_server_request_duration_seconds' | grep 'ES-Madrid' | grep 'android-5.3.0' | grep -E '_count|le="1"|le="5"|le="\+Inf"' | sed -E 's/instance="[^"]*",//; s/otel_scope_[a-z_]*="[^"]*",//g'
echo; echo "== 5. The Collector's own counters"
curl -s 127.0.0.1:8888/metrics | grep -E '^otelcol_(receiver_accepted_spans|exporter_sent_spans|receiver_accepted_metric_points)' | sed 's/{.*}/ /; s/_total//'
kill $PID; wait $PID 2>/dev/null; sleep 1

echo; echo "== 6. Same data, but the backend is down (queue_size 5, retries for 3 s)"
$COL --config ch08_failing.yaml > col2.log 2>&1 & PID=$!; sleep 3
for i in 1 2 3 4 5 6 7 8; do python3 ch08_send.py "$DATA" 20 > /dev/null 2>&1; done; sleep 5
curl -s 127.0.0.1:8888/metrics | grep -E '^otelcol_(receiver_accepted_spans|exporter_sent_spans|exporter_send_failed_spans|exporter_enqueue_failed_spans)' | sed 's/{.*}/ /; s/_total//'
grep -c 'dropping data\|Exporting failed' col2.log | sed 's/^/log lines about failed exports: /'
kill $PID; wait $PID 2>/dev/null
