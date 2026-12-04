"""Shared set-up for the Part II labs: one function that configures traces, metrics and logs for a service.
SPAN_FILE: write each finished span as one JSON line (chapter 7). OTEL_EXPORTER_OTLP_ENDPOINT: send OTLP/HTTP (chapters 8, 9).
Otherwise spans and metrics are kept in memory so a lab can print them."""
import json, logging, os
from opentelemetry import metrics, trace
from opentelemetry.sdk.resources import Resource
from opentelemetry.sdk.trace import TracerProvider
from opentelemetry.sdk.trace.export import SimpleSpanProcessor, BatchSpanProcessor, SpanExporter, SpanExportResult
from opentelemetry.sdk.trace.export.in_memory_span_exporter import InMemorySpanExporter
from opentelemetry.sdk.metrics import MeterProvider
from opentelemetry.sdk.metrics.export import InMemoryMetricReader, PeriodicExportingMetricReader
from opentelemetry.sdk.metrics.view import ExplicitBucketHistogramAggregation, View

DURATION_BOUNDS = (.1, .2, .3, .5, .75, 1, 1.5, 2, 3, 5, 8, 12, 20)   # the platform template's agreed buckets (chapter 4)

class JsonLineSpanExporter(SpanExporter):
    """One JSON object per finished span, appended to a file: easy to read back, and each service has its own file."""
    def __init__(self, path): self.path = path
    def export(self, spans):
        with open(self.path, "a") as f:
            for s in spans:
                f.write(json.dumps(dict(service=s.resource.attributes["service.name"], name=s.name, kind=s.kind.name,
                    trace_id=format(s.context.trace_id, "032x"), span_id=format(s.context.span_id, "016x"),
                    parent_id=format(s.parent.span_id, "016x") if s.parent else None,
                    links=[format(l.context.span_id, "016x") for l in s.links],
                    start_ms=s.start_time // 1_000_000, ms=(s.end_time - s.start_time) / 1e6,
                    status=s.status.status_code.name, attributes={k: v for k, v in s.attributes.items()}), separators=(",", ":")) + "\n")
        return SpanExportResult.SUCCESS

def setup(service, version="2028.11.2", span_file=None):
    res = Resource.create({"service.name": service, "service.version": version, "deployment.environment.name": "lab"})
    tp = TracerProvider(resource=res)
    mem = None
    endpoint = os.environ.get("OTEL_EXPORTER_OTLP_ENDPOINT")
    if endpoint:
        from opentelemetry.exporter.otlp.proto.http.trace_exporter import OTLPSpanExporter
        from opentelemetry.exporter.otlp.proto.http.metric_exporter import OTLPMetricExporter
        tp.add_span_processor(BatchSpanProcessor(OTLPSpanExporter(endpoint + "/v1/traces"), schedule_delay_millis=500))
        reader = PeriodicExportingMetricReader(OTLPMetricExporter(endpoint + "/v1/metrics"), export_interval_millis=2000)
    else:
        reader = InMemoryMetricReader()
    if span_file: tp.add_span_processor(SimpleSpanProcessor(JsonLineSpanExporter(span_file)))
    if not endpoint and not span_file:
        mem = InMemorySpanExporter(); tp.add_span_processor(SimpleSpanProcessor(mem))
    mp = MeterProvider(resource=res, metric_readers=[reader], views=[
        View(instrument_name="http.server.request.duration", aggregation=ExplicitBucketHistogramAggregation(DURATION_BOUNDS)),
        View(instrument_name="http.server.duration", aggregation=ExplicitBucketHistogramAggregation(tuple(b * 1000 for b in DURATION_BOUNDS)))])
    trace.set_tracer_provider(tp); metrics.set_meter_provider(mp)
    return tp, mp, mem, reader
