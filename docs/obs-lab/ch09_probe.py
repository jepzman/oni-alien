"""Chapter 9 lab, part 2: a synthetic probe that 'buys a ticket' through the lab gateway from three vantage points.
It starts the Lab 7 processes itself. The three 'locations' are just a header here: a real probe runs from different networks.
Probe requests carry x-synthetic so the services mark their spans and a dashboard can leave them out of business numbers."""
import glob, json, os, shutil, statistics, subprocess, sys, time
import requests
out = "run_probe"; shutil.rmtree(out, ignore_errors=True); os.makedirs(out)
procs = [subprocess.Popen([sys.executable, "ch07_services.py", r, out]) for r in ("payments", "checkout", "gateway")]
time.sleep(3)
results = []
for round_ in range(4):
    for loc in ("lisbon", "madrid", "frankfurt"):
        t0 = time.perf_counter(); ok = False
        try:
            r = requests.post("http://127.0.0.1:8201/checkout", json={"order": 0}, headers={"x-region": loc, "x-synthetic": "1"}, timeout=2)
            ok = r.status_code == 200 and r.json().get("ok") is True          # success means the whole purchase, not just a 200
        except requests.RequestException:
            pass
        results.append(dict(round=round_, location=loc, ok=ok, ms=(time.perf_counter() - t0) * 1000))
time.sleep(1)
for p in procs: p.terminate()
for p in procs: p.wait()
print(f"{'location':<11}{'probes':>7}{'ok':>4}{'median ms':>11}{'max ms':>9}")
for loc in ("lisbon", "madrid", "frankfurt"):
    rs = [r for r in results if r["location"] == loc]
    print(f"{loc:<11}{len(rs):>7}{sum(r['ok'] for r in rs):>4}{statistics.median(r['ms'] for r in rs):>11.0f}{max(r['ms'] for r in rs):>9.0f}")
# the alert rule from the chapter: page only if at least 2 of 3 locations fail in the same round
bad_rounds = [i for i in range(4) if sum(not r["ok"] for r in results if r["round"] == i) >= 2]
print("rounds where 2 or more locations failed:", bad_rounds or "none")
spans = [json.loads(l) for f in glob.glob(out + "/spans_*.jsonl") for l in open(f)]
marked = [s for s in spans if s["attributes"].get("stagedoor.synthetic")]
print(f"spans marked stagedoor.synthetic: {len(marked)} of {len(spans)} (the gateway and checkout server spans; the rest are not marked)")
