#!/usr/bin/env bash
# Lab 10: build the data directory from the OpenMetrics file and start the two Prometheus instances.
# Usage: bash ch10_start.sh /path/to/prometheus /path/to/promtool friday.om
PROM=$1; PROMTOOL=$2; OM=$3
rm -rf pdata ldata && mkdir pdata ldata
$PROMTOOL tsdb create-blocks-from openmetrics "$OM" pdata
$PROM --config.file=ch10_friday.yml --storage.tsdb.path=pdata --web.listen-address=127.0.0.1:9090 --storage.tsdb.retention.time=3650d > promA.log 2>&1 &
$PROM --config.file=ch10_live.yml   --storage.tsdb.path=ldata --web.listen-address=127.0.0.1:9091 > promB.log 2>&1 &
sleep 5; curl -s 127.0.0.1:9090/-/ready; curl -s 127.0.0.1:9091/-/ready
