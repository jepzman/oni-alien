# schedsim.py · Chapter 14: how the scheduler places six checkout pods, with and without a zone spread rule.
# A small model of filtering (can this node take the pod?) and scoring (which node is best?).
from collections import Counter

NODES = [  # name, zone, allocatable CPU (millicores), CPU already requested, taints
    ("a-1", "eu-west-1a", 2000, 200, []), ("a-2", "eu-west-1a", 2000, 200, []),   # just added in 1a: nearly empty
    ("b-1", "eu-west-1b", 2000, 1100, []), ("c-1", "eu-west-1c", 2000, 1100, []),
    ("spot-1", "eu-west-1b", 2000, 0, ["workload=batch:NoSchedule"]),             # batch only (Chapter 7)
]
POD_CPU = 300  # checkout's CPU request


def place(spread, tolerations=()):
    used = {n[0]: n[3] for n in NODES}
    per_zone = Counter()
    for i in range(6):
        feasible = []
        for name, zone, alloc, _, taints in NODES:
            if used[name] + POD_CPU > alloc:
                continue                                        # filter: not enough unrequested CPU
            if any(t not in tolerations for t in taints):
                continue                                        # filter: a taint the pod doesn't tolerate
            if spread:                                          # filter: maxSkew 1 across zones, DoNotSchedule
                zones = {n[1] for n in NODES if not n[4]}
                if per_zone[zone] + 1 - min(per_zone[z] for z in zones) > 1:
                    continue
            free_after = alloc - used[name] - POD_CPU
            feasible.append((round(100 * free_after / alloc), name, zone))   # score: least allocated wins
        score, name, zone = max(feasible)
        used[name] += POD_CPU
        per_zone[zone] += 1
        print(f"  checkout-{i}  ->  {name:<6} {zone}  (score {score}, {len(feasible)} feasible nodes)")
    print("  pods per zone:", dict(sorted(per_zone.items())))


print("without a spread rule (the scheduler prefers the emptiest nodes):")
place(spread=False)
print("\nwith topologySpreadConstraints on zone, maxSkew 1, DoNotSchedule:")
place(spread=True)
