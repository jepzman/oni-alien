# capacity.py · Chapter 25: the capacity plan for an on-sale. Pods and nodes for a waiting-room admission rate,
# with or without enough spare to lose a zone, and how long the queue takes to clear.
# Usage: python3 capacity.py [ADMIT_PER_SECOND] [QUEUE]       defaults: 1000 fans/s, 200000 fans
import math, sys

admit = int(sys.argv[1]) if len(sys.argv) > 1 else 1000   # fans the waiting room lets through per second
queue = int(sys.argv[2]) if len(sys.argv) > 2 else 200_000
ZONES = 3
NODE = dict(type="m5.large", cpu=1.93, mem=7.1, price=0.107)   # allocatable vCPU, GiB; $/hour on demand
DAEMONS = (0.25, 0.4)              # per node: CNI, kube-proxy, Pod Identity agent, log and metrics agents
SERVICES = [  # name, fans/s one pod handles (measured in load tests), request (vCPU, GiB), minimum pods
    ("checkout",        25, 0.50, 0.50, 6),
    ("waitingroom",    400, 0.25, 0.25, 3),
    ("gateway proxies", 300, 0.50, 0.50, 3),
]


def per_zone(pods):  # whole pods in every zone (zone spread with maxSkew 1, Ch. 14)
    return math.ceil(pods / ZONES)


def plan(survive_zone_loss):
    rows, cpu, mem = [], 0.0, 0.0
    for name, per_pod, rc, rm, minimum in SERVICES:
        needed = max(minimum, math.ceil(admit / per_pod))
        zone = per_zone(needed)
        if survive_zone_loss:          # two zones must carry the whole load on their own
            zone = math.ceil(needed / (ZONES - 1))
        pods = zone * ZONES
        rows.append((name, needed, pods))
        cpu, mem = cpu + pods * rc, mem + pods * rm
    room = (NODE["cpu"] - DAEMONS[0], NODE["mem"] - DAEMONS[1])
    nodes = max(math.ceil(cpu / (room[0] * 0.9)), math.ceil(mem / (room[1] * 0.9)))   # 90%: pods don't pack perfectly
    nodes += -nodes % ZONES
    return rows, nodes


print(f"Admission {admit} fans/s; the whole queue of {queue:,} is through in {queue / admit / 60:.1f} minutes at full rate.")
for survive in (False, True):
    rows, nodes = plan(survive)
    print(f"\n{'Survives losing a zone' if survive else 'All three zones up'}:")
    for name, needed, pods in rows:
        print(f"  {name:<16} needs {needed:>3} pods, runs {pods:>3} ({pods // ZONES} per zone)")
    print(f"  nodes: {nodes} x {NODE['type']} ({nodes // ZONES} per zone), ${nodes * NODE['price']:.2f} an hour")
    if not survive:
        lost = [(name, pods - pods // ZONES, needed) for name, needed, pods in rows]
        short = [f"{n} {left}/{need}" for n, left, need in lost if left < need]
        print("  after losing a zone: " + (", ".join(short) + " -> the waiting room must slow admission" if short else "enough"))
