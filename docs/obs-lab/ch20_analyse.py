"""Lab 20: compare three ways to keep about a tenth of the traces: head sampling (a coin flip at the start), tail sampling as run by the Collector (read from its output file),
and what is lost. Reads the original traces (for the truth) and the Collector's file exporter output."""
import json, random, sys
from collections import defaultdict
orig = defaultdict(list)
for l in open(sys.argv[1]):
    s = json.loads(l); orig[s["trace_id"]].append(s)
root = {t: next(s for s in ss if s["parent_id"] is None) for t, ss in orig.items()}
def kind(t):
    r = root[t]
    if r["ms"] > 3000: return "slow (over 3 s)"
    if any(s["status"] == "ERROR" for s in orig[t]): return "fast, with an error span"
    return "ordinary"
truth = defaultdict(int)
for t in orig: truth[kind(t)] += 1
rnd = random.Random(1)
head = defaultdict(int)
for t in orig:
    if rnd.random() < .10: head[kind(t)] += 1
# what the Collector kept: every span carries lab.source_trace, the id the trace had in the original file
kept = set()
for l in open(sys.argv[2]):
    d = json.loads(l)
    for rs in d.get("resourceSpans", []):
        for ss in rs["scopeSpans"]:
            for s in ss["spans"]:
                for at in s.get("attributes", []):
                    if at["key"] == "lab.source_trace": kept.add(at["value"]["stringValue"])
tail = defaultdict(int)
for t in kept: tail[kind(t)] += 1
kept_roots = kept
print(f"\n{'kind of trace':<30}{'all':>7}{'head 10%':>10}{'  kept':>7}{'tail (Collector)':>19}{'  kept':>7}")
for k in ("slow (over 3 s)", "fast, with an error span", "ordinary"):
    print(f"{k:<30}{truth[k]:>7}{head[k]:>10}{100 * head[k] / max(truth[k], 1):>6.0f}%{tail[k]:>19}{100 * tail[k] / max(truth[k], 1):>6.0f}%")
tot_h, tot_t = sum(head.values()), len(kept_roots)
print(f"{'total traces stored':<30}{sum(truth.values()):>7}{tot_h:>10}{'':>7}{tot_t:>19}")
