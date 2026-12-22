"""Serves ch14_kube_sample.prom on :9102, and makes the CPU counters grow so rate() has something to show (checkout pods 0.2 cores, payments 0.9)."""
import http.server, re, time
T0 = time.time()
RATES = {"checkout-7d9f-aaa": .2, "checkout-7d9f-bbb": .15, "payments-55c-ccc": .9}
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        out = []
        for line in open("ch14_kube_sample.prom"):
            m = re.match(r'(container_cpu_usage_seconds_total\{.*pod="([^"]+)".*\}) (\S+)', line)
            out.append(f"{m.group(1)} {float(m.group(3)) + RATES[m.group(2)] * (time.time() - T0):.3f}\n" if m else line)
        body = "".join(out).encode(); self.send_response(200); self.send_header("Content-Type", "text/plain; version=0.0.4"); self.end_headers(); self.wfile.write(body)
    def log_message(self, *a): pass
http.server.HTTPServer(("127.0.0.1", 9102), H).serve_forever()
