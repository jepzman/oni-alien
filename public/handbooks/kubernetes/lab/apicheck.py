# apicheck.py · Chapter 23: find manifests that use API versions removed by a Kubernetes version, before you upgrade.
# Usage: python3 apicheck.py TARGET FILE.yaml [FILE.yaml ...]     e.g.  python3 apicheck.py 1.25 old-chart.yaml
# Render charts first (helm template ...) so this sees what the cluster would see. The table holds real removals
# from the Kubernetes deprecation guide; add new ones from each release's notes before you use it for an upgrade.
import sys, yaml

REMOVED = {  # (apiVersion, kind): (removed in, use instead)
    ("extensions/v1beta1", "Deployment"): ("1.16", "apps/v1"),
    ("apps/v1beta2", "Deployment"): ("1.16", "apps/v1"),
    ("extensions/v1beta1", "DaemonSet"): ("1.16", "apps/v1"),
    ("extensions/v1beta1", "Ingress"): ("1.22", "networking.k8s.io/v1"),
    ("networking.k8s.io/v1beta1", "Ingress"): ("1.22", "networking.k8s.io/v1"),
    ("apiextensions.k8s.io/v1beta1", "CustomResourceDefinition"): ("1.22", "apiextensions.k8s.io/v1"),
    ("admissionregistration.k8s.io/v1beta1", "ValidatingWebhookConfiguration"): ("1.22", "admissionregistration.k8s.io/v1"),
    ("admissionregistration.k8s.io/v1beta1", "MutatingWebhookConfiguration"): ("1.22", "admissionregistration.k8s.io/v1"),
    ("rbac.authorization.k8s.io/v1beta1", "ClusterRole"): ("1.22", "rbac.authorization.k8s.io/v1"),
    ("rbac.authorization.k8s.io/v1beta1", "ClusterRoleBinding"): ("1.22", "rbac.authorization.k8s.io/v1"),
    ("batch/v1beta1", "CronJob"): ("1.25", "batch/v1"),
    ("policy/v1beta1", "PodDisruptionBudget"): ("1.25", "policy/v1"),
    ("policy/v1beta1", "PodSecurityPolicy"): ("1.25", "nothing: Pod Security Admission or a policy engine (Ch. 19)"),
    ("autoscaling/v2beta1", "HorizontalPodAutoscaler"): ("1.25", "autoscaling/v2"),
    ("discovery.k8s.io/v1beta1", "EndpointSlice"): ("1.25", "discovery.k8s.io/v1"),
    ("autoscaling/v2beta2", "HorizontalPodAutoscaler"): ("1.26", "autoscaling/v2"),
    ("storage.k8s.io/v1beta1", "CSIStorageCapacity"): ("1.27", "storage.k8s.io/v1"),
    ("flowcontrol.apiserver.k8s.io/v1beta2", "FlowSchema"): ("1.29", "flowcontrol.apiserver.k8s.io/v1"),
    ("flowcontrol.apiserver.k8s.io/v1beta3", "FlowSchema"): ("1.32", "flowcontrol.apiserver.k8s.io/v1"),
}


def minor(version):
    return int(version.split(".")[1])


target, files = sys.argv[1], sys.argv[2:]
blocked = 0
for path in files:
    for doc in yaml.safe_load_all(open(path)):
        if not doc:
            continue
        key = (doc.get("apiVersion"), doc.get("kind"))
        name = f"{doc['kind']}/{doc['metadata']['name']}"
        if key not in REMOVED:
            print(f"ok       {name:<42} {key[0]}")
            continue
        removed_in, instead = REMOVED[key]
        if minor(removed_in) <= minor(target):
            blocked += 1
            print(f"REMOVED  {name:<42} {key[0]} is gone in {removed_in}: use {instead}")
        elif minor(removed_in) - minor(target) <= 2:
            print(f"soon     {name:<42} {key[0]} is removed in {removed_in}: plan the move to {instead}")
        else:
            print(f"ok       {name:<42} {key[0]} (removed in {removed_in}, later)")
print(f"\n{blocked} object(s) would fail to apply on {target}." if blocked else f"\nNothing removed by {target}.")
sys.exit(1 if blocked else 0)
