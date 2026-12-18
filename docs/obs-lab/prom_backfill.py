"""Turns checkout.jsonl into an OpenMetrics file that promtool can load into a Prometheus data directory, so a real
Prometheus holds Friday's half hour: one histogram, scraped every 15 s from 10:00:00 to 10:30:00 on 2028-11-17 (Lisbon is UTC+0 in November).
Series: http_server_request_duration_seconds{route, region, app_version, status_class} with the tuned buckets of chapter 4."""
import json, sys, datetime
rows = [json.loads(l) for l in open(sys.argv[1])]
BOUNDS = [.1, .2, .3, .5, .75, 1, 1.5, 2, 3, 5, 8, 12, 20]
START = int(datetime.datetime(2028, 11, 17, 10, 0, 0, tzinfo=datetime.timezone.utc).timestamp())
STEP, N = 15, 121                                              # 121 scrapes: 10:00:00 .. 10:30:00
series = {}
for r in rows:
    key = (r["region"], r["app"], "5xx" if r["status"] >= 500 else "2xx")
    s = series.setdefault(key, dict(times=[], secs=[]))
    s["times"].append(r["t"]); s["secs"].append(r["ms"] / 1000)
name = "http_server_request_duration_seconds"
out = [f"# HELP {name} Duration of HTTP server requests.", f"# TYPE {name} histogram", f"# UNIT {name} seconds"]
for (region, app, sc), s in sorted(series.items()):
    lab = f'route="/checkout",region="{region}",app_version="{app}",status_class="{sc}"'
    pairs = sorted(zip(s["times"], s["secs"]))
    for suffix, le in [("_bucket", b) for b in BOUNDS] + [("_bucket", "+Inf")]:
        i = cnt = 0
        for k in range(N):
            t = k * STEP
            while i < len(pairs) and pairs[i][0] <= t:
                if le == "+Inf" or pairs[i][1] <= le: cnt += 1
                i += 1
            out.append(f'{name}{suffix}{{{lab},le="{le}"}} {cnt} {START + t}')
    for suffix, fn in (("_count", lambda p: 1), ("_sum", lambda p: p[1])):
        i = 0; tot = 0.0
        for k in range(N):
            t = k * STEP
            while i < len(pairs) and pairs[i][0] <= t:
                tot += fn(pairs[i]); i += 1
            out.append(f'{name}{suffix}{{{lab}}} {tot:g} {START + t}')
out.append("# EOF")
open(sys.argv[2], "w").write("\n".join(out) + "\n")
print(f"{len(series)} series groups, {len(out)} lines")
