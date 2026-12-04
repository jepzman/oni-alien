"""Chapter 2 lab: one checkout request, seen as a log, a metric and a trace. Standard library only.
Three tiny 'services' (gateway -> checkout -> payments) run in one process and write the three kinds of telemetry."""
import json, random, time
from collections import defaultdict

rnd = random.Random(7)
LOGS, SPANS = [], []
COUNTER = defaultdict(int)                     # http_requests_total{route,status,region}
BUCKETS = [100, 250, 500, 1000, 2500, 5000]    # histogram bucket upper bounds, ms
HIST = defaultdict(lambda: [0] * (len(BUCKETS) + 1))
clock = [0.0]                                  # a fake clock in ms so the output is repeatable

def new_id(n): return "%0*x" % (n, rnd.getrandbits(n * 4))

class Span:
    def __init__(self, name, service, trace_id, parent=None, **attrs):
        self.d = dict(trace_id=trace_id, span_id=new_id(16), parent=parent, service=service, name=name, start=clock[0], attrs=attrs)
    def __enter__(self): return self
    def __exit__(self, *e):
        self.d["ms"] = round(clock[0] - self.d["start"]); SPANS.append(self.d)

def log(service, level, msg, trace_id, **fields):
    LOGS.append(dict(t=round(clock[0]), service=service, level=level, msg=msg, trace_id=trace_id, **fields))

def payments(trace_id, parent, slow):
    with Span("POST /charge", "payments", trace_id, parent.d["span_id"]) as s:
        clock[0] += 3900 if slow else 180
        log("payments", "INFO", "charge authorised", trace_id, provider_ms=int(clock[0] - s.d["start"]))

def checkout(trace_id, parent, slow):
    with Span("hold seat + charge", "checkout", trace_id, parent.d["span_id"]) as s:
        with Span("SELECT seat_holds", "checkout", trace_id, s.d["span_id"]): clock[0] += 12
        payments(trace_id, s, slow)
        with Span("INSERT orders", "checkout", trace_id, s.d["span_id"]): clock[0] += 9

def request(region, slow):
    trace_id = new_id(32)
    start = clock[0]
    with Span("POST /checkout", "gateway", trace_id, route="/checkout", region=region) as root:
        clock[0] += 4
        checkout(trace_id, root, slow)
        clock[0] += 3
    ms = clock[0] - start
    log("gateway", "INFO", "request done", trace_id, route="/checkout", status=200, region=region, ms=round(ms))
    COUNTER[("/checkout", 200, region)] += 1
    HIST[("/checkout", region)][next((i for i, b in enumerate(BUCKETS) if ms <= b), len(BUCKETS))] += 1
    clock[0] += 50
    return trace_id

regions = ["PT-Lisbon"] * 6 + ["ES-Madrid"] * 3
ids = [request(r, slow=(r == "ES-Madrid" and i % 3 == 2)) for i, r in enumerate(regions)]
slow_trace = next(l["trace_id"] for l in LOGS if l["service"] == "gateway" and l["ms"] > 1000)

print("== 1. LOGS: what happened, one line per event (showing the slow request's lines only)")
for l in LOGS:
    if l["trace_id"] == slow_trace: print(json.dumps(l, separators=(",", ":")))
print("\n== 2. METRICS: aggregated counts, no single request survives (after 9 requests)")
for k, v in sorted(COUNTER.items()): print(f'http_requests_total{{route="{k[0]}",status="{k[1]}",region="{k[2]}"}} {v}')
for k, v in sorted(HIST.items()):
    cum = 0
    for b, c in zip(BUCKETS + ["+Inf"], v):
        cum += c; print(f'http_request_duration_ms_bucket{{route="{k[0]}",region="{k[1]}",le="{b}"}} {cum}')
print("\n== 3. TRACES: the same slow request as spans (service, name, start offset, duration)")
t0 = min(s["start"] for s in SPANS if s["trace_id"] == slow_trace)
byid = {x["span_id"]: x for x in SPANS}
def depth_of(s):
    d, p = 0, s["parent"]
    while p: d, p = d + 1, byid[p]["parent"]
    return d
for s in sorted((s for s in SPANS if s["trace_id"] == slow_trace), key=lambda s: (s["start"], depth_of(s))):
    depth = depth_of(s)
    print(f'{"  " * depth}{s["service"]}: {s["name"]:<22} +{round(s["start"] - t0):>4} ms  {s["ms"]:>5} ms')

print("\n== 4. JOINING: one trace id finds the log lines and the spans (metrics join by labels instead)")
print("trace id:", slow_trace)
print("log lines with that id:  ", sum(1 for l in LOGS if l["trace_id"] == slow_trace))
print("spans with that id:      ", sum(1 for s in SPANS if s["trace_id"] == slow_trace))
mine = [s for s in SPANS if s["trace_id"] == slow_trace]
parents = {s["parent"] for s in mine}
print("the slowest leaf span is:", max((s for s in mine if s["span_id"] not in parents), key=lambda s: s["ms"])["name"])

print("\n== 5. CARDINALITY: how many time series one metric creates")
labels = [("route", 12), ("status", 5), ("region", 8)]
n = 1
for name, k in labels:
    n *= k; print(f"  after label {name:<7} ({k:>3} values): {n:>12,} series")
for name, k in [("app_version", 6), ("fan_id", 200000)]:
    n *= k; print(f"  after label {name:<7} ({k:>7,} values): {n:>12,} series")
