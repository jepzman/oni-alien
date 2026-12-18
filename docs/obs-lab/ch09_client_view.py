"""Chapter 9 lab, part 1: what the app would report. A MODEL, not a measurement: client-side times are made up by adding a
network time and a render time to the server times of checkout.jsonl (seeded), and the app gives up after 10 seconds.
It shows what a fan-side signal adds to the server-side one."""
import json, math, random, sys
from collections import defaultdict
rnd = random.Random(9)
rows = [json.loads(l) for l in open(sys.argv[1])]
TIMEOUT_MS = 10_000
for r in rows:
    net = rnd.lognormvariate(math.log(70 if r["region"].startswith("ES") else 45), .5)      # round trip, ms
    render = rnd.lognormvariate(math.log(120 if r["app"] != "web" else 200), .4)
    r["client_ms"] = r["ms"] + net + render
    r["abandoned"] = r["client_ms"] > TIMEOUT_MS                                              # the app shows "try again"
def p(vals, q): vals = sorted(vals); return vals[min(len(vals) - 1, int(len(vals) * q))]
def line(name, rs):
    srv_ok = 100 * sum(r["status"] < 500 for r in rs) / len(rs)
    cli_ok = 100 * sum(r["status"] < 500 and not r["abandoned"] for r in rs) / len(rs)
    outside = 100 * (1 - sum(r["ms"] for r in rs) / sum(r["client_ms"] for r in rs))
    print(f"{name:<28}{len(rs):>7}{p([r['ms'] for r in rs], .95):>9.0f}{p([r['client_ms'] for r in rs], .95):>9.0f}{srv_ok:>9.2f}{cli_ok:>9.2f}{outside:>9.1f}")
print(f"{'slice':<28}{'requests':>7}{'srv p95':>9}{'app p95':>9}{'srv ok%':>9}{'app ok%':>9}{'outside%':>9}")
line("everyone", rows)
line("Madrid / android-5.3.0", [r for r in rows if r["region"] == "ES-Madrid" and r["app"] == "android-5.3.0"])
line("Madrid / ios-5.3.0", [r for r in rows if r["region"] == "ES-Madrid" and r["app"] == "ios-5.3.0"])
line("Lisbon / web", [r for r in rows if r["region"] == "PT-Lisbon" and r["app"] == "web"])
print("\nfans who saw 'try again' although the server reported success:",
      sum(1 for r in rows if r["abandoned"] and r["status"] < 500), "of", len(rows))
print("(srv = measured at checkout; app = adds network and render; outside% = share of the app's time spent outside the server)")
