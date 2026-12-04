"""Chapter 1, Figure 1.2: a histogram of checkout latency on a log scale; the slice that hurt in the accent colour. Writes SVG to stdout."""
import json, math, sys
rows = [json.loads(l) for l in open(sys.argv[1])]
lo, hi, nb = 100, 30000, 24
edges = [lo * (hi / lo) ** (i / nb) for i in range(nb + 1)]
rest, slc = [0] * nb, [0] * nb
for r in rows:
    i = min(nb - 1, max(0, int(math.log(max(r["ms"], lo) / lo) / math.log(hi / lo) * nb)))
    (slc if (r["region"] == "ES-Madrid" and r["app"] == "android-5.3.0") else rest)[i] += 1
W, H, L, R, T, B = 760, 330, 56, 14, 30, 56
pw, ph = W - L - R, H - T - B
def y(c):   # log scale: 1 .. 10000
    return T + ph - ph * (math.log10(c) / 4 if c >= 1 else 0)
def x(ms):
    return L + pw * math.log(ms / lo) / math.log(hi / lo)
o = [f'<svg class="dg" viewBox="0 0 {W} {H}" role="img" aria-labelledby="fig1-2-t fig1-2-d">',
     '<title id="fig1-2-t">Checkout latency on 17 November 2028, log scale</title>',
     f'<desc id="fig1-2-d">A histogram of {len(rows)} checkout requests. Most fall between 100 milliseconds and 2 seconds. A second, small hump of about 1,200 requests sits between 3 and 15 seconds, and belongs to fans in Madrid on Android app 5.3.0. The 95th percentile line is at 874 milliseconds, left of that hump.</desc>']
for c in (1, 10, 100, 1000, 10000):
    o.append(f'<line x1="{L}" x2="{W-R}" y1="{y(c):.1f}" y2="{y(c):.1f}" stroke="currentColor" stroke-opacity=".15"/>')
    o.append(f'<text class="t-small" x="{L-8}" y="{y(c)+4:.1f}" text-anchor="end">{c:,}</text>')
for i in range(nb):
    x0, x1 = x(edges[i]), x(edges[i + 1])
    for series, cls in ((rest, "pub"), (slc, "node-accent")):
        if series[i]:
            yy = y(series[i])
            o.append(f'<rect class="{cls}" x="{x0+1:.1f}" y="{yy:.1f}" width="{x1-x0-2:.1f}" height="{T+ph-yy:.1f}" opacity="{1 if cls=="node-accent" else .9}"/>' if cls == "node-accent" else
                     f'<rect class="{cls}" x="{x0+1:.1f}" y="{yy:.1f}" width="{x1-x0-2:.1f}" height="{T+ph-yy:.1f}"/>')
for ms, lab in ((100, "0.1 s"), (300, "0.3 s"), (1000, "1 s"), (3000, "3 s"), (10000, "10 s"), (30000, "30 s")):
    o.append(f'<line x1="{x(ms):.1f}" x2="{x(ms):.1f}" y1="{T+ph}" y2="{T+ph+5}" stroke="currentColor"/>')
    o.append(f'<text class="t-small" x="{x(ms):.1f}" y="{T+ph+20}" text-anchor="middle">{lab}</text>')
o.append(f'<line class="wire-dash" x1="{x(874):.1f}" x2="{x(874):.1f}" y1="{T-6}" y2="{T+ph}"/>')
o.append(f'<text class="t-small" x="{x(874)+6:.1f}" y="{T+6}">p95 = 874 ms (the dashboard)</text>')
o.append(f'<text class="t-small t-accent" x="{x(3000):.1f}" y="{y(300):.1f}" text-anchor="start">Madrid, Android 5.3.0: 1,234 fans</text>')
o.append(f'<text class="t-small" x="{L+pw/2:.1f}" y="{H-8}" text-anchor="middle">time to complete a checkout request (log scale)</text>')
o.append(f'<text class="t-small" transform="translate(14 {T+ph/2:.0f}) rotate(-90)" text-anchor="middle">requests per bucket (log scale)</text>')
o.append('</svg>')
print("\n".join(o))
