# probelab.py · Chapters 4 and 5: a checkout service, and a stand-in database you can make slow on purpose.
# ROLE=db: answers /query, slowly after /slow. ROLE=checkout (default): calls the database, has three health endpoints.
import os, signal, sys, threading, time, urllib.request
from http.server import ThreadingHTTPServer, BaseHTTPRequestHandler

ROLE = os.environ.get("ROLE", "checkout")
VERSION = os.environ.get("VERSION", "1")
DB_URL = os.environ.get("DB_URL", "http://db:8080/query")
STARTUP_SECONDS = float(os.environ.get("STARTUP_SECONDS", "0"))
state = {"ready": False, "stopping": False, "slow": False}


def ask_database(timeout):
    with urllib.request.urlopen(DB_URL, timeout=timeout) as r:
        return r.read().decode().strip()


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        if ROLE == "db":
            if self.path == "/slow":
                state["slow"] = True
                return self.reply(200, "database is now slow (3 s per query)")
            if self.path == "/fast":
                state["slow"] = False
                return self.reply(200, "database is fast again")
            time.sleep(3 if state["slow"] else 0.01)
            return self.reply(200, "1 row")
        if self.path == "/livez":       # can this process answer at all? Nothing else.
            return self.reply(200, "alive")
        if self.path == "/readyz":      # should traffic come here? Warmed up and not stopping.
            ok = state["ready"] and not state["stopping"]
            return self.reply(200 if ok else 503, "ready" if ok else "not ready")
        if self.path == "/deepz":       # the trap: health that depends on the database
            try:
                return self.reply(200, "database says " + ask_database(timeout=5))
            except OSError as e:
                return self.reply(503, f"database unreachable: {e}")
        if self.path == "/":
            try:
                return self.reply(200, f"checkout v{VERSION} on {os.environ.get('HOSTNAME', '?')}: {ask_database(timeout=10)}")
            except OSError as e:
                return self.reply(503, f"checkout v{VERSION}: database unreachable: {e}")
        self.reply(404, "not found")

    def reply(self, code, text):
        body = (text + "\n").encode()
        self.send_response(code)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):
        pass


def warm_up():
    time.sleep(STARTUP_SECONDS)         # stands in for loading caches and opening connections
    state["ready"] = True
    print(f"{ROLE} v{VERSION} ready after {STARTUP_SECONDS:.0f} s", flush=True)


def on_sigterm(signum, frame):
    print("SIGTERM: not ready any more; finishing requests in progress, then exiting", flush=True)
    state["stopping"] = True
    threading.Thread(target=server.shutdown).start()


if os.environ.get("REQUIRE_PAYMENT_URL") == "1" and not os.environ.get("PAYMENT_URL"):
    sys.exit(f"{ROLE} v{VERSION}: PAYMENT_URL is not set, exiting")   # Chapter 5's broken release
server = ThreadingHTTPServer(("0.0.0.0", 8080), Handler)
signal.signal(signal.SIGTERM, on_sigterm)
threading.Thread(target=warm_up, daemon=True).start()
print(f"{ROLE} v{VERSION} listening on :8080", flush=True)
server.serve_forever()
print("stopped cleanly", flush=True)
