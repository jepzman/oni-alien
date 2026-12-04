"""Lab 20: replays the 3,000 traces of ch19_traces.jsonl to a Collector over OTLP, as three services (gateway, checkout, payments),
with start times placed just before now. Each trace's spans are sent with their original durations."""
import json, sys, time
from collections import defaultdict
from opentelemetry import trace
from opentelemetry.sdk.resources import Resource
from opentelemetry.sdk.trace import TracerProvider
from opentelemetry.sdk.trace.export import BatchSpanProcessor
from opentelemetry.exporter.otlp.proto.http.trace_exporter import OTLPSpanExporter
from opentelemetry.trace import Status, StatusCode
spans = [json.loads(l) for l in open(sys.argv[1])]
by = defaultdict(list)
for s in spans: by[s["trace_id"]].append(s)
def provider(name):
    tp = TracerProvider(resource=Resource.create({"service.name": name}))
    tp.add_span_processor(BatchSpanProcessor(OTLPSpanExporter("http://127.0.0.1:4318/v1/traces"), max_export_batch_size=512, schedule_delay_millis=200))
    return tp
tps = {n: provider(n) for n in ("gateway", "checkout", "payments")}
base = int(time.time() * 1e9) - 60 * 10**9
for tid, ss in by.items():
    ctxs = {}
    for s in sorted(ss, key=lambda s: (s["parent_id"] is not None, s["start_ms"])):
        t0 = base + int(s["start_ms"] * 1e6)
        parent = ctxs.get(s["parent_id"])
        sp = tps[s["service"]].get_tracer("lab").start_span(s["name"], context=parent, start_time=t0, attributes={**s["attributes"], "lab.source_trace": tid})
        if s["status"] == "ERROR": sp.set_status(Status(StatusCode.ERROR))
        sp.end(end_time=t0 + int(s["ms"] * 1e6))
        ctxs[s["span_id"]] = trace.set_span_in_context(sp)
for tp in tps.values(): tp.force_flush(); tp.shutdown()
print(f"sent {len(by)} traces, {len(spans)} spans")
