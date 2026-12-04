"""A stand-in for a pager and a ticket queue: prints each notification Alertmanager sends, one line per notification. Usage: ch17_receiver.py PORT NAME"""
import http.server, json, sys, time
port, name = int(sys.argv[1]), sys.argv[2]
T0 = time.time()
class H(http.server.BaseHTTPRequestHandler):
    def do_POST(self):
        d = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        al = ", ".join(f"{a['labels'].get('alertname')}[{a['labels'].get('pod') or a['labels'].get('zone') or ''}]" for a in d["alerts"])
        print(f"+{time.time() - T0:4.0f}s  {name:<6} {d['status']:<9} group={d['groupLabels']}  {len(d['alerts'])} alert(s): {al}", flush=True)
        self.send_response(200); self.end_headers()
    def log_message(self, *a): pass
http.server.HTTPServer(("127.0.0.1", port), H).serve_forever()
