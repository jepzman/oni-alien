"""Lab 8: sends 300 checkout spans and a duration histogram to the Collector over OTLP/HTTP.
Set OTEL_EXPORTER_OTLP_ENDPOINT=http://127.0.0.1:4318. Spans carry a made-up fan.email that the Collector should hash."""
import json, sys, time
from opentelemetry import metrics, trace
import stagedoor_otel
tp, mp, _, _ = stagedoor_otel.setup("checkout")
tracer, meter = trace.get_tracer("stagedoor.checkout"), metrics.get_meter("stagedoor.checkout")
hist = meter.create_histogram("http.server.request.duration", unit="s")
rows = [json.loads(l) for l in open(sys.argv[1])][:int(sys.argv[2]) if len(sys.argv) > 2 else 300]
for i, r in enumerate(rows):
    with tracer.start_as_current_span("POST /checkout", kind=trace.SpanKind.SERVER, attributes={
            "http.route": "/checkout", "stagedoor.region": r["region"], "stagedoor.app.version": r["app"], "http.response.status_code": r["status"],
            "fan.email": f"fan{i}@stagedoor.example", "http.request.header.authorization": "Bearer demo-not-a-real-token"}):
        pass
    hist.record(r["ms"] / 1000, {"stagedoor.region": r["region"], "stagedoor.app.version": r["app"]})
time.sleep(0.5); tp.force_flush(); mp.force_flush(); tp.shutdown(); mp.shutdown()
print("sent", len(rows), "spans and as many measurements")
