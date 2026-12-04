"""Chapter 16 lab, part 2: the latency burn rate on Friday's data, overall and by segment, at three moments (real Prometheus, instance A).
Latency objective: 99% of requests within 3 s, so the budget is 0.01 and burn rate = (1 - SLI) / 0.01. Window: 5 minutes. Paging threshold: 14.4."""
import json, urllib.parse, urllib.request
B = "http_server_request_duration_seconds_bucket"
def burn(by, t):
    g = f"sum by ({by}) " if by else "sum "
    expr = f'1 - {g}(rate({B}{{le="3.0"}}[5m])) / {g}(rate({B}{{le="+Inf"}}[5m]))'
    url = "http://127.0.0.1:9090/api/v1/query?" + urllib.parse.urlencode(dict(query=expr, time=t))
    r = json.load(urllib.request.urlopen(url))["data"]["result"]
    return {tuple(x["metric"].values()): float(x["value"][1]) / 0.01 for x in r}
print(f"{'segment':<34}{'10:05':>9}{'10:15':>9}{'10:25':>9}   pages (>= 14.4)?")
rows = []
for label, by in (("everyone", ""), ("by app version", "app_version"), ("by region", "region"), ("by region and app version", "region, app_version")):
    ts = [burn(by, f"2028-11-17T{h}:00Z") for h in ("10:05", "10:15", "10:25")]
    top = max(ts[0], key=ts[0].get)
    rows.append((label, " / ".join(top) if top else "all fans", [t.get(top, 0) for t in ts]))
for label, top, vals in rows:
    print(f"{label:<34}" + "".join(f"{v:9.1f}" for v in vals) + f"   {'YES' if min(vals) >= 14.4 else 'no '}   worst segment: {top}")
