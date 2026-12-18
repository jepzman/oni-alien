"""Chapter 11 lab, part 1: a Grafana dashboard written as code. Builds checkout-fan-experience.json, then runs every panel's query
against a real Prometheus holding Friday's data (instance A, :9090), substituting the dashboard variables with 'all', to prove
each panel returns series. The JSON is NOT loaded into Grafana here (Grafana is not available in this environment)."""
import json, sys, urllib.parse, urllib.request
BUCKET, COUNT = "http_server_request_duration_seconds_bucket", "http_server_request_duration_seconds_count"
SEL = '{region=~"$region", app_version=~"$app_version"}'
def panel(i, kind, title, x, y, w, h, targets, unit=None, desc=""):
    p = dict(id=i, type=kind, title=title, description=desc, gridPos=dict(x=x, y=y, w=w, h=h),
             datasource=dict(type="prometheus", uid="${DS_PROM}"), targets=targets)
    if unit: p["fieldConfig"] = dict(defaults=dict(unit=unit), overrides=[])
    return p
def t(expr, legend="", ref="A", **kw): return dict(refId=ref, expr=expr, legendFormat=legend, **kw)
q = lambda x: f"histogram_quantile({x}, sum by (le) (rate({BUCKET}{SEL}[$__rate_interval])))"
dash = dict(
    title="Checkout: how fans experience it", uid="checkout-fan-experience", schemaVersion=39, version=1, editable=False,
    tags=["checkout", "red", "owner:checkout"], time={"from": "now-6h", "to": "now"}, refresh="30s",
    description="One question: are fans completing checkout quickly, and if not, which group is slow? Owner: Checkout team. Runbook: wiki/runbooks/checkout-slow.",
    templating=dict(list=[
        dict(name="DS_PROM", type="datasource", query="prometheus", label="Data source"),
        dict(name="region", type="query", label="Region", datasource=dict(type="prometheus", uid="${DS_PROM}"),
             query=f"label_values({COUNT}, region)", includeAll=True, allValue=".*", multi=True, current=dict(text="All", value="$__all")),
        dict(name="app_version", type="query", label="App version", datasource=dict(type="prometheus", uid="${DS_PROM}"),
             query=f"label_values({COUNT}, app_version)", includeAll=True, allValue=".*", multi=True, current=dict(text="All", value="$__all"))]),
    annotations=dict(list=[dict(name="Deploys", datasource=dict(type="prometheus", uid="${DS_PROM}"), enable=True,
             expr='changes(stagedoor_deploy_timestamp{service="checkout"}[1m]) > 0', titleFormat="deploy", iconColor="blue")]),
    panels=[
        panel(1, "stat", "Requests per second", 0, 0, 6, 4, [t(f"sum(rate({COUNT}{SEL}[$__rate_interval]))")], "reqps"),
        panel(2, "stat", "Share of requests over 3 s", 6, 0, 6, 4, [t(f'1 - sum(rate({BUCKET}{{le="3.0",region=~"$region",app_version=~"$app_version"}}[$__rate_interval])) / sum(rate({BUCKET}{{le="+Inf",region=~"$region",app_version=~"$app_version"}}[$__rate_interval]))')], "percentunit",
              desc="Exact because 3 s is a bucket boundary."),
        panel(3, "stat", "Error ratio (5xx)", 12, 0, 6, 4, [t(f'sum(rate({COUNT}{{status_class="5xx",region=~"$region",app_version=~"$app_version"}}[$__rate_interval])) / sum(rate({COUNT}{SEL}[$__rate_interval]))')], "percentunit"),
        panel(4, "timeseries", "Latency percentiles (all selected fans)", 0, 4, 12, 8,
              [t(q(0.5), "p50", "A"), t(q(0.95), "p95", "B"), t(q(0.99), "p99", "C")], "s"),
        panel(5, "timeseries", "p99 by app version: the panel that finds a bad release", 12, 4, 12, 8,
              [t(f"histogram_quantile(0.99, sum by (app_version, le) (rate({BUCKET}{SEL}[$__rate_interval])))", "{{app_version}}")], "s"),
        panel(6, "heatmap", "Latency distribution over time", 0, 12, 12, 8,
              [t(f"sum by (le) (rate({BUCKET}{SEL}[$__rate_interval]))", "{{le}}", format="heatmap")], "s",
              desc="Each column is a moment; a second band above the main one is a slow group."),
        panel(7, "timeseries", "p99 by region", 12, 12, 12, 8,
              [t(f"histogram_quantile(0.99, sum by (region, le) (rate({BUCKET}{SEL}[$__rate_interval])))", "{{region}}")], "s"),
    ])
json.dump(dash, open("checkout-fan-experience.json", "w"), indent=1)

def run(expr):
    expr = expr.replace("$__rate_interval", "1m").replace("$region", ".*").replace("$app_version", ".*")
    url = "http://127.0.0.1:9090/api/v1/query?" + urllib.parse.urlencode(dict(query=expr, time="2028-11-17T10:20:00Z"))
    return json.load(urllib.request.urlopen(url))["data"]["result"]
print(f"wrote checkout-fan-experience.json: {len(dash['panels'])} panels, {len(dash['templating']['list'])} variables")
print(f"{'panel':<62}{'type':<11}{'series':>7}")
for p in dash["panels"]:
    n = sum(len(run(tg["expr"])) for tg in p["targets"])
    print(f"{p['title'][:60]:<62}{p['type']:<11}{n:>7}")
