"""Chapter 12 lab, part 3: a MODEL of trace search. Tempo 3 built and started here, but its ingest path needs a Kafka-compatible queue that this
environment does not have, so no traces could be stored in it. This script builds the same 400 traces as ch12_tempo_send.py in memory and answers the
searches of Section 12.4 with plain Python, in the shape TraceQL would express them (the TraceQL text is printed next to each answer, unrun)."""
import json, sys
rows = [json.loads(l) for l in open(sys.argv[1])]
slow = [r for r in rows if r["region"] == "ES-Madrid" and r["app"] == "android-5.3.0"][:60]
rest = [r for r in rows if not (r["region"] == "ES-Madrid" and r["app"] == "android-5.3.0")][:340]
traces = []
for i, r in enumerate(sorted(slow + rest, key=lambda r: r["t"])):
    d = r["ms"]; a = {"stagedoor.region": r["region"], "stagedoor.app.version": r["app"]}
    traces.append(dict(id=f"{i:032x}", spans=[
        dict(svc="gateway", name="POST /checkout", parent=None, ms=d, attrs=a), dict(svc="checkout", name="POST /checkout", parent=0, ms=d - 4, attrs=a),
        dict(svc="checkout", name="hold seat", parent=1, ms=5, attrs={}), dict(svc="payments", name="POST /charge", parent=1, ms=d - 20, attrs={})]))
def anc(t, i):                                      # indexes of all ancestors of span i
    out, p = [], t["spans"][i]["parent"]
    while p is not None: out.append(p); p = t["spans"][p]["parent"]
    return out
print(f"{len(traces)} traces, {sum(len(t['spans']) for t in traces)} spans\n")
def show(label, traceql, hits): print(f"{label}\n   TraceQL (not run): {traceql}\n   matching traces: {len(hits)}")
show("1. root took longer than 3 s", '{ resource.service.name = "gateway" && duration > 3s }',
     [t for t in traces if t["spans"][0]["ms"] > 3000])
show("2. touched Madrid on android-5.3.0", '{ span.stagedoor.region = "ES-Madrid" && span.stagedoor.app.version = "android-5.3.0" }',
     [t for t in traces if any(s["attrs"].get("stagedoor.region") == "ES-Madrid" and s["attrs"].get("stagedoor.app.version") == "android-5.3.0" for s in t["spans"])])
show("3. a gateway span with a descendant payments span over 3 s", '{ resource.service.name = "gateway" } >> { resource.service.name = "payments" && duration > 3s }',
     [t for t in traces if any(s["svc"] == "payments" and s["ms"] > 3000 and 0 in anc(t, i) for i, s in enumerate(t["spans"]))])
show("4. Lisbon requests over 3 s (nothing expected)", '{ span.stagedoor.region = "PT-Lisbon" && duration > 3s }',
     [t for t in traces if any(s["attrs"].get("stagedoor.region") == "PT-Lisbon" and s["ms"] > 3000 for s in t["spans"])])
by = {}
for t in traces: by.setdefault(t["spans"][0]["attrs"]["stagedoor.app.version"], []).append(t["spans"][0]["ms"])
print("5. p99 of the root span's duration by app version\n   TraceQL metrics (not run): { resource.service.name = \"gateway\" } | quantile_over_time(duration, .99) by (span.stagedoor.app.version)")
for k, v in sorted(by.items()):
    v.sort(); print(f"   {k:<15} {v[min(len(v) - 1, int(len(v) * .99))] / 1000:6.2f} s   ({len(v)} traces)")
slowest = max(traces, key=lambda t: t["spans"][0]["ms"])
print("6. the slowest trace as a tree")
for i, s in enumerate(slowest["spans"]): print("   " + "  " * len(anc(slowest, i)) + f"{s['svc']}  {s['name']}  {s['ms']} ms")
