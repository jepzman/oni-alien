#!/usr/bin/env bash
# Lab 14: USE metrics for this machine from the node exporter, and joins on labels with the hand-written Kubernetes sample.
# Usage: bash ch14_run.sh /path/to/prometheus /path/to/node_exporter
PROM=$1; NODE=$2; P=http://127.0.0.1:9094
rm -rf kdata && mkdir kdata
$NODE --web.listen-address=127.0.0.1:9100 --collector.disable-defaults --collector.cpu --collector.meminfo --collector.filesystem --collector.loadavg --collector.diskstats --collector.netdev > node.log 2>&1 & N=$!
python3 ch14_sample_server.py & S=$!
$PROM --config.file=ch14_prometheus.yml --storage.tsdb.path=kdata --web.listen-address=127.0.0.1:9094 > promK.log 2>&1 & K=$!
python3 -c "
import time
t=time.time()
while time.time()-t<34: sum(i*i for i in range(200000))      # burn some CPU for 20 s so the USE numbers move
" &
sleep 36
q() { echo; echo "# $1"; curl -s -G "$P/api/v1/query" --data-urlencode "query=$2" | jq -r '.data.result[] | "  " + ((.metric | del(.__name__, .instance, .job) | to_entries | map(.key + "=" + .value) | join(" ")) // "") + "  =>  " + (.value[1] | tonumber | (. * 100 | round / 100 | tostring))'; }
echo "=== USE for this machine (real node exporter) ==="
q "1. CPU utilisation: share of time not idle, over 20 s"                'sum(rate(node_cpu_seconds_total{mode!="idle"}[20s])) / count(node_cpu_seconds_total{mode="idle"})'
q "2. CPU saturation: 1-minute load average per core"                    'node_load1 / scalar(count(node_cpu_seconds_total{mode="idle"}))'
q "3. memory utilisation: share not available"                           '1 - node_memory_MemAvailable_bytes / node_memory_MemTotal_bytes'
q "4. disk utilisation of the root filesystem (share used)"              '1 - node_filesystem_avail_bytes{mountpoint="/"} / node_filesystem_size_bytes{mountpoint="/"}'
q "5. will the root filesystem fill within 4 hours? (predict_linear, free bytes in 4 h; negative = yes)" 'predict_linear(node_filesystem_avail_bytes{mountpoint="/"}[20s], 4*3600) / 1e9'
echo; echo "=== Joins on labels (hand-written kube-state-metrics sample) ==="
q "6. CPU used by pod, in cores"                                          'sum by (namespace, pod) (rate(container_cpu_usage_seconds_total[20s]))'
q "7. the same, with the pod's team and version joined in"               'sum by (namespace, pod) (rate(container_cpu_usage_seconds_total[20s])) * on (namespace, pod) group_left (label_team, label_app_kubernetes_io_version) kube_pod_labels'
q "8. CPU used as a share of CPU requested, by pod"                      'sum by (namespace, pod) (rate(container_cpu_usage_seconds_total[20s])) / on (namespace, pod) sum by (namespace, pod) (kube_pod_container_resource_requests{resource="cpu"})'
q "9. CPU requested, summed per team (join through kube_pod_labels)"     'sum by (label_team) (kube_pod_container_resource_requests{resource="cpu"} * on (namespace, pod) group_left (label_team) kube_pod_labels)'
kill $N $S $K 2>/dev/null; wait 2>/dev/null
