# bank.py · Chapter 7: a pretend payment provider. POST /pay pays a venue; GET /ledger lists every payment.
# With an Idempotency-Key header, a repeated request is answered but not paid again, like real payment APIs.
import json, threading
from http.server import ThreadingHTTPServer, BaseHTTPRequestHandler

ledger, seen, lock = [], {}, threading.Lock()


class Handler(BaseHTTPRequestHandler):
    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        key = self.headers.get("Idempotency-Key")
        with lock:
            if key and key in seen:
                return self.reply({"status": "already paid", "payment": seen[key]})
            payment = len(ledger) + 1
            ledger.append(f"#{payment} {body['venue']} {body['amount']:.2f} EUR")
            if key:
                seen[key] = payment
        self.reply({"status": "paid", "payment": payment})

    def do_GET(self):
        with lock:
            text = "\n".join(ledger) + f"\n{len(ledger)} payments\n"
        self.send_response(200)
        self.end_headers()
        self.wfile.write(text.encode())

    def reply(self, data):
        out = json.dumps(data).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.end_headers()
        self.wfile.write(out)

    def log_message(self, *args):
        pass


print("bank listening on :8080", flush=True)
ThreadingHTTPServer(("0.0.0.0", 8080), Handler).serve_forever()
