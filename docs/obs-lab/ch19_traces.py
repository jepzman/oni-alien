"""Chapter 19 lab data: 3,000 checkout traces from a (modelled) on-sale on Friday 9 March 2029, 10:00-10:30, with the fault built in.
THE CAUSE IS BUILT IN BY CONSTRUCTION: this is a seeded model, so the lab teaches the debugging method, not a discovery.
Facts of the model: each fan's region decides the merchant account and acquirer connection (es-madrid-1, es-cat-1, pt-1, eu-1); the Android 5.3.0 app is the
only client that sends the new SCA v2 payload; the es-madrid-1 connection is still configured for 3-D Secure v1, so a v2 payload gets no answer
and the first authorisation times out after 4 s; payments then retries with a v1 payload, which succeeds (97%) or fails (3%).
Writes ch19_traces.jsonl, one span per line, in the format of the Chapter 7 span files."""
import json, math, random, sys
rnd = random.Random(2029)
rnd2 = random.Random(7)             # a second stream for declined cards, so the main stream (and every number built on it) is unchanged
REGIONS = [("PT-Lisbon", .36), ("PT-Porto", .20), ("ES-Madrid", .14), ("ES-Barcelona", .14), ("other", .16)]
APPS = [("web", .42), ("ios-5.3.0", .20), ("android-5.3.0", .20), ("android-5.2.4", .18)]
CONN = {"PT-Lisbon": "pt-1", "PT-Porto": "pt-1", "ES-Madrid": "es-madrid-1", "ES-Barcelona": "es-cat-1", "other": "eu-1"}
def pick(table):
    x, acc = rnd.random(), 0
    for k, p in table:
        acc += p
        if x < acc: return k
    return table[-1][0]
ln = lambda med, s: rnd.lognormvariate(math.log(med), s)
spans, sid = [], [0]
def span(trace, parent, service, name, start, ms, attrs=None, status="OK", events=None):
    sid[0] += 1
    s = dict(trace_id=trace, span_id=f"{sid[0]:016x}", parent_id=parent, service=service, name=name, start_ms=round(start, 1), ms=round(ms, 1), status=status, attributes=attrs or {}, events=events or [])
    spans.append(s); return s["span_id"]
for i in range(3000):
    t0 = rnd.random() ** 1.6 * 1800 * 1000                      # ms after 10:00, busier at the start
    region, app = pick(REGIONS), pick(APPS)
    conn, sca = CONN[region], 2 if app == "android-5.3.0" else 1
    trace = f"{i:032x}"; common = {"stagedoor.region": region, "stagedoor.app.version": app}
    hold, db = ln(5, .3), ln(12, .4)
    fault = conn == "es-madrid-1" and sca == 2
    attempts, ok = [], True
    if fault:
        attempts.append((4000 + ln(8, .5), "ERROR", 2))
        if rnd.random() < .03: attempts.append((ln(650, .3), "ERROR", 1)); ok = False
        else: attempts.append((ln(650, .3), "OK", 1))
    else:
        attempts.append((ln(180, .45), "ERROR" if rnd2.random() < .01 else "OK", sca))      # about 1% of other fans' cards are declined: a fast error span
    pay_ms = sum(a[0] for a in attempts) + 6
    total = 4 + hold + db + pay_ms + 4
    root = span(trace, None, "gateway", "POST /checkout", t0, total + 3, common, "OK" if ok else "ERROR")
    chk = span(trace, root, "checkout", "POST /checkout", t0 + 2, total, common)
    span(trace, chk, "checkout", "hold seat", t0 + 4, hold)
    span(trace, chk, "checkout", "SELECT orders", t0 + 4 + hold, db, {"db.system.name": "postgresql"})
    pay = span(trace, chk, "payments", "POST /charge", t0 + 4 + hold + db, pay_ms, {"stagedoor.merchant.account": conn})
    cur = t0 + 4 + hold + db + 3
    for n, (ms, st, v) in enumerate(attempts):
        ev = [dict(name="timeout", attributes={"message": "no 3DS v2 response from acquirer"})] if (st == "ERROR" and v == 2) else []
        span(trace, pay, "payments", "acquirer.authorize", cur, ms, {"acquirer.connection": conn, "sca.version": v, "retry.count": n}, st, ev); cur += ms
with open(sys.argv[1] if len(sys.argv) > 1 else "ch19_traces.jsonl", "w") as f:
    for s in spans: f.write(json.dumps(s, separators=(",", ":")) + "\n")
print(f"wrote {len(spans)} spans in 3000 traces")
