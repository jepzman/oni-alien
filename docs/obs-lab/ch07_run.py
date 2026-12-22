"""Runs the four processes of Lab 7 once, in a given mode (ok | payments | queue), and prints what the span files hold."""
import json, os, shutil, subprocess, sys, time, glob
import requests
mode = sys.argv[1]; out = f"run_{mode}"; shutil.rmtree(out, ignore_errors=True); os.makedirs(out)
env = dict(os.environ, BREAK="" if mode == "ok" else mode)
procs = [subprocess.Popen([sys.executable, "ch07_services.py", r, out], env=env) for r in ("payments", "checkout", "gateway")]
time.sleep(3)
for i in range(6):
    requests.post("http://127.0.0.1:8201/checkout", json={"order": 1000 + i}, headers={"x-region": "ES-Madrid" if i % 3 == 2 else "PT-Lisbon"})
time.sleep(1.5)
subprocess.run([sys.executable, "ch07_services.py", "worker", out], env=env)
for p in procs: p.terminate()
for p in procs: p.wait()

spans = [json.loads(l) for f in sorted(glob.glob(f"{out}/spans_*.jsonl")) for l in open(f)]
traces = {}
for s in spans: traces.setdefault(s["trace_id"], []).append(s)
print(f"mode={mode}: {len(spans)} spans in {len(traces)} traces (6 checkouts were sent)")
def show(ss, indent=2):
    by = {}
    for s in ss: by.setdefault(s["parent_id"], []).append(s)
    ids = {s["span_id"] for s in ss}
    roots = [s for s in ss if s["parent_id"] not in ids]
    def walk(s, d):
        print(f"{' ' * indent}{'  ' * d}{s['service']:<9} {s['name']:<24} {s['ms']:6.1f} ms  {s['kind']}")
        for c in sorted(by.get(s["span_id"], []), key=lambda x: x["start_ms"]): walk(c, d + 1)
    for r in sorted(roots, key=lambda x: x["start_ms"]): walk(r, 0)
first = min(traces.values(), key=lambda ss: min(s["start_ms"] for s in ss) if any(s["service"] == "gateway" for s in ss) else 1e18)
print("first checkout's trace:"); show(first)
orph = [t for t in traces.values() if not any(s["service"] == "gateway" for s in t)]
print(f"traces that do not start at the gateway: {len(orph)}")
for t in orph[:1]: print("  one of them:"); show(t, 4)
