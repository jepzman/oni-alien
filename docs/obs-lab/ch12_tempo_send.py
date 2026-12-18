"""Chapter 12 lab: sends 400 of Friday's checkouts to Tempo as traces (gateway -> checkout -> hold seat + payments), with start times replayed from one hour ago (Tempo does not search the future, so the 2028 dates are not used).
Span durations are modelled: the whole request takes the logged 'ms', hold seat takes 5 ms, the payments call takes the rest, less 20 ms.
This is a MODEL of what instrumented services would send; the attributes follow the conventions of Chapters 5 and 6."""
import json, sys
from opentelemetry import trace
from opentelemetry.sdk.resources import Resource
from opentelemetry.sdk.trace import TracerProvider
from opentelemetry.sdk.trace.export import BatchSpanProcessor
from opentelemetry.exporter.otlp.proto.http.trace_exporter import OTLPSpanExporter
rows = [json.loads(l) for l in open(sys.argv[1])]
slow = [r for r in rows if r["region"] == "ES-Madrid" and r["app"] == "android-5.3.0"][:60]
rest = [r for r in rows if not (r["region"] == "ES-Madrid" and r["app"] == "android-5.3.0")][:340]
sel = sorted(slow + rest, key=lambda r: r["t"])
import time
BASE = (int(time.time()) - 3600) * 10**9              # Tempo only searches up to "now", so Friday's offsets are replayed starting one hour ago
def provider(name):
    tp = TracerProvider(resource=Resource.create({"service.name": name, "service.version": "2028.11.2"}))
    tp.add_span_processor(BatchSpanProcessor(OTLPSpanExporter("http://127.0.0.1:4318/v1/traces")))
    return tp
gw, co, pay = provider("gateway"), provider("checkout"), provider("payments")
for r in sel:
    t0 = BASE + int(r["t"] * 1e9); dur = r["ms"] * 10**6; ms = 10**6
    root = gw.get_tracer("g").start_span("POST /checkout", kind=trace.SpanKind.SERVER, start_time=t0, attributes={"stagedoor.region": r["region"], "stagedoor.app.version": r["app"], "http.response.status_code": r["status"]})
    ctx = trace.set_span_in_context(root)
    chk = co.get_tracer("c").start_span("POST /checkout", context=ctx, kind=trace.SpanKind.SERVER, start_time=t0 + 2 * ms, attributes={"stagedoor.region": r["region"], "stagedoor.app.version": r["app"]})
    cctx = trace.set_span_in_context(chk)
    co.get_tracer("c").start_span("hold seat", context=cctx, start_time=t0 + 3 * ms).end(end_time=t0 + 8 * ms)
    p = pay.get_tracer("p").start_span("POST /charge", context=cctx, kind=trace.SpanKind.SERVER, start_time=t0 + 10 * ms)
    p.end(end_time=t0 + dur - 10 * ms)
    chk.end(end_time=t0 + dur - 2 * ms); root.end(end_time=t0 + dur)
for tp in (gw, co, pay): tp.force_flush(); tp.shutdown()
print(f"sent {len(sel)} traces ({len(slow)} from Madrid on android-5.3.0), 4 spans each")
