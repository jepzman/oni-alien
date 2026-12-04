"""Chapter 12 lab: pushes Friday's 60,000 requests to Loki as JSON log lines, with real 2028 timestamps.
Labels (indexed): service, level. Everything else is in the line (region, app, ms...), and trace_id goes in as structured metadata.
Also pushes 5,000 lines a second way, with request_id as a LABEL, to show what that costs."""
import hashlib, json, sys, time, urllib.error, urllib.request
rows = [json.loads(l) for l in open(sys.argv[1])]
BASE = 1858068000                                          # 2028-11-17T10:00:00Z
def push(streams):
    req = urllib.request.Request("http://127.0.0.1:3100/loki/api/v1/push", data=json.dumps({"streams": streams}).encode(), headers={"Content-Type": "application/json"})
    urllib.request.urlopen(req).read()
def line(i, r):
    tid = hashlib.md5(str(i).encode()).hexdigest()
    body = json.dumps({"event": "request done", "route": "/checkout", "region": r["region"], "app": r["app"], "status": r["status"], "ms": r["ms"]}, separators=(",", ":"))
    return str(int((BASE + r["t"]) * 1e9) + i % 1000), body, {"trace_id": tid}
t0 = time.time()
by_level = {"info": [], "error": []}
for i, r in enumerate(rows):
    by_level["error" if r["status"] >= 500 else "info"].append(line(i, r))
for lvl, vals in by_level.items():
    for k in range(0, len(vals), 5000):
        push([{"stream": {"service": "checkout", "level": lvl}, "values": [list(v) for v in vals[k:k + 5000]]}])
print(f"pushed {len(rows)} lines into 2 streams (service, level) in {time.time() - t0:.1f} s")
t0 = time.time()
hc = [dict(stream={"service": "checkout-hc", "request_id": hashlib.md5(str(i).encode()).hexdigest()[:12]}, values=[[line(i, r)[0], line(i, r)[1]]]) for i, r in enumerate(rows[:5000])]
accepted, why = 0, ""
for k in range(0, len(hc), 500):
    try:
        push(hc[k:k + 500]); accepted += 500
    except urllib.error.HTTPError as e:
        why = e.read().decode().strip().splitlines()[0][:230]; break
print(f"pushed {accepted} of 5000 lines (one stream each, request_id as a label) in {time.time() - t0:.1f} s")
if why: print("Loki refused the rest with HTTP 429:", why)
