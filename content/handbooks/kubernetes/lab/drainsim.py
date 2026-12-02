# drainsim.py · Chapter 16: a node-group upgrade drains nodes; how many checkout pods stay ready?
# Six checkout pods, two on each of three old nodes. Replacement pods need 30 s to become ready.
# Checkout needs 5 ready pods for normal traffic. The upgrade waits 60 s between batches (a new node starting).
NEEDED, START_SECONDS, GAP = 5, 30, 60


def upgrade(name, nodes_at_once, max_unavailable=None):
    pods = [{"node": f"old-{i // 2}", "ready_at": -1} for i in range(6)]
    old_nodes = ["old-0", "old-1", "old-2"]
    draining, lowest, short_seconds, t, next_batch = [], 6, 0, 0, 0
    while old_nodes or draining:
        if not draining and t >= next_batch:               # start the next batch of drains
            draining, old_nodes = old_nodes[:nodes_at_once], old_nodes[nodes_at_once:]
        for node in draining:
            for pod in [p for p in pods if p["node"] == node]:
                not_ready = sum(1 for p in pods if p["ready_at"] > t)
                if max_unavailable is not None and not_ready >= max_unavailable:
                    break                                  # the eviction API refuses: the budget is used up
                pod["node"], pod["ready_at"] = "new", t + START_SECONDS   # evicted; replacement starts
        if draining and not [n for n in draining if any(p["node"] == n for p in pods)]:
            next_batch = t + GAP                           # batch drained: the next waits for a new node
        draining = [n for n in draining if any(p["node"] == n for p in pods)]
        ready = sum(1 for p in pods if p["ready_at"] <= t)
        lowest = min(lowest, ready)
        short_seconds += ready < NEEDED
        t += 1
    while any(p["ready_at"] > t for p in pods):            # let the last replacements finish
        ready = sum(1 for p in pods if p["ready_at"] <= t)
        lowest, short_seconds, t = min(lowest, ready), short_seconds + (ready < NEEDED), t + 1
    print(f"{name:<40}{lowest:>14}{short_seconds:>16} s{t:>10} s")


print(f"{'drain':<40}{'fewest ready':>14}{'below 5 ready':>18}{'took':>11}")
upgrade("one node at a time, no budget", 1)
upgrade("two nodes at once, no budget", 2)
upgrade("two nodes at once, maxUnavailable: 1", 2, max_unavailable=1)
