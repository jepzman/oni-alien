# payouts.py · Chapter 7: pay each venue what it's owed for a period, one second per venue.
# USE_KEYS=1 sends an idempotency key per venue and period, so running the job twice pays nobody twice.
import json, os, time, urllib.request

BANK = os.environ.get("BANK_URL", "http://bank:8080/pay")
PERIOD = os.environ.get("PERIOD", "2028-04")
USE_KEYS = os.environ.get("USE_KEYS") == "1"
VENUES = {"sala-ribeira": 1840.50, "teatro-norte": 960.00, "cave-23": 412.75, "armazem-f": 2210.00,
          "sala-sur": 1305.20, "la-nave": 2875.00, "club-tejo": 640.40, "auditorio-sol": 1990.00}

for venue, amount in VENUES.items():
    headers = {"Content-Type": "application/json"}
    if USE_KEYS:
        headers["Idempotency-Key"] = f"payout-{PERIOD}-{venue}"   # the same venue and period: the same key
    data = json.dumps({"venue": venue, "amount": amount}).encode()
    with urllib.request.urlopen(urllib.request.Request(BANK, data, headers), timeout=10) as r:
        print(f"{venue:<14} {amount:>8.2f} EUR  {json.loads(r.read())['status']}", flush=True)
    time.sleep(1)
print(f"payouts for {PERIOD} done", flush=True)
