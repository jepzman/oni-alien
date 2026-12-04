"""Chapter 1 lab: what the dashboard showed, and what it hid. Reads checkout.jsonl (see checkout_data.py)."""
import json, sys
from collections import defaultdict

rows = [json.loads(l) for l in open(sys.argv[1])]

def pct(sorted_ms, q):
    return sorted_ms[min(len(sorted_ms) - 1, int(len(sorted_ms) * q))]

def summary(rs):
    ms = sorted(r["ms"] for r in rs)
    errs = sum(1 for r in rs if r["status"] >= 500)
    return dict(n=len(rs), mean=sum(ms) / len(ms), p50=pct(ms, .5), p95=pct(ms, .95), p99=pct(ms, .99), err=100 * errs / len(rs))

# 1. The three numbers on the Checkout dashboard, with the thresholds that colour them green.
s = summary(rows)
print("What the Checkout dashboard showed (10:00-10:30, all fans)")
print(f"  average latency   {s['mean']:7.0f} ms   (green below 1000)")
print(f"  p95 latency       {s['p95']:7.0f} ms   (green below 2000)")
print(f"  error rate        {s['err']:7.2f} %    (green below 1)")
print()
print("What it did not show")
print(f"  p99 latency       {s['p99']:7.0f} ms")
print(f"  fans who waited over 3 s: {sum(1 for r in rows if r['ms'] > 3000)} of {len(rows)}")
print()

# 2. The same requests, cut by one attribute at a time. Sorted by average latency, worst first.
def table(title, keyf):
    groups = defaultdict(list)
    for r in rows:
        groups[keyf(r)].append(r)
    print(title)
    print(f"  {'slice':<28}{'requests':>9}{'mean ms':>9}{'p95 ms':>8}{'p99 ms':>8}{'err %':>7}")
    for k, rs in sorted(groups.items(), key=lambda kv: -summary(kv[1])["mean"])[:4]:
        x = summary(rs)
        print(f"  {k:<28}{x['n']:>9}{x['mean']:>9.0f}{x['p95']:>8}{x['p99']:>8}{x['err']:>7.2f}")
    print()

table("By region", lambda r: r["region"])
table("By app version", lambda r: r["app"])
table("By region and app version", lambda r: r["region"] + " / " + r["app"])
