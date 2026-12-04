"""Lab 23: the shared library at work: one call at start-up, and guard rails on attribute names. Real OpenTelemetry SDK, in-memory exporter."""
import stagedoor_telemetry as st
from opentelemetry.sdk.trace.export import SimpleSpanProcessor
from opentelemetry.sdk.trace.export.in_memory_span_exporter import InMemorySpanExporter
mem = InMemorySpanExporter()
print("1. a service that forgets its team is refused at start-up:")
try: st.init("orphan", "2029.03.1", "production", None)
except Exception as e: print("   ", type(e).__name__, e)
st.init("seat-holds", "2029.03.1", "production", "checkout", exporter=SimpleSpanProcessor(mem))
with st.tracer().start_as_current_span("hold seat") as span:
    st.set_attributes(span, event__id="vela-norte-2029-03-09", seat="B7", region="ES-Madrid")
    print("2. valid attributes are set with the right prefix:")
    print("   ", sorted(span.attributes))
    print("3. bad attributes are refused where they are written:")
    for bad in ("fan__email", "Seat", "orderId"):
        try: st.set_attributes(span, **{bad: "v"})
        except ValueError as e: print("   ", e)
        else: print(f"    {bad}: accepted")
print("4. the resource every span carries:")
print("   ", dict((k, v) for k, v in mem.get_finished_spans()[0].resource.attributes.items() if k.startswith(("service", "deployment", "stagedoor"))))
