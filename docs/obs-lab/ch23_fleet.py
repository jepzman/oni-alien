"""Lab 23: a sample of what 25 services emit, written as span files (one JSON object per span) in the format of the Chapter 7 files, in two states:
  before: the fleet as the audit found it, with typical convention violations;   after: the same fleet once the shared library and the fixes are rolled out.
The services, teams and violations are INVENTED for this book. Usage: ch23_fleet.py before|after OUTDIR"""
import json, os, random, sys
state, out = sys.argv[1], sys.argv[2]; os.makedirs(out, exist_ok=True)
rnd = random.Random(23)
SERVICES = [("checkout", "checkout"), ("waiting-room", "checkout"), ("ticketing", "checkout"), ("seat-holds", "checkout"), ("orders", "checkout"), ("pricing", "checkout"),
            ("payments", "checkout"), ("fans-api", "fans"), ("accounts", "fans"), ("notifications", "fans"), ("search", "fans"), ("recommendations", "fans"), ("fan-web", "fans"),
            ("posters", "venues"), ("venue-tools", "venues"), ("payouts", "venues"), ("reports", "venues"), ("venue-onboarding", "venues"), ("exports", "venues"),
            ("scan-api", "door"), ("door-sync", "door"), ("door-devices", "door"), ("gateway", "platform"), ("flags", "platform"), ("audit-log", "platform")]
# violations that occur in the 'before' state, by service (invented)
VIOLATIONS = {
    "payments": ["no_version"], "posters": ["no_env", "id_in_name"], "reports": ["email_attr"], "venue-tools": ["camel_attr"], "notifications": ["email_attr", "custom_no_prefix"],
    "accounts": ["email_attr"], "door-sync": ["no_team"], "exports": ["id_in_name", "no_version"], "search": ["custom_no_prefix"], "recommendations": ["no_env", "no_team", "camel_attr"],
    "audit-log": ["no_version"], "waiting-room": ["id_in_name"], "orders": ["custom_no_prefix"], "fan-web": ["camel_attr"], "venue-onboarding": ["no_team", "no_env"], "flags": ["custom_no_prefix"]}
for svc, team in SERVICES:
    viol = VIOLATIONS.get(svc, []) if state == "before" else []
    res = {"service.name": svc, "service.version": "2029.03.1", "deployment.environment.name": "production", "stagedoor.team": team}
    if "no_version" in viol: del res["service.version"]
    if "no_env" in viol: del res["deployment.environment.name"]
    if "no_team" in viol: del res["stagedoor.team"]
    with open(os.path.join(out, f"{svc}.jsonl"), "w") as f:
        for i in range(40):
            attrs = {"http.route": f"/{svc}/items/{{id}}", "http.response.status_code": 200, "stagedoor.region": rnd.choice(["PT-Lisbon", "ES-Madrid", "ES-Barcelona"])}
            name = f"GET /{svc}/items/{{id}}"
            if "id_in_name" in viol: name = f"GET /{svc}/items/{rnd.randint(10000, 99999)}"
            if "email_attr" in viol: attrs["fan.email"] = "x@stagedoor.example"
            if "camel_attr" in viol: attrs["orderId"] = rnd.randint(1000, 9999)
            if "custom_no_prefix" in viol: attrs["seat_row"] = "B"
            f.write(json.dumps(dict(service=svc, resource=res, name=name, attributes=attrs)) + "\n")
print(f"{state}: wrote {len(SERVICES)} service files to {out}")
