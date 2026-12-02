# onsale.py · Chapter 15: a ten-minute on-sale against three ways of scaling checkout.
# Each pod serves 25 requests a second. Demand jumps from 50 to 900 a second at 10:00 and falls at 10:10.
# A model with round numbers, not a benchmark: compare the strategies, not the absolute values.
import math

POD_RPS, SLOTS_PER_NODE = 25, 8


def demand(t):                                   # t in seconds from 10:00
    return 900 if 0 <= t < 600 else 50


def run(name, signal, node_delay, prescale=0):
    ready = max(6, prescale)                     # pods serving
    starting = []                                # times at which pending pods become ready
    free_slots = 4 + max(0, prescale - 6)        # spare room on existing nodes (pre-scaling brought nodes too)
    nodes_coming = []                            # (time ready, slots)
    unserved, caught_up = 0, None
    for t in range(-60, 900):
        for when, slots in [n for n in nodes_coming if n[0] == t]:
            free_slots += slots
        nodes_coming = [n for n in nodes_coming if n[0] > t]
        ready += sum(1 for s in starting if s == t)
        starting = [s for s in starting if s > t]
        if t % 15 == 0:                          # the autoscaler's loop
            want = signal(t, ready)
            extra = want - ready - len(starting)
            while extra > 0 and free_slots > 0:  # pods that fit start in 20 s
                starting.append(t + 20); free_slots -= 1; extra -= 1
            if extra > 0:                        # the rest wait for new nodes
                waiting = extra - sum(s for _, s in nodes_coming)
                for _ in range(max(0, math.ceil(waiting / SLOTS_PER_NODE))):
                    nodes_coming.append((t + node_delay, SLOTS_PER_NODE))
        short = max(0, demand(t) - ready * POD_RPS)
        if t >= 0:
            unserved += short
            if caught_up is None and short == 0 and t < 600:
                caught_up = t
    print(f"{name:<44}{(caught_up if caught_up is not None else 600):>7} s{unserved:>12,}")


def hpa_on_cpu(t, ready):                        # CPU averaged over the last minute; it can't show more than 100%
    used = sum(min(demand(s), ready * POD_RPS) for s in range(t - 60, t)) / 60
    utilisation = used / (ready * POD_RPS)
    return min(ready * 2, math.ceil(ready * utilisation / 0.6))   # target 60%, at most doubling per step


def keda_on_queue(t, ready):                     # the waiting room's queue shows demand as it arrives
    return math.ceil(demand(t) / POD_RPS * 1.1)


print(f"{'strategy':<44}{'caught up':>9}{'unserved requests':>18}")
run("HPA on CPU, Cluster Autoscaler (nodes 180 s)", hpa_on_cpu, node_delay=180)
run("HPA on CPU, Karpenter (nodes 60 s)", hpa_on_cpu, node_delay=60)
run("KEDA on queue length, Karpenter", keda_on_queue, node_delay=60)
run("KEDA, Karpenter, pre-scaled to 40 at 09:30", keda_on_queue, node_delay=60, prescale=40)
