"""Chapter 15 lab: SLIs and SLOs on Friday's half hour, asked of a real Prometheus (instance A of Lab 10, :9090).
Request-based SLIs: good events over valid events. The monthly volume for the error-budget part is an ASSUMPTION made for this book."""
import json, urllib.parse, urllib.request
T = "2028-11-17T10:30:00Z"
B, C = "http_server_request_duration_seconds_bucket", "http_server_request_duration_seconds_count"
def q(expr):
    url = "http://127.0.0.1:9090/api/v1/query?" + urllib.parse.urlencode(dict(query=expr, time=T))
    return json.load(urllib.request.urlopen(url))["data"]["result"]
def one(expr, by=None):
    r = q(expr)
    return float(r[0]["value"][1]) if not by else {x["metric"][by]: float(x["value"][1]) for x in r}
W = "[31m]"
# SLI 1, availability: requests that did not fail with a 5xx, over all requests.
avail = lambda sel="": f'1 - sum(rate({C}{{status_class="5xx"{sel}}}{W})) / sum(rate({C}{{{sel.lstrip(",")}}}{W}))'
# SLI 2, latency: requests that finished within 3 s, over all requests. 3.0 is a bucket boundary, so this is exact, not estimated.
fast = lambda sel="": f'sum(rate({B}{{le="3.0"{sel}}}{W})) / sum(rate({B}{{le="+Inf"{sel}}}{W}))'
SLO_AVAIL, SLO_FAST = 0.998, 0.99        # 99.9% was the first draft: normal traffic sits barely above it (see 1b), so the objective is 99.8%
print("== 1. The SLIs for the half hour, against the objectives")
a, f = one(avail()), one(fast())
print(f"   availability   {a:.4%}   objective {SLO_AVAIL:.2%}   {'MET' if a >= SLO_AVAIL else 'MISSED'}")
print(f"   latency <= 3 s {f:.4%}   objective {SLO_FAST:.2%}   {'MET' if f >= SLO_FAST else 'MISSED'}")
a_rest = one(avail(',app_version!="android-5.3.0"'))
print(f"   (1b) availability of everyone except android-5.3.0: {a_rest:.4%}  -> normal traffic sits barely above 99.9% (web alone is below it), so 99.9% leaves no budget")
print("\n== 2. The same latency SLI, cut by app version (the objective is per product, but look at the slices)")
lat = one(f'sum by (app_version) (rate({B}{{le="3.0"}}{W})) / sum by (app_version) (rate({B}{{le="+Inf"}}{W}))', "app_version")
av = one(f'1 - sum by (app_version) (rate({C}{{status_class="5xx"}}{W})) / sum by (app_version) (rate({C}{W}))', "app_version")
print(f"   {'':<15}{'latency':>9}{'':>8}{'availability':>14}")
for k in sorted(lat):
    print(f"   {k:<15}{lat[k]:9.3%}  {'MET   ' if lat[k] >= SLO_FAST else 'MISSED'}{av[k]:12.3%}  {'MET' if av[k] >= SLO_AVAIL else 'MISSED'}")
print("\n== 3. Why 3.0 must be a bucket boundary")
for le in ("3.0", "2.5"):
    r = q(f'sum(rate({B}{{le="{le}"}}{W}))')
    print(f"   le={le}: " + (f"{float(r[0]['value'][1]):.1f} requests per second at or under {le} s" if r else "no series: there is no bucket there, so this SLI cannot be computed"))
print("\n== 4. Error budget arithmetic (ASSUMPTION: 2,000,000 checkout requests in the 30-day window)")
month = 2_000_000
for name, slo in (("latency 99%", SLO_FAST), ("availability 99.8%", SLO_AVAIL)):
    budget = month * (1 - slo)
    bad = month_bad = None
    n = one(f"sum(increase({C}[31m]))")
    bad = (1 - (f if "latency" in name else a)) * n          # bad events in the half hour
    print(f"   {name:<20} budget {budget:>8,.0f} bad requests; the half hour used {bad:>7,.0f} ({bad / budget:6.1%} of a month's budget)")
print("\n== 5. What the nines allow per 30 days")
for slo in (0.99, 0.995, 0.998, 0.999, 0.9995, 0.9999):
    print(f"   {slo:.2%}  ->  {(1 - slo) * 30 * 24 * 60:8.1f} minutes of total outage-equivalent")
