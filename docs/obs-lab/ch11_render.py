"""Chapter 11 lab, part 2: draw two panels of the dashboard from real query results (Prometheus instance A holds Friday's data).
This is NOT Grafana's rendering: it is a small script that runs the same queries and draws SVG, so the figures show the real data."""
import json, math, sys, urllib.parse, urllib.request
P = "http://127.0.0.1:9090/api/v1/query_range"
def rng(expr, step=30):
    url = P + "?" + urllib.parse.urlencode(dict(query=expr, start="2028-11-17T10:02:00Z", end="2028-11-17T10:30:00Z", step=step))
    return json.load(urllib.request.urlopen(url))["data"]["result"]
B = "http_server_request_duration_seconds_bucket"
W, H, L, R, T, Bm = 760, 300, 52, 130, 24, 40
def axes(o, ymax, ylabels, unit):
    for v in ylabels:
        y = T + (H - T - Bm) * (1 - v / ymax)
        o.append(f'<line x1="{L}" x2="{W-R}" y1="{y:.1f}" y2="{y:.1f}" stroke="currentColor" stroke-opacity=".15"/><text class="t-small" x="{L-6}" y="{y+4:.1f}" text-anchor="end">{v:g}{unit}</text>')
    for m in range(0, 29, 5):
        x = L + (W - L - R) * m / 28
        o.append(f'<text class="t-small" x="{x:.1f}" y="{H-Bm+18}" text-anchor="middle">10:{2+m:02d}</text>')
def line_chart(title_id, title, desc, expr, label_key, colors, ymax, ylabels):
    o = [f'<svg class="dg" viewBox="0 0 {W} {H}" role="img" aria-labelledby="{title_id}-t {title_id}-d"><title id="{title_id}-t">{title}</title><desc id="{title_id}-d">{desc}</desc>']
    axes(o, ymax, ylabels, " s")
    for i, s in enumerate(sorted(rng(expr), key=lambda s: s["metric"][label_key])):
        pts = [(float(t) - 1858068120, float(v)) for t, v in s["values"] if v != "NaN"]
        d = " ".join(f"{'M' if j == 0 else 'L'}{L + (W-L-R) * t / 1680:.1f} {T + (H-T-Bm) * (1 - min(v, ymax) / ymax):.1f}" for j, (t, v) in enumerate(pts))
        c = colors.get(s["metric"][label_key], "var(--ink-soft)")
        o.append(f'<path d="{d}" fill="none" stroke="{c}" stroke-width="{2.6 if c == colors.get("hot") else 1.6}"/>')
        o.append(f'<text class="t-small" x="{W-R+8}" y="{T + 14 + i * 18}" style="fill:{c}">{s["metric"][label_key]}</text>')
    o.append("</svg>"); return "\n".join(o)
colors = {"android-5.3.0": "var(--accent)", "hot": "var(--accent)", "android-5.2.4": "var(--ink-soft)", "ios-5.3.0": "#8a8f98", "web": "#b4b8bf"}
print(line_chart("fig11-1", "p99 latency by app version during Friday's half hour",
    "Four lines of one-minute p99 latency from 10:02 to 10:30. Three lines, for web, iOS and Android 5.2.4, stay near one second. The line for Android 5.3.0 sits between 10 and 20 seconds the whole time.",
    f"histogram_quantile(0.99, sum by (app_version, le) (rate({B}[1m])))", "app_version", colors, 20, [0, 5, 10, 15, 20]))

# Second panel: a heatmap. Each column is 30 s; each row is a latency bucket; the shade is the share of that moment's requests.
def heatmap():
    res = rng(f"sum by (le) (rate({B}[1m]))")
    series = {s["metric"]["le"]: {float(t): float(v) for t, v in s["values"]} for s in res}
    order = sorted(series, key=lambda x: float("inf") if x == "+Inf" else float(x))
    times = sorted(next(iter(series.values())))
    rows = len(order); cw = (W - L - R) / len(times); rh = (H - T - Bm) / rows
    o = [f'<svg class="dg" viewBox="0 0 {W} {H}" role="img" aria-labelledby="fig11-2-t fig11-2-d"><title id="fig11-2-t">Latency distribution over time, Friday 10:02 to 10:30</title>',
         '<desc id="fig11-2-d">A heatmap with time across and latency bucket up. Most requests sit in the 0.2 to 0.75 second rows. A fainter second band is visible in the 3 to 12 second rows for the whole half hour.</desc>']
    labels = ["≤0.1", "0.1–0.2", "0.2–0.3", "0.3–0.5", "0.5–0.75", "0.75–1", "1–1.5", "1.5–2", "2–3", "3–5", "5–8", "8–12", "12–20", ">20"]
    for r, le in enumerate(order):
        y = T + (rows - 1 - r) * rh
        o.append(f'<text class="t-small" x="{L-6}" y="{y + rh/2 + 4:.1f}" text-anchor="end">{labels[r]}</text>')
        for c, t in enumerate(times):
            tot = series["+Inf"][t]
            cnt = series[le][t] - (series[order[r-1]][t] if r else 0)
            share = max(cnt, 0) / tot if tot else 0
            if share > 0.001:
                o.append(f'<rect x="{L + c*cw:.1f}" y="{y:.1f}" width="{cw+.5:.1f}" height="{rh:.1f}" fill="var(--accent)" fill-opacity="{0.12 + 0.88 * (math.log10(share) + 3) / 3:.2f}"/>')
    for m in range(0, 29, 5):
        o.append(f'<text class="t-small" x="{L + (W-L-R) * m / 28:.1f}" y="{H-Bm+18}" text-anchor="middle">10:{2+m:02d}</text>')
    o.append(f'<text class="t-small" x="{W-R+8}" y="{T+10}">darker = more of</text>')
    o.append(f'<text class="t-small" x="{W-R+8}" y="{T+26}">that moment\'s requests</text></svg>')
    return "\n".join(o)
open(sys.argv[1] if len(sys.argv) > 1 else "fig11_2.svg", "w").write(heatmap())
