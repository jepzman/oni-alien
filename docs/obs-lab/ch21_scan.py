"""Lab 21: scans a Collector's output file for personal data in every attribute value and counts what is still there."""
import json, re, sys
PATTERNS = {"email": re.compile(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}"), "13-19 digit number": re.compile(r"\b\d{13,19}\b"),
            "bearer token": re.compile(r"Bearer [A-Za-z0-9._~+/=-]{8,}"), "spaced card number": re.compile(r"\b(?:\d{4}[ -]){3}\d{4}\b"),
            "obfuscated address": re.compile(r"\w+ at \w+ dot \w+"), "unhashed fan.email": None}
counts = {k: 0 for k in PATTERNS}; spans = 0
for line in open(sys.argv[1]):
    for rs in json.loads(line).get("resourceSpans", []):
        for ss in rs["scopeSpans"]:
            for s in ss["spans"]:
                spans += 1
                for a in s.get("attributes", []):
                    v = a["value"].get("stringValue", "")
                    if a["key"] == "fan.email" and "@" in v: counts["unhashed fan.email"] += 1
                    if a["key"] == "http.request.header.authorization": counts["bearer token"] += 1
                    for k, p in PATTERNS.items():
                        if p and k != "bearer token" and p.search(v): counts[k] += 1
                    if PATTERNS["bearer token"].search(v) and a["key"] != "http.request.header.authorization": counts["bearer token"] += 1
print(f"{sys.argv[1]}: {spans} spans scanned")
for k, v in counts.items(): print(f"   {k:<22}{v:>6}")
