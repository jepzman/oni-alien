"""Chapter 18 lab, part 1: a post-incident timeline for Friday 17 November 2028, and what the Chapter 16 alert would have done.
The EVENTS are hand-written from the story (times of support contact are invented for the book); the REPLAY is computed from checkout.jsonl.
Replay assumptions: no traffic in the segment before 10:00, alert evaluated every minute, the 1 h and 5 min windows both see only data since 10:00,
a minimum of 20 requests in the 5 min window (the traffic floor), objective 99% within 3 s (budget 0.01), threshold 14.4."""
import datetime as dt, json, sys
rows = [json.loads(l) for l in open(sys.argv[1])]
D = lambda s: dt.datetime.fromisoformat(s)
START = D("2028-11-17T10:00:00")
# --- the replay -------------------------------------------------------------------------------------------------------------------
seg = [r for r in rows if r["region"] == "ES-Madrid" and r["app"] == "android-5.3.0"]
fired = None
for minute in range(1, 31):
    t = minute * 60
    def burn(window):
        rs = [r for r in seg if t - window < r["t"] + r["ms"] / 1000 <= t]          # a request counts when it COMPLETES
        return (sum(1 for r in rs if r["ms"] > 3000) / len(rs) / 0.01 if rs else 0), len(rs)
    b1h, n1h = burn(3600); b5, n5 = burn(300)
    if n5 >= 20 and b1h >= 14.4 and b5 >= 14.4:
        fired = (minute, b1h, b5, n5); break
# --- the timeline -----------------------------------------------------------------------------------------------------------------
events = [
    ("2028-11-17T10:00", "on-sale opens (Vela Norte, Sala Cobalto, Madrid)", "system"),
    ("2028-11-17T10:19", "sold out", "system"),
    ("2028-11-17T18:40", "first support ticket mentions a slow checkout on Android", "support"),
    ("2028-11-18T09:15", "support volume rises; weekend: nobody on the platform group is asked", "support"),
    ("2028-11-20T09:05", "Joana forwards 143 tickets and asks: was something wrong on Friday?", "business"),
    ("2028-11-20T15:30", "Tiago: every dashboard is green; cannot find a problem", "platform"),
    ("2028-11-21T12:30", "Tiago and Rafaela find who is affected, from an exported log (Madrid on Android 5.3.0)", "platform"),
]
if fired:
    events.insert(2, (f"2028-11-17T10:{fired[0]:02d}", f"WOULD HAVE: fast burn page for Madrid / Android 5.3.0 (burn {fired[1]:.0f}x in 1 h, {fired[2]:.0f}x in 5 min, {fired[3]} requests)", "replay"))
print("== 1. Timeline (real events and one replay, marked WOULD HAVE)")
prev = None
for ts, text, src in sorted(events):
    t = D(ts); gap = f"+{(t - prev)}" if prev else ""
    print(f"   {ts.replace('T', ' ')}  {src:<9} {text}" + (f"   [{gap}]" if gap else "")); prev = t
print("\n== 2. The numbers a review wants")
detect = D("2028-11-20T09:05") - START; who = D("2028-11-21T12:30") - START
print(f"   time from start to someone who could act hearing about it:   {detect}  ({detect.total_seconds() / 3600:.1f} h)")
print(f"   time from start to knowing who was affected:                 {who}  ({who.total_seconds() / 3600:.1f} h)")
if fired: print(f"   time to page with the new rules (replay, assumptions above):  {fired[0]} minute(s) after the on-sale opened")
print(f"   fans affected (requests over 3 s in the slice):               {sum(1 for r in seg if r['ms'] > 3000)} of {len(seg)} requests; 143 support tickets")
print("\n== 3. 'What did we need to see?'  (the question a review asks after the facts)")
gaps = [("which fans are slow", "metrics with region and app_version labels; a by-segment alert", "chapters 4, 15, 16"),
        ("where the time went", "traces across services", "chapters 6, 7"),
        ("that it was inside the servers, not the network", "the app's own timings", "chapter 9"),
        ("that anyone was unhappy before Monday", "an alert, and support tickets tagged by app version", "chapters 16, 17"),
        ("what changed that week", "release and flag annotations on the graphs", "chapter 11")]
for g, need, ch in gaps: print(f"   {g:<50}{need:<64}{ch}")
