# policycheck.py · Chapter 12: who may connect to the door team's scan-api, under different NetworkPolicies.
# Models Kubernetes' ingress rules: a pod selected by any policy is isolated, and allowed only what some rule allows.
PODS = [("gateway", "envoy", {"app": "envoy"}), ("gateway", "debug-shell", {"app": "debug"}),
        ("fans", "web", {"app": "web"}), ("checkout", "checkout", {"app": "checkout"}),
        ("door", "scan-api", {"app": "scan-api"}), ("door", "door-worker", {"app": "door-worker"})]


def matches(selector, labels):
    return all(labels.get(k) == v for k, v in selector.items())   # an empty selector matches everything


def ns_labels(ns):
    return {"kubernetes.io/metadata.name": ns}                    # every namespace gets this label automatically


def peer_allows(peer, policy_ns, src_ns, src_labels):
    if "namespaceSelector" in peer and not matches(peer["namespaceSelector"], ns_labels(src_ns)):
        return False
    if "namespaceSelector" not in peer and src_ns != policy_ns:   # a podSelector alone means: in my namespace
        return False
    return matches(peer.get("podSelector", {}), src_labels)


def allowed(policies, src, dst):
    src_ns, _, src_labels = src
    dst_ns, _, dst_labels = dst
    selecting = [p for p in policies if p["namespace"] == dst_ns and matches(p["podSelector"], dst_labels)]
    if not selecting:
        return True                                               # not isolated: everything may connect
    return any(any(peer_allows(peer, p["namespace"], src_ns, src_labels) for peer in rule["from"])
               for p in selecting for rule in p["ingress"])


DENY = {"namespace": "door", "podSelector": {}, "ingress": []}      # default deny for the whole namespace
GATEWAY = {"namespaceSelector": {"kubernetes.io/metadata.name": "gateway"}}
ENVOY = {"podSelector": {"app": "envoy"}}
SAME_NS = {"podSelector": {}}
SCENARIOS = {
    "no policies": [],
    "default deny in door": [DENY],
    "+ allow envoy in gateway (one item: AND)": [DENY, {"namespace": "door", "podSelector": {"app": "scan-api"},
                                                  "ingress": [{"from": [{**GATEWAY, **ENVOY}, SAME_NS]}]}],
    "+ allow, written as two items (OR)": [DENY, {"namespace": "door", "podSelector": {"app": "scan-api"},
                                            "ingress": [{"from": [GATEWAY, ENVOY, SAME_NS]}]}],
}
scan_api = next(p for p in PODS if p[1] == "scan-api")
sources = [p for p in PODS if p is not scan_api]
print("who may connect to door/scan-api?\n")
print(f"{'':<42}" + "".join(f"{ns:>12}" for ns, _, _ in sources))
print(f"{'':<42}" + "".join(f"{name:>12}" for _, name, _ in sources))
for title, policies in SCENARIOS.items():
    print(f"{title:<42}" + "".join(f"{'yes' if allowed(policies, s, scan_api) else '-':>12}" for s in sources))
