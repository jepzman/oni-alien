#!/usr/bin/env bash
# Lab 20: run the tail-sampling Collector, replay 3,000 traces through it, and see which traces were kept. Usage: bash ch20_run.sh /path/to/otelcol-lab ch19_traces.jsonl
COL=$1; DATA=$2; export OTEL_EXPORTER_OTLP_ENDPOINT=http://127.0.0.1:4318
rm -f out_sampled.jsonl
$COL --config ch20_tail.yaml > col20.log 2>&1 & PID=$!; sleep 3
python3 ch20_send.py "$DATA" 2>&1 | tail -1
sleep 14
echo; echo "== What the Collector's tail sampler decided (its own counters)"
curl -s 127.0.0.1:8888/metrics | grep -E '^otelcol_processor_tail_sampling_count_traces_sampled.*decision="sampled"' | sed -E 's/.*policy="([^"]*)".*\} ([0-9]+)/  policy \1: \2 traces voted to keep/'
kill $PID; wait $PID 2>/dev/null
python3 ch20_analyse.py "$DATA" out_sampled.jsonl
