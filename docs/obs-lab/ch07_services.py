"""Chapter 7 lab: four small processes (gateway, checkout, payments, worker), each writing its own span file.
  python3 ch07_services.py ROLE OUTDIR      ROLE is gateway | checkout | payments | worker
Set BREAK=payments to make checkout call payments with a client that is not instrumented (no traceparent header),
or BREAK=queue to make checkout publish messages without the trace context. Slowness is built in (a toy)."""
import json, os, sys, time, urllib.request
os.environ["OTEL_SEMCONV_STABILITY_OPT_IN"] = "http"
role, outdir = sys.argv[1], sys.argv[2]
import requests, uvicorn
from fastapi import FastAPI, Header
from opentelemetry import trace, propagate, context
from opentelemetry.instrumentation.fastapi import FastAPIInstrumentor
from opentelemetry.instrumentation.requests import RequestsInstrumentor
from opentelemetry.trace import Link, SpanKind
import stagedoor_otel

PORTS = dict(gateway=8201, checkout=8202, payments=8203)
QUEUE = os.path.join(outdir, "queue.jsonl")
stagedoor_otel.setup(role, span_file=os.path.join(outdir, f"spans_{role}.jsonl"))
tracer = trace.get_tracer("stagedoor." + role)
RequestsInstrumentor().instrument()
app = FastAPI()
BREAK = os.environ.get("BREAK", "")

@app.post("/checkout")
def checkout(body: dict, x_region: str = Header("PT-Lisbon"), x_synthetic: str = Header("")):
    trace.get_current_span().set_attribute("stagedoor.region", x_region)
    if x_synthetic: trace.get_current_span().set_attribute("stagedoor.synthetic", True)       # probe traffic is marked (chapter 9)
    if role == "gateway":
        return requests.post(f"http://127.0.0.1:{PORTS['checkout']}/checkout", json=body, headers={"x-region": x_region, "x-synthetic": x_synthetic}).json()
    with tracer.start_as_current_span("hold seat"):
        time.sleep(0.005)
    if BREAK == "payments":                                   # a client library nobody instrumented
        req = urllib.request.Request(f"http://127.0.0.1:{PORTS['payments']}/charge", data=b"{}", headers={"content-type": "application/json"})
        urllib.request.urlopen(req).read()
    else:
        requests.post(f"http://127.0.0.1:{PORTS['payments']}/charge", json={})
    with tracer.start_as_current_span("publish confirmation", kind=SpanKind.PRODUCER) as span:
        carrier = {}
        if BREAK != "queue": propagate.inject(carrier)        # puts traceparent into the message attributes
        msg = dict(order=body["order"], attributes=carrier, sent_ms=int(time.time() * 1000))
        with open(QUEUE, "a") as f: f.write(json.dumps(msg) + "\n")
    return {"ok": True}

@app.post("/charge")
def charge(body: dict):
    time.sleep(0.02); return {"status": "authorised"}

if role in PORTS:
    FastAPIInstrumentor.instrument_app(app, exclude_spans=["receive", "send"])
    uvicorn.run(app, port=PORTS[role], log_level="error")
else:                                                          # worker: consume the queue once, then exit
    for line in open(QUEUE):
        msg = json.loads(line)
        ctx = propagate.extract(msg["attributes"])             # empty context if no traceparent was sent
        with tracer.start_as_current_span("process confirmation", context=ctx, kind=SpanKind.CONSUMER,
                attributes={"messaging.system": "aws_sqs", "messaging.operation.type": "process", "stagedoor.queue.wait_ms": int(time.time() * 1000) - msg["sent_ms"]}):
            time.sleep(0.01)
