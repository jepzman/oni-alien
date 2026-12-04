"""Chapter 3 lab: from free-text logs to structured events. Standard library plus jq for the queries.
Writes two log files, as two services would, then answers questions with jq."""
import contextvars, json, logging, random, re, subprocess, sys, time, uuid

request_id = contextvars.ContextVar("request_id", default="-")
trace_id = contextvars.ContextVar("trace_id", default="-")

class JsonFormatter(logging.Formatter):
    def __init__(self, service): super().__init__(); self.service = service
    def format(self, rec):
        d = dict(ts=rec.created_iso, level=rec.levelname, service=self.service, event=rec.getMessage(),
                 request_id=request_id.get(), trace_id=trace_id.get())
        d.update(getattr(rec, "fields", {}))
        return json.dumps(d, separators=(",", ":"), sort_keys=False)

EMAIL = re.compile(r"[\w.+-]+@[\w-]+\.[\w.]+")
CARD = re.compile(r"\b\d{13,19}\b")
def scrub(v):
    return CARD.sub("[card]", EMAIL.sub("[email]", v)) if isinstance(v, str) else v

class Scrub(logging.Filter):
    """Last line of defence: redact emails and card numbers in the event text and every field."""
    def filter(self, rec):
        rec.msg = scrub(rec.getMessage()); rec.args = ()
        rec.fields = {k: scrub(v) for k, v in getattr(rec, "fields", {}).items()}
        return True

def make_logger(service, path):
    lg = logging.getLogger(service); lg.setLevel(logging.DEBUG); lg.handlers.clear(); lg.propagate = False
    h = logging.FileHandler(path, mode="w"); h.setFormatter(JsonFormatter(service)); h.addFilter(Scrub()); lg.addHandler(h)
    old = logging.getLogRecordFactory()
    def factory(*a, **k):
        r = old(*a, **k); r.created_iso = stamp(clock[0]); return r
    logging.setLogRecordFactory(factory)
    return lg
clock = [0]                                    # a fake clock in ms, so the output is repeatable
def stamp(ms):
    t = 17 * 60 * 1000 + ms                    # the run starts at 10:17:00
    return "2028-11-17T10:%02d:%02d.%03dZ" % (t // 60000, t // 1000 % 60, t % 1000)

gateway = make_logger("gateway", "gateway.log")
checkout = make_logger("checkout", "checkout.log")
def ev(lg, level, event, adv=3, **fields):
    clock[0] += adv
    lg.log(level, event, extra={"fields": fields})

rnd = random.Random(3)
plan = [("PT-Lisbon", "ok"), ("ES-Madrid", "slow"), ("PT-Porto", "ok"), ("ES-Madrid", "declined"), ("PT-Lisbon", "ok"), ("ES-Madrid", "slow")]
for region, outcome in plan:
    request_id.set("req-" + uuid.UUID(int=rnd.getrandbits(128)).hex[:8]); trace_id.set(uuid.UUID(int=rnd.getrandbits(128)).hex)
    clock[0] += 700
    ev(gateway, logging.INFO, "request started", route="/checkout", region=region)
    ev(checkout, logging.DEBUG, "seat hold query", rows=1)
    ev(checkout, logging.INFO, "charge requested", amount_eur=48.0, payer="ines.demo@stagedoor.example" if outcome == "declined" else "fan-" + str(rnd.randint(1000, 9999)))
    if outcome == "declined":
        ev(checkout, logging.WARNING, "charge declined for card 4111111111111111", reason="insufficient_funds", fan_email="ines.demo@stagedoor.example")
    ev(gateway, logging.INFO, "request done", adv=(4100 if outcome == "slow" else 260), route="/checkout", region=region, status=402 if outcome == "declined" else 200, ms=4100 if outcome == "slow" else 260)

def sh(cmd):
    print("$", cmd); sys.stdout.flush(); print(subprocess.run(cmd, shell=True, capture_output=True, text=True).stdout.rstrip())

print("--- one gateway line and one checkout line")
sh("head -n1 gateway.log; sed -n 3p checkout.log")
print("\n--- Q1: how many checkout requests took over 3 s, by region?")
sh("""jq -r 'select(.event=="request done" and .ms>3000) | .region' gateway.log | sort | uniq -c""")
print("\n--- Q2: everything that happened to the declined request, across both services, in order")
sh("""rid=$(jq -r 'select(.event=="request done" and .status==402) | .request_id' gateway.log); echo "request_id=$rid"; cat gateway.log checkout.log | jq -c --arg r "$rid" 'select(.request_id==$r) | [.ts,.service,.level,.event]' | sort""")
print("\n--- Q3: errors and warnings in the checkout service (the card number and email were scrubbed)")
sh("""jq -c 'select(.level=="WARNING")' checkout.log""")
print("\n--- Q4: how much of checkout.log is each level?")
sh("""jq -r '[.level, (tojson | length + 1)] | @tsv' checkout.log | awk '{n[$1]++; b[$1]+=$2} END {for (l in n) printf "%-8s %2d lines %5d bytes\\n", l, n[l], b[l]}' | sort""")
