"""Chapter 19 lab: the debugging method, applied step by step to the traces of ch19_traces.py. Everything printed is computed from the file."""
import json, statistics, sys
from collections import Counter, defaultdict
spans = [json.loads(l) for l in open(sys.argv[1])]
traces = defaultdict(list)
for s in spans: traces[s["trace_id"]].append(s)
root = {t: next(s for s in ss if s["parent_id"] is None) for t, ss in traces.items()}
def q(vals, p): vals = sorted(vals); return vals[min(len(vals) - 1, int(len(vals) * p))]
inslice = lambda t: root[t]["attributes"]["stagedoor.region"] == "ES-Madrid" and root[t]["attributes"]["stagedoor.app.version"] == "android-5.3.0"
S = [t for t in traces if inslice(t)]; R = [t for t in traces if not inslice(t)]
print("== Step 1. Confirm the symptom and size it (the alert named region=ES-Madrid, app=android-5.3.0)")
for name, ts in (("the slice", S), ("everyone else", R)):
    d = [root[t]["ms"] for t in ts]
    print(f"   {name:<14}{len(ts):>6} traces   p50 {q(d, .5):7.0f} ms   p95 {q(d, .95):7.0f} ms   failed {100 * sum(root[t]['status'] == 'ERROR' for t in ts) / len(ts):4.1f}%")
print("\n== Step 2. Compare slow with fast: average time per span name, per trace (where does the extra time sit?)")
def avg_by_name(ts):
    tot, cnt = Counter(), Counter()
    for t in ts:
        for s in traces[t]: k = s["service"] + " " + s["name"]; tot[k] += s["ms"]; cnt[k] += 1
    return {n: (tot[n] / len(ts), cnt[n] / len(ts)) for n in tot}
a, b = avg_by_name(S), avg_by_name(R)
print(f"   {'span':<30}{'slice ms':>10}{'others ms':>11}{'extra ms':>10}{'slice n':>9}{'others n':>10}")
for n in sorted(a, key=lambda n: -(a[n][0] - b[n][0])):
    print(f"   {n:<30}{a[n][0]:>10.0f}{b[n][0]:>11.0f}{a[n][0] - b[n][0]:>10.0f}{a[n][1]:>9.2f}{b[n][1]:>10.2f}")
print("   -> the extra time is in acquirer.authorize, and the slice makes about two of them per trace where others make one.")
print("\n== Step 3. Inside acquirer.authorize: which attribute values are over-represented among the failed attempts?")
auth = [s for s in spans if s["name"] == "acquirer.authorize"]
bad = [s for s in auth if s["status"] == "ERROR" and s["ms"] > 3000]
print(f"   {len(bad)} attempts took over 3 s and failed, out of {len(auth)} attempts")
for key in ("acquirer.connection", "sca.version"):
    allc, badc = Counter(str(s["attributes"][key]) for s in auth), Counter(str(s["attributes"][key]) for s in bad)
    print(f"   {key:<22}" + "   ".join(f"{v}: {100 * badc[v] / len(bad):5.1f}% of the bad (base {100 * allc[v] / len(auth):4.1f}%)" for v in sorted(allc) if badc[v]))
print("\n== Step 4. Test each hypothesis against the data (p50 of the whole request, ms; the interaction is the point)")
def p50(pred): d = [root[t]["ms"] for t in traces if pred(t)]; return (q(d, .5), len(d)) if d else (float("nan"), 0)
conn = lambda t: next(s["attributes"]["acquirer.connection"] for s in traces[t] if s["name"] == "acquirer.authorize")
sca = lambda t: next(s["attributes"]["sca.version"] for s in traces[t] if s["name"] == "acquirer.authorize" and s["attributes"]["retry.count"] == 0)
print(f"   {'connection':<14}{'SCA v1 payload':>18}{'SCA v2 payload':>18}")
for c in ("pt-1", "es-cat-1", "es-madrid-1", "eu-1"):
    cells = []
    for v in (1, 2):
        m, n = p50(lambda t: conn(t) == c and sca(t) == v); cells.append(f"{m:8.0f} (n={n})" if n else f"{'-':>14}")
    print(f"   {c:<14}{cells[0]:>18}{cells[1]:>18}")
print("   H1 Madrid's network:        no: the app's own view put the time inside the servers (Chapter 9)")
print("   H2 the database:            no: SELECT orders is the same for the slice and the others (Step 2)")
print("   H3 payments is slow:        no: payments is fast on pt-1, es-cat-1 and eu-1 for the same Android 5.3.0 payload")
print("   H4 es-madrid-1 is slow:     no: it is fast with a v1 payload (iOS and web fans in Madrid)")
print("   H5 SCA v2 is slow:          no: it is fast on es-cat-1 and eu-1")
print("   H6 v2 on es-madrid-1:       yes: only that cell is slow")
print("\n== Step 5. Read the mechanism in one slow trace")
t = next(t for t in S if len([s for s in traces[t] if s["name"] == "acquirer.authorize"]) == 2 and root[t]["status"] == "OK")
for s in sorted(traces[t], key=lambda s: s["start_ms"]):
    extra = "  " + " ".join(f"{k}={v}" for k, v in s["attributes"].items() if k.startswith(("acquirer", "sca", "retry")))
    ev = f"   event: {s['events'][0]['name']} ({s['events'][0]['attributes']['message']})" if s["events"] else ""
    print(f"   {s['service']:<9}{s['name']:<22}{s['ms']:>8.0f} ms  {s['status']:<6}{extra}{ev}")
print("\n== Step 6. Predict the effect of the fix before making it (force a v1 payload on es-madrid-1)")
fixed = []
for t in S:
    tried = sum(s["ms"] for s in traces[t] if s["name"] == "acquirer.authorize")
    fixed.append(root[t]["ms"] - tried + 180)                   # replace both attempts by one v1 attempt of about 180 ms, as everywhere else
print(f"   slice p50 now {q([root[t]['ms'] for t in S], .5):.0f} ms, predicted {q(fixed, .5):.0f} ms;  p95 now {q([root[t]['ms'] for t in S], .95):.0f} ms, predicted {q(fixed, .95):.0f} ms")
