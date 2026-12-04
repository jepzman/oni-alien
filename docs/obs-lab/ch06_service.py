"""Chapter 6 lab: a small checkout service and a payments service, instrumented with OpenTelemetry.
Automatic: spans and metrics for every HTTP request in and out. By hand: seat-hold span, region and app version
on the server span, a seats-sold counter, and an exception recorded on a span. Needs fastapi, uvicorn, requests and
opentelemetry-instrumentation-fastapi / -requests. The slow payment for Madrid on Android 5.3.0 is a built-in toy, not Friday's cause."""
import json, os, sys, threading, time
os.environ["OTEL_SEMCONV_STABILITY_OPT_IN"] = "http"     # emit the stable HTTP names (http.server.request.duration, http.response.status_code)
import requests, uvicorn
from fastapi import FastAPI, Header, HTTPException
from opentelemetry import metrics, trace
from opentelemetry.instrumentation.fastapi import FastAPIInstrumentor
from opentelemetry.instrumentation.requests import RequestsInstrumentor
from opentelemetry.trace import Status, StatusCode
import stagedoor_otel

tp, mp, mem, reader = stagedoor_otel.setup("checkout")      # one process plays both services here, so one provider
tracer, meter = trace.get_tracer("stagedoor.checkout"), metrics.get_meter("stagedoor.checkout")
seats_sold = meter.create_counter("stagedoor.seats.sold", unit="{seat}", description="Seats sold")

payments = FastAPI(); checkout = FastAPI()

@payments.post("/charge")
def charge(body: dict):
    time.sleep(0.40 if body["slow"] else 0.02)            # the toy: a slow provider call for one group
    return {"status": "authorised"}

@checkout.post("/checkout")
def do_checkout(body: dict, x_region: str = Header("PT-Lisbon"), x_app_version: str = Header("web")):
    span = trace.get_current_span()                        # the server span the instrumentation already made
    span.set_attribute("stagedoor.region", x_region); span.set_attribute("stagedoor.app.version", x_app_version)
    with tracer.start_as_current_span("hold seat", attributes={"stagedoor.event.id": body["event"], "stagedoor.seat": body["seat"]}) as s:
        time.sleep(0.005)
        if body["seat"] == "Z99":                          # a seat that does not exist
            exc = ValueError("unknown seat Z99")
            s.record_exception(exc); s.set_status(Status(StatusCode.ERROR, str(exc)))
            raise HTTPException(status_code=409, detail="unknown seat")
    slow = x_region == "ES-Madrid" and x_app_version == "android-5.3.0"
    r = requests.post("http://127.0.0.1:8102/charge", json={"slow": slow})
    seats_sold.add(1, {"stagedoor.region": x_region})
    return {"ok": r.status_code == 200}

FastAPIInstrumentor.instrument_app(checkout, exclude_spans=["receive", "send"])      # drop the per-message internal spans
FastAPIInstrumentor.instrument_app(payments, exclude_spans=["receive", "send"]); RequestsInstrumentor().instrument()
for app, port in ((checkout, 8101), (payments, 8102)):
    threading.Thread(target=uvicorn.run, args=(app,), kwargs=dict(port=port, log_level="error"), daemon=True).start()
time.sleep(1.5)

plan = [("PT-Lisbon", "web", "A1")] * 6 + [("ES-Madrid", "android-5.3.0", "B7")] * 3 + [("ES-Madrid", "ios-5.3.0", "B8")] * 2 + [("PT-Porto", "web", "Z99")]
for region, app, seat in plan:
    requests.post("http://127.0.0.1:8101/checkout", json={"event": "vela-norte", "seat": seat}, headers={"x-region": region, "x-app-version": app})
time.sleep(0.3)

spans = mem.get_finished_spans()
print("== 1. Spans created with no custom code, and by hand (%d requests -> %d spans)" % (len(plan), len(spans)))
from collections import Counter
for (name, kind), n in sorted(Counter((s.name, s.kind.name) for s in spans).items()): print(f"  {n:>3}  {kind:<8} {name}")

def tree(trace_id):
    ss = sorted([s for s in spans if s.context.trace_id == trace_id], key=lambda s: s.start_time)
    byparent = {}
    for s in ss: byparent.setdefault(s.parent.span_id if s.parent else None, []).append(s)
    def show(pid, depth):
        for s in byparent.get(pid, []):
            extra = ""
            if s.name.startswith("POST /checkout") or s.name == "POST /checkout": extra = f"  region={s.attributes.get('stagedoor.region')} app={s.attributes.get('stagedoor.app.version')}"
            print(f"  {'  ' * depth}{s.name:<28} {(s.end_time - s.start_time) / 1e6:7.1f} ms  {s.kind.name:<8}{extra}")
            show(s.context.span_id, depth + 1)
    show(None, 0)
slow = next(s for s in spans if s.attributes.get("stagedoor.app.version") == "android-5.3.0")
print("\n== 2. One slow trace (Madrid, Android 5.3.0)")
tree(slow.context.trace_id)
bad = next(s for s in spans if s.name == "hold seat" and s.status.status_code == StatusCode.ERROR)
print("\n== 3. The failed request: the hold seat span carries the exception")
tree(bad.context.trace_id)
ev = bad.events[0]
print("  event:", ev.name, {k: v for k, v in ev.attributes.items() if k in ("exception.type", "exception.message")})
srv = next(s for s in spans if s.context.trace_id == bad.context.trace_id and s.name == "POST /checkout")
print("  server span status:", srv.status.status_code.name, "| http status:", srv.attributes.get("http.response.status_code"))

print("  server span attributes:", json.dumps({k: v for k, v in srv.attributes.items()}))
print("\n== 4. Metrics: names, units and number of series")
for m in reader.get_metrics_data().resource_metrics[0].scope_metrics:
    for met in m.metrics:
        dp = met.data.data_points
        print(f"  {m.scope.name.split('.')[-1]:<10} {met.name:<34} unit={met.unit!r:<8} series={len(dp)}")
for met in (x for sm in reader.get_metrics_data().resource_metrics[0].scope_metrics for x in sm.metrics):
    if met.name == "stagedoor.seats.sold":
        print("  seats sold by region:", {dict(p.attributes)["stagedoor.region"]: p.value for p in met.data.data_points})
