"""Lab 21: sends 2,000 spans that carry personal data in the ways it usually leaks: a named email attribute, an authorization header, an email and a card number
inside a URL, an email inside an exception message, a bearer token inside a string, plus two disguised forms a regular expression will miss.
All values are made up. Set OTEL_EXPORTER_OTLP_ENDPOINT."""
import random, time
from opentelemetry import trace
from opentelemetry.sdk.resources import Resource
from opentelemetry.sdk.trace import TracerProvider
from opentelemetry.sdk.trace.export import BatchSpanProcessor
from opentelemetry.exporter.otlp.proto.http.trace_exporter import OTLPSpanExporter
tp = TracerProvider(resource=Resource.create({"service.name": "checkout"}))
tp.add_span_processor(BatchSpanProcessor(OTLPSpanExporter("http://127.0.0.1:4318/v1/traces"), schedule_delay_millis=200))
tracer = tp.get_tracer("lab"); rnd = random.Random(21)
for i in range(2000):
    email = f"fan{i}@stagedoor.example"
    attrs = {"stagedoor.region": "ES-Madrid", "stagedoor.order.id": 70000 + i}
    kind = i % 8
    if kind == 0: attrs["fan.email"] = email                                              # a named attribute
    if kind == 1: attrs["http.request.header.authorization"] = "Bearer demo.not-a-real-token"
    if kind == 2: attrs["url.full"] = f"https://tickets.stagedoor.example/confirm?email={email}&card=4111111111111111"   # inside a URL
    if kind == 3: attrs["exception.message"] = f"validation failed for {email}: card 4111111111111111 rejected"          # inside free text
    if kind == 4: attrs["debug.note"] = "retry with header Authorization: Bearer abc.def-ghi_123"                         # a token in a string
    if kind == 5: attrs["debug.note"] = "card 4111 1111 1111 1111 declined"              # DISGUISED: spaces between digit groups
    if kind == 6: attrs["debug.note"] = f"contact fan{i} at stagedoor dot example"        # DISGUISED: an obfuscated address
    with tracer.start_as_current_span("POST /checkout", attributes=attrs): pass
tp.force_flush(); tp.shutdown(); print("sent 2000 spans")
