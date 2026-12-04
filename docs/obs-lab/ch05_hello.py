"""Chapter 5 lab: the OpenTelemetry API on its own, then the SDK, with all three signals printed.
Needs: pip install opentelemetry-sdk (1.45). Reads checkout.jsonl (Lab 1) for the metrics part."""
import json, logging, sys
from opentelemetry import metrics, trace
from opentelemetry.sdk.resources import Resource
from opentelemetry.sdk.trace import TracerProvider
from opentelemetry.sdk.trace.export import SimpleSpanProcessor
from opentelemetry.sdk.trace.export.in_memory_span_exporter import InMemorySpanExporter
from opentelemetry.sdk.metrics import MeterProvider
from opentelemetry.sdk.metrics.export import InMemoryMetricReader
from opentelemetry.sdk.metrics.view import ExplicitBucketHistogramAggregation, ExponentialBucketHistogramAggregation, View
from opentelemetry.sdk._logs import LoggerProvider, LoggingHandler
from opentelemetry.sdk._logs.export import SimpleLogRecordProcessor, InMemoryLogRecordExporter

# 1. The API alone: library code can call it freely, and nothing happens until an SDK is installed.
print("== 1. API only (no SDK installed)")
with trace.get_tracer("stagedoor.checkout").start_as_current_span("POST /checkout") as span:
    print("recording:", span.is_recording(), "| trace_id:", format(span.get_span_context().trace_id, "032x"))

# 2. Install the SDK: a resource says who is emitting; processors and exporters say where it goes.
resource = Resource.create({"service.name": "checkout", "service.version": "2028.11.2", "deployment.environment.name": "production"})
spans = InMemorySpanExporter()
tp = TracerProvider(resource=resource); tp.add_span_processor(SimpleSpanProcessor(spans)); trace.set_tracer_provider(tp)

reader = InMemoryMetricReader()
mp = MeterProvider(resource=resource, metric_readers=[reader], views=[
    View(instrument_name="checkout.duration.explicit", aggregation=ExplicitBucketHistogramAggregation((.1, .2, .3, .5, .75, 1, 1.5, 2, 3, 5, 8, 12, 20))),
    View(instrument_name="checkout.duration.exp", aggregation=ExponentialBucketHistogramAggregation(max_size=160)),
]); metrics.set_meter_provider(mp)

logs = InMemoryLogRecordExporter()
lp = LoggerProvider(resource=resource); lp.add_log_record_processor(SimpleLogRecordProcessor(logs))
log = logging.getLogger("checkout"); log.setLevel(logging.INFO); log.addHandler(LoggingHandler(logger_provider=lp))

# 3. One request: a server span with a child client span, and a log line written while the span is active.
tracer = trace.get_tracer("stagedoor.checkout", "1.0")
with tracer.start_as_current_span("POST /checkout", kind=trace.SpanKind.SERVER, attributes={
        "http.request.method": "POST", "http.route": "/checkout",
        "stagedoor.region": "ES-Madrid", "stagedoor.app.version": "android-5.3.0"}) as server:
    with tracer.start_as_current_span("POST payments", kind=trace.SpanKind.CLIENT, attributes={"server.address": "payments.internal", "http.response.status_code": 200}):
        log.info("charge authorised")
    server.set_attribute("http.response.status_code", 200)

print("\n== 2. TRACE: two spans, as the SDK recorded them")
for s in spans.get_finished_spans():
    print(json.dumps(dict(name=s.name, kind=s.kind.name, trace_id=format(s.context.trace_id, "032x"), span_id=format(s.context.span_id, "016x"),
                          parent=format(s.parent.span_id, "016x") if s.parent else None, attributes=dict(s.attributes)), indent=1))
print("resource:", json.dumps(dict(s.resource.attributes)))

print("\n== 3. LOG: the same trace and span ids were added automatically")
rec = logs.get_finished_logs()[0].log_record
print(json.dumps(dict(body=rec.body, severity=rec.severity_text, trace_id=format(rec.trace_id, "032x"), span_id=format(rec.span_id, "016x"))))
print("same trace id as the spans:", rec.trace_id == spans.get_finished_spans()[0].context.trace_id)

# 4. The same 5,000 durations into two histogram layouts.
print("\n== 4. METRICS: one instrument, two aggregations (the first 5,000 requests of checkout.jsonl)")
meter = metrics.get_meter("stagedoor.checkout")
h1 = meter.create_histogram("checkout.duration.explicit", unit="s"); h2 = meter.create_histogram("checkout.duration.exp", unit="s")
for line in list(open(sys.argv[1]))[:5000]:
    d = json.loads(line)["ms"] / 1000; h1.record(d); h2.record(d)
for m in reader.get_metrics_data().resource_metrics[0].scope_metrics[0].metrics:
    p = m.data.data_points[0]
    if m.name.endswith("explicit"):
        print(m.name, "count", p.count, "sum %.1f" % p.sum, "boundaries", p.explicit_bounds)
        print("  bucket counts (per bucket, not cumulative):", list(p.bucket_counts))
    else:
        print(m.name, "count", p.count, "sum %.1f" % p.sum, "scale", p.scale, "zero_count", p.zero_count)
        print("  positive buckets: offset", p.positive.offset, "| %d buckets with counts" % sum(1 for c in p.positive.bucket_counts if c), "| ratio per bucket %.4f" % (2 ** (2 ** -p.scale)))
