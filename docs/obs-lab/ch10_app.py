"""A tiny app that exposes metrics with prometheus_client on :8000, for Prometheus to scrape live."""
import random, time
from prometheus_client import Counter, Histogram, start_http_server
req = Counter("lab_requests", "Requests handled", ["status"])
dur = Histogram("lab_duration_seconds", "Request duration", buckets=(.05, .1, .2, .5, 1, 2))
start_http_server(8000, addr="127.0.0.1")
rnd = random.Random(1)
while True:
    d = rnd.lognormvariate(-2.2, .6); dur.observe(d)
    req.labels(status="500" if rnd.random() < .02 else "200").inc()
    time.sleep(0.05)
