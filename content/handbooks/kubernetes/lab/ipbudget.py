# ipbudget.py · Chapter 11: how many VPC addresses EKS's VPC CNI takes per node, and when a subnet runs out
# A simplified model of the CNI's allocation; real numbers vary a little, the shape doesn't.
import math

# instance type: (network interfaces, IPv4 addresses per interface), from EC2's published limits
LIMITS = {"t3.medium": (3, 6), "m5.large": (3, 10), "m5.xlarge": (4, 15)}


def max_pods(itype, prefix=False):
    enis, ips = LIMITS[itype]
    if prefix:                                   # each spare address slot holds a /28 prefix: 16 pod addresses
        return min(110, enis * (ips - 1) * 16 + 2)   # EKS's recommended cap for smaller instances
    return enis * (ips - 1) + 2                  # +2: pods on the host network (aws-node, kube-proxy)


def ips_per_node(itype, pods, mode):
    """Addresses taken from the subnet by one node running `pods` pods (not counting host-network pods)."""
    enis, ips = LIMITS[itype]
    if mode == "warm ENI (default)":             # WARM_ENI_TARGET=1: one whole spare interface, always
        attached = min(enis, max(1, math.ceil(pods / (ips - 1))) + 1)
        return attached * ips
    if mode == "WARM_IP_TARGET=2":               # only two spare addresses (more EC2 API calls)
        need = pods + 2
        attached = min(enis, math.ceil(need / (ips - 1)))
        return attached + need                   # one primary address per interface, plus pod addresses
    if mode == "prefix delegation":              # /28 prefixes; WARM_PREFIX_TARGET=1
        prefixes = math.ceil(pods / 16) + 1
        return 1 + prefixes * 16                 # the node's own address plus whole prefixes


SUBNET_USABLE = 251                              # a /24 minus the 5 addresses AWS reserves
OTHER_USERS = 40                                 # load balancers, VPC endpoints, the database's interfaces
print(f"one /24 subnet per zone: {SUBNET_USABLE} usable, {OTHER_USERS} used by other things, "
      f"{SUBNET_USABLE - OTHER_USERS} left for nodes and pods\n")
itype = "m5.large"
print(f"{itype}: max pods {max_pods(itype)} normally, {max_pods(itype, prefix=True)} with prefix delegation")
for pods in (10, 25):
    print(f"\n{pods} pods per node")
    print(f"{'mode':<22}{'IPs per node':>13}{'nodes per zone before the subnet is full':>42}")
    for mode in ["warm ENI (default)", "WARM_IP_TARGET=2", "prefix delegation"]:
        per_node = ips_per_node(itype, pods, mode)
        print(f"{mode:<22}{per_node:>13}{(SUBNET_USABLE - OTHER_USERS) // per_node:>42}")
pods = 25

pod_subnet = 8187                                # a /19 from 100.64.0.0/16, minus AWS's 5
print(f"\ncustom networking: pods in a /19 from 100.64.0.0/16 ({pod_subnet} usable per zone), "
      f"nodes stay in the /24")
print(f"  {itype} nodes per zone before the pod subnet is full (warm ENI): "
      f"{pod_subnet // ips_per_node(itype, pods, 'warm ENI (default)')}")
