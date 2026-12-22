#!/usr/bin/env bash
# Lab 21: send the same 2,000 spans through a pass-through Collector and through a scrubbing one, and scan what each stored.
# Usage: bash ch21_run.sh /path/to/otelcol-lab
COL=$1; export OTEL_EXPORTER_OTLP_ENDPOINT=http://127.0.0.1:4318
for cfg in passthrough scrub; do
  f=out_raw.jsonl; [ $cfg = scrub ] && f=out_stored.jsonl; rm -f $f
  $COL --config ch21_$cfg.yaml > col21_$cfg.log 2>&1 & PID=$!; sleep 3
  python3 ch21_send.py | tail -1; sleep 4
  kill $PID; wait $PID 2>/dev/null; sleep 1
  echo "== $cfg"; python3 ch21_scan.py $f; echo
done
echo "== One scrubbed span, as stored"
jq -c '.resourceSpans[0].scopeSpans[0].spans[] | select(.attributes[]? | select(.key=="url.full")) | [.attributes[] | {(.key): .value.stringValue}] | add' out_stored.jsonl | head -1
jq -c '.resourceSpans[0].scopeSpans[0].spans[] | select(.attributes[]? | select(.key=="exception.message")) | [.attributes[] | {(.key): .value.stringValue}] | add' out_stored.jsonl | head -1
