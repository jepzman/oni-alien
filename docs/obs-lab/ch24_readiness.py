"""Chapter 24 lab: a readiness review for an on-sale, run as code. Each automatic check reads the artefacts of the earlier labs (rules, tests, dashboards, Collector
configurations, the conformance linter, the series count) and reports PASS or FAIL with its evidence. Items a script cannot judge are listed as MANUAL, to be
attested by a person. Usage: ch24_readiness.py /path/to/promtool"""
import json, re, subprocess, sys, yaml
PROMTOOL = sys.argv[1]
import stagedoor_otel
results = []
def run(cmd): return subprocess.run(cmd, capture_output=True, text=True)
def check(name, fn):
    try: ok, evidence = fn()
    except Exception as e: ok, evidence = False, f"{type(e).__name__}: {e}"
    results.append((name, "PASS" if ok else "FAIL", evidence))

def conventions():
    r = run([sys.executable, "ch23_lint.py", "fleet_after"]); return r.returncode == 0, r.stdout.splitlines()[0]
def rules_and_tests():
    out = []
    for rules, test in (("ch16_alerts.yml", "ch16_test.yml"), ("ch21_alerts.yml", "ch21_test.yml"), ("ch22_alerts.yml", "ch22_test.yml")):
        c, t = run([PROMTOOL, "check", "rules", rules]), run([PROMTOOL, "test", "rules", test])
        out.append((c.returncode == 0 and t.returncode == 0, f"{rules}: check {'ok' if c.returncode == 0 else 'FAILED'}, tests {'ok' if t.returncode == 0 else 'FAILED'}"))
    return all(o for o, _ in out), "; ".join(e for _, e in out)
def thresholds_are_buckets():
    need = {0.5, 1.0, 3.0}; have = set(stagedoor_otel.DURATION_BOUNDS)
    return need <= have, f"SLO thresholds {sorted(need)} s are bucket boundaries of {sorted(have)}"
def dashboard():
    d = json.load(open("checkout-fan-experience.json")); bad = []
    for p in d["panels"]:
        if not p["targets"] or not all(t["expr"].strip() for t in p["targets"]): bad.append(p["title"])
        for t in p["targets"]:
            for le in re.findall(r'le="([^"]+)"', t["expr"]):
                if le != "+Inf" and float(le) not in stagedoor_otel.DURATION_BOUNDS: bad.append(f"{p['title']} uses le={le}")
    return not bad, f"{len(d['panels'])} panels, every query present, every le a bucket boundary" if not bad else f"problems: {bad}"
def collector_configs():
    notes, ok = [], True
    for f in ("ch08_gateway.yaml", "ch20_tail.yaml", "ch21_scrub.yaml"):
        cfg = yaml.safe_load(open(f)); procs = cfg["service"]["pipelines"]["traces"]["processors"]
        good = procs[0] == "memory_limiter" and procs[-1] == "batch"
        ok &= good; notes.append(f"{f}: {' > '.join(procs)}")
    return ok, "memory_limiter first and batch last in " + "; ".join(notes)
def scrub_before_export():
    cfg = yaml.safe_load(open("ch21_scrub.yaml")); procs = cfg["service"]["pipelines"]["traces"]["processors"]
    return {"attributes/known", "transform/scrub"} <= set(procs), "attributes/known and transform/scrub run before the exporter"
def tail_sampling_policies():
    cfg = yaml.safe_load(open("ch20_tail.yaml")); pol = cfg["processors"]["tail_sampling"]["policies"]
    types = {p["type"] for p in pol}
    return {"status_code", "latency", "probabilistic"} <= types, f"policies: {', '.join(p['name'] for p in pol)}"
def series_budget():
    out = run([PROMTOOL, "tsdb", "analyze", "pdata"]).stdout + run([PROMTOOL, "tsdb", "analyze", "pdata"]).stderr
    n = int(re.search(r"Total Series: (\d+)", out).group(1)); budget = 50_000
    return n < budget, f"{n} series for the checkout histogram and its rules, against a soft budget of {budget:,} per service"
def capacity():                                    # ASSUMPTIONS, stated in the chapter
    admission, spans_per_request, wait_s, bytes_per_span = 900, 6, 10, 500
    spans_s = admission * spans_per_request; mem_mb = spans_s * wait_s * bytes_per_span / 1e6
    per_replica_spans_s, limit_mib, replicas = 20_000, 400, 3
    ok = spans_s / replicas < per_replica_spans_s and mem_mb / replicas * 3 < limit_mib       # a factor of 3 for overheads
    return ok, f"{spans_s:,} spans/s at {admission}/s admission; tail-sampler memory about {mem_mb:.0f} MB in total ({mem_mb / replicas * 3:.0f} MB per replica with a x3 margin, limit {limit_mib} MiB); {replicas} replicas (assumed 20,000 spans/s each)"
for name, fn in (("Conventions: the fleet conforms (Ch. 23)", conventions), ("Alert rules check and pass their unit tests (Ch. 16, 21, 22)", rules_and_tests),
                 ("SLO thresholds are histogram bucket boundaries (Ch. 4, 15)", thresholds_are_buckets), ("Checkout dashboard: queries present, buckets valid (Ch. 11)", dashboard),
                 ("Collector: memory limiter first, batch last (Ch. 8)", collector_configs), ("Collector: scrubbing runs before export (Ch. 21)", scrub_before_export),
                 ("Collector: tail sampling keeps errors, slow, and a share of the rest (Ch. 20)", tail_sampling_policies),
                 ("Series within budget (Ch. 20)", series_budget), ("Telemetry pipeline capacity for the sale (Ch. 21, assumptions)", capacity)):
    check(name, fn)
w = max(len(n) for n, _, _ in results)
print("AUTOMATIC CHECKS")
for n, s, e in results: print(f"  {s}  {n:<{w}}\n        {e}")
print(f"\n  {sum(s == 'PASS' for _, s, _ in results)} of {len(results)} automatic checks pass\n")
print("MANUAL ATTESTATIONS (a person signs each; a script cannot judge them)")
for item in ("Every page-level alert has a runbook and a dashboard link; on-call has read them (Ch. 17)",
             "The on-call rotation covers the day and the following Monday; the secondary is named (Ch. 18)",
             "A fire drill reached the real pager in the last quarter; the dead man's switch is green (Ch. 17, 21)",
             "The synthetic probe's test event is not on sale and its sandbox account works (Ch. 9)",
             "The payment provider's contact and the admission-control runbook are current (Ch. 22)",
             "A status-page message is drafted for a slow checkout (Ch. 18)"):
    print(f"  [ ]  {item}")
sys.exit(0 if all(s == "PASS" for _, s, _ in results) else 1)
