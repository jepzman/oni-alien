"""Chapter 4 lab: histograms, percentiles and what bucket choice does to them. Uses prometheus_client (0.26) to record,
and a Python re-implementation of Prometheus's histogram_quantile (linear interpolation inside a bucket) to read.
Prometheus itself is not run here."""
import json, sys
from prometheus_client import CollectorRegistry, Counter, Gauge, Histogram, generate_latest

rows = [json.loads(l) for l in open(sys.argv[1])]

LAYOUTS = {
    "client default": (.005, .01, .025, .05, .075, .1, .25, .5, .75, 1, 2.5, 5, 7.5, 10),
    "tuned":          (.1, .2, .3, .5, .75, 1, 1.5, 2, 3, 5, 8, 12, 20),
    "too coarse":     (.5, 1, 10),
}

def record(buckets, rs):
    reg = CollectorRegistry()
    h = Histogram("checkout_duration_seconds", "Checkout request duration", buckets=buckets, registry=reg)
    for r in rs: h.observe(r["ms"] / 1000)
    return reg

def cumulative(reg):
    """The (le, cumulative count) pairs from the exposition text: what Prometheus would scrape."""
    out = []
    for line in generate_latest(reg).decode().splitlines():
        if line.startswith("checkout_duration_seconds_bucket"):
            le = line.split('le="')[1].split('"')[0]
            out.append((float("inf") if le == "+Inf" else float(le), float(line.rsplit(" ", 1)[1])))
    return out

def histogram_quantile(q, buckets):
    total = buckets[-1][1]; rank = q * total; prev_le, prev_c = 0.0, 0.0
    for le, c in buckets:
        if c >= rank:
            if le == float("inf"): return prev_le          # Prometheus returns the highest finite bound
            return prev_le + (le - prev_le) * (rank - prev_c) / (c - prev_c)
        prev_le, prev_c = le, c

def true_q(rs, q):
    ms = sorted(r["ms"] for r in rs); return ms[min(len(ms) - 1, int(len(ms) * q))] / 1000

print("== 1. What the scrape looks like (tuned buckets, all requests)")
reg = record(LAYOUTS["tuned"], rows)
for line in generate_latest(reg).decode().splitlines():
    if line.startswith(("checkout_duration_seconds_bucket", "checkout_duration_seconds_count", "checkout_duration_seconds_sum")): print(line)

print("\n== 2. True percentiles against estimates from three bucket layouts (seconds)")
print(f"{'':<16}{'p50':>7}{'p95':>7}{'p99':>7}")
print(f"{'true':<16}" + "".join(f"{true_q(rows, q):>7.2f}" for q in (.5, .95, .99)))
for name, b in LAYOUTS.items():
    c = cumulative(record(b, rows))
    print(f"{name:<16}" + "".join(f"{histogram_quantile(q, c):>7.2f}" for q in (.5, .95, .99)) + f"   ({len(b)} buckets)")

print("\n== 3. The average of two instances' p99 is not the p99 (two gateways; Spain routed to gw-b, an invented split)")
a = [r for r in rows if not r["region"].startswith("ES")]; b = [r for r in rows if r["region"].startswith("ES")]
tuned = LAYOUTS["tuned"]
pa, pb = (histogram_quantile(.99, cumulative(record(tuned, x))) for x in (a, b))
merged = [(le, ca + cb) for (le, ca), (_, cb) in zip(cumulative(record(tuned, a)), cumulative(record(tuned, b)))]
print(f"gw-a  {len(a):>6} requests  p99 {pa:5.2f} s")
print(f"gw-b  {len(b):>6} requests  p99 {pb:5.2f} s")
print(f"average of the two p99s        {(pa + pb) / 2:5.2f} s   <- wrong")
print(f"p99 of the merged histogram    {histogram_quantile(.99, merged):5.2f} s   <- add the bucket counts, then take the quantile")
print(f"true p99 of all requests       {true_q(rows, .99):5.2f} s")

print("\n== 4. A counter and a gauge")
reg = CollectorRegistry()
c = Counter("checkout_requests", "Checkout requests", ["status"], registry=reg)
g = Gauge("waiting_room_depth", "Fans waiting for admission", registry=reg)
for r in rows: c.labels(status=str(r["status"])).inc()
g.set(41873)
print("\n".join(l for l in generate_latest(reg).decode().splitlines() if not l.endswith("created") and "_created" not in l))
