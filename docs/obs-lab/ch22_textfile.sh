#!/usr/bin/env bash
# Lab 22, part 1: a job reports through the node exporter's textfile collector. Usage: bash ch22_textfile.sh /path/to/node_exporter
mkdir -p tf && rm -f tf/*.prom
$1 --web.listen-address=127.0.0.1:9100 --collector.disable-defaults --collector.textfile --collector.textfile.directory=$PWD/tf > node22.log 2>&1 & N=$!
sleep 2
echo "== 1. The payouts job runs and reports"
python3 ch22_job.py tf payouts 412
sleep 1; curl -s 127.0.0.1:9100/metrics | grep -E '^stagedoor_job' | awk '{printf "  %-62s %.0f\n", $1, $2}'
sleep 3
echo; echo "== 2. A run that fails: the success timestamp is not refreshed (the old success time is carried forward; the run time moves on)"
python3 ch22_job.py tf payouts 0 fail
sleep 1; curl -s 127.0.0.1:9100/metrics | grep -E '^stagedoor_job' | awk '{printf "  %-62s %.0f\n", $1, $2}'
echo; echo "== 3. A run that 'succeeds' but processed nothing (an empty config): the case freshness alone cannot see"
python3 ch22_job.py tf payouts 0
sleep 1; curl -s 127.0.0.1:9100/metrics | grep -E '^stagedoor_job_items'
kill $N; wait $N 2>/dev/null
