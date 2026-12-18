"""Lab 23: the conformance linter. Reads the span files of a fleet, checks each against the conventions of stagedoor_telemetry, prints a scorecard
and exits 1 if anything is non-conforming (so it can gate a pipeline). Usage: ch23_lint.py DIR"""
import glob, json, os, re, sys
from collections import defaultdict
import stagedoor_telemetry as t
UUIDISH = re.compile(r"\b\d{4,}\b|[0-9a-f]{8}-[0-9a-f]{4}")
problems = defaultdict(lambda: defaultdict(int)); services = {}
for path in sorted(glob.glob(os.path.join(sys.argv[1], "*.jsonl"))):
    svc = os.path.basename(path)[:-6]; services[svc] = True
    for line in open(path):
        s = json.loads(line)
        for k in t.REQUIRED_RESOURCE:
            if k not in s["resource"]: problems[svc][f"resource lacks {k}"] += 1
        for k in s["attributes"]:
            p = t.check_attribute_name(k)
            if p: problems[svc][f"attribute {k}: {p}"] += 1
        if UUIDISH.search(s["name"]): problems[svc]["span name contains an identifier"] += 1
bad = {s: p for s, p in problems.items() if p}
print(f"{len(services)} services checked, {len(services) - len(bad)} conform ({100 * (len(services) - len(bad)) / len(services):.0f}%)")
if bad:
    print(f"\n{'service':<20}{'problem'}")
    for svc in sorted(bad):
        for p, n in sorted(bad[svc].items()): print(f"{svc:<20}{p}  ({n} spans)")
    by_rule = defaultdict(set)
    for svc, ps in bad.items():
        for p in ps: by_rule[re.sub(r"attribute \S+:", "attribute:", p)].add(svc)
    print("\nBy rule: services affected")
    for r, ss in sorted(by_rule.items(), key=lambda kv: -len(kv[1])): print(f"   {len(ss):>2}  {r}")
sys.exit(1 if bad else 0)
