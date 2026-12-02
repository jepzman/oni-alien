# costcalc.py · Chapter 24: a month of one production cluster, split by team from requests, with idle capacity
# on its own line; then what right-sizing and Graviton would change.
# Usage: python3 costcalc.py      Prices: eu-west-1 on-demand, Linux. SPOT and GRAVITON are assumptions: check yours.
import math

HOURS = 730                                    # hours in an average month
NODE = dict(type="m5.large", price=0.107, cpu=1.93, mem=7.1)  # $/hour; allocatable vCPU and GiB after system reserve
CONTROL_PLANE = 0.10                           # $/hour, a version in standard support
SPOT = 0.35                                    # assumed Spot price as a share of on-demand (it varies by type and zone)
GRAVITON = 0.80                                # assumed price of a comparable Graviton node as a share of m5
PER_CPU = NODE["price"] / 2 / NODE["cpu"]      # the rule: half of a node's price for its CPU, half for its memory
PER_GIB = NODE["price"] / 2 / NODE["mem"]

# team, workload, pods, request (vCPU, GiB), p95 use (vCPU, GiB), hours a month the pods run
WORKLOADS = [
    ("checkout", "checkout",          6, 0.50, 0.50, 0.18, 0.30, HOURS),
    ("checkout", "waitingroom",       3, 0.25, 0.25, 0.06, 0.12, HOURS),
    ("checkout", "on-sale pre-scale", 34, 0.50, 0.50, 0.20, 0.30, 40),   # KEDA's extra pods around on-sales
    ("fans",     "app-api",           4, 0.50, 0.50, 0.12, 0.26, HOURS),
    ("fans",     "web",               3, 0.25, 0.38, 0.07, 0.20, HOURS),
    ("fans",     "events",            3, 0.25, 0.25, 0.05, 0.14, HOURS),
    ("fans",     "accounts",          2, 0.25, 0.25, 0.04, 0.15, HOURS),
    ("fans",     "notifications",     2, 0.25, 0.25, 0.02, 0.09, HOURS),
    ("venues",   "venue-tools",       2, 0.50, 0.50, 0.06, 0.20, HOURS),
    ("venues",   "posters",           2, 0.25, 0.25, 0.03, 0.11, HOURS),
    ("venues",   "payouts (batch)",   1, 1.00, 0.75, 0.70, 0.60, 62),    # batch runs on Spot nodes (Ch. 14)
    ("venues",   "reports (batch)",   4, 1.00, 2.00, 0.80, 1.40, 90),
    ("door",     "scan-api",          3, 0.50, 0.50, 0.09, 0.22, HOURS),
    ("door",     "door-sync",         2, 0.25, 0.25, 0.02, 0.08, HOURS),
    ("platform", "gateway proxies",   3, 0.50, 0.50, 0.15, 0.20, HOURS),
    ("platform", "add-ons",           1, 2.40, 4.20, 1.10, 2.60, HOURS),  # Argo CD, Kyverno, KEDA, Karpenter, ESO, DNS...
]
EXTRA_NODE_HOURS = 700    # on-demand nodes Karpenter added around on-sales, including the time to scale back down
SPOT_NODE_HOURS = 260     # Spot nodes Karpenter started for batch


def cost(cpu, mem, hours):
    return (cpu * PER_CPU + mem * PER_GIB) * hours


def show(title, rows, steady_nodes, node_price=1.0):
    teams, req_cpu, req_mem = {}, 0.0, 0.0
    for team, name, pods, rc, rm, uc, um, hours in rows:
        price = (SPOT if "batch" in name else 1.0) * node_price
        t = teams.setdefault(team, [0.0, 0.0])
        t[0] += cost(rc, rm, hours) * pods * price
        t[1] += cost(uc, um, hours) * pods * price
        req_cpu += rc * pods * hours * PER_CPU * price
        req_mem += rm * pods * hours * PER_GIB * price
    on_demand_hours = steady_nodes * HOURS + EXTRA_NODE_HOURS
    nodes = (on_demand_hours + SPOT_NODE_HOURS * SPOT) * NODE["price"] * node_price
    capacity_half = nodes / 2                           # half the node money buys CPU, half memory
    control = CONTROL_PLANE * HOURS
    print(f"\n{title}\n{'team':<10}{'requested':>10}{'used (p95)':>12}{'unused':>8}")
    for team, (r, u) in teams.items():
        print(f"{team:<10}{'$' + format(r, '.0f'):>10}{'$' + format(u, '.0f'):>12}{'$' + format(r - u, '.0f'):>8}")
    print(f"{'idle':<10}{'$' + format(nodes - req_cpu - req_mem, '.0f'):>10}   nobody requested it: "
          f"CPU ${capacity_half - req_cpu:.0f}, memory ${capacity_half - req_mem:.0f}")
    print(f"{'control':<10}{'$' + format(control, '.0f'):>10}   EKS control plane")
    print(f"{'total':<10}{'$' + format(nodes + control, '.0f'):>10}   {steady_nodes} nodes all month + "
          f"{EXTRA_NODE_HOURS} on-demand and {SPOT_NODE_HOURS} Spot node-hours")
    return nodes + control


def rightsized(rows):  # request = p95 use + 30%, at least 0.05 vCPU and 0.0625 GiB; batch and add-ons unchanged
    out = []
    for team, name, pods, rc, rm, uc, um, hours in rows:
        if "batch" in name or team == "platform":
            out.append((team, name, pods, rc, rm, uc, um, hours))
        else:
            out.append((team, name, pods, max(0.05, round(uc * 1.3, 2)), max(0.0625, round(um * 1.3, 2)), uc, um, hours))
    return out


before = show("September, as billed", WORKLOADS, 9)
small = rightsized(WORKLOADS)
steady_cpu = sum(w[2] * w[3] for w in small if w[7] == HOURS)   # pods that run all month
steady_mem = sum(w[2] * w[4] for w in small if w[7] == HOURS)
nodes_needed = max(math.ceil(steady_cpu / (NODE["cpu"] * 0.8)), math.ceil(steady_mem / (NODE["mem"] * 0.8)), 3)
nodes_needed += -nodes_needed % 3                               # the same number of nodes in each zone
print(f"\nRight-sized steady requests: {steady_cpu:.1f} vCPU, {steady_mem:.1f} GiB -> {nodes_needed} nodes at 80% packing")
after = show("Right-sized", small, nodes_needed)
grav = show("Right-sized, on Graviton", small, nodes_needed, node_price=GRAVITON)
print(f"\nmonth: ${before:.0f} -> ${after:.0f} -> ${grav:.0f}  ({1 - grav / before:.0%} less)")
