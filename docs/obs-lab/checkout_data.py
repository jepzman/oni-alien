"""The sample data for chapters 1 and 4: checkout requests during Stagedoor's on-sale of Fri 17 Nov 2028, 10:00-10:30.
Deterministic (seed 2028). Writes checkout.jsonl, one JSON object per request: t (seconds after 10:00), region, app, status, ms."""
import json, math, random, sys

def make(n=60000, seed=2028):
    rnd = random.Random(seed)
    regions = [("PT-Lisbon", .38), ("PT-Porto", .22), ("ES-Madrid", .11), ("ES-Barcelona", .12), ("other", .17)]
    apps = [("web", .46), ("ios-5.3.0", .20), ("android-5.3.0", .18), ("android-5.2.4", .16)]
    def pick(table):
        x, acc = rnd.random(), 0
        for name, p in table:
            acc += p
            if x < acc:
                return name
        return table[-1][0]
    rows = []
    for _ in range(n):
        t = round(rnd.random() ** 1.6 * 1800, 1)          # busier at the start of the on-sale
        region, app = pick(regions), pick(apps)
        slow = region == "ES-Madrid" and app == "android-5.3.0"
        median, sigma = (4800, .45) if slow else (310, .55)
        ms = int(rnd.lognormvariate(math.log(median), sigma))
        status = 200
        if rnd.random() < (.03 if slow else .0012):
            status = rnd.choice([500, 502, 504])
        rows.append(dict(t=t, region=region, app=app, status=status, ms=ms))
    rows.sort(key=lambda r: r["t"])
    return rows

if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "checkout.jsonl"
    with open(out, "w") as f:
        for r in make():
            f.write(json.dumps(r, separators=(",", ":")) + "\n")
    print("wrote", out)
