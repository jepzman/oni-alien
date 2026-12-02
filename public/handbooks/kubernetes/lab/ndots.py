# ndots.py · Chapter 9: which DNS queries a pod makes for a name, with Kubernetes' search list and ndots
# The rule (glibc and musl): a name with at least `ndots` dots, or ending in ".", is tried as written first;
# any other name is tried with each search domain appended first, and as written last.
import sys

NAMESPACE = "fans"
SEARCH = [f"{NAMESPACE}.svc.cluster.local", "svc.cluster.local", "cluster.local", "eu-west-1.compute.internal"]
EXISTS = {"events.fans.svc.cluster.local", "db.checkout.svc.cluster.local",
          "api.payments.example", "sqs.eu-west-1.amazonaws.com"}   # what the pretend DNS can answer


def queries(name, ndots):
    if name.endswith("."):
        return [name.rstrip(".")]
    as_written = [name]
    searched = [f"{name}.{domain}" for domain in SEARCH]
    return as_written + searched if name.count(".") >= ndots else searched + as_written


def resolve(name, ndots):
    tried = []
    for q in queries(name, ndots):
        tried.append(q)
        if q in EXISTS:
            return tried, q
    return tried, None


ndots = int(sys.argv[1]) if len(sys.argv) > 1 else 5
print(f"pod in namespace {NAMESPACE}, ndots:{ndots}\n")
for name in ["events", "db.checkout", "api.payments.example", "api.payments.example.", "sqs.eu-west-1.amazonaws.com"]:
    tried, found = resolve(name, ndots)
    print(f"{name}  ->  {found or 'not found'} after {len(tried)} lookup(s)")
    for q in tried[:-1] if found else tried:
        print(f"    NXDOMAIN  {q}")
print("\n(each lookup is usually two queries, A and AAAA, so double the count for the DNS server's load)")
