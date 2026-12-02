# admit.py · Chapter 19: check pod specs against Pod Security "restricted" (main points) and Stagedoor's own rules.
# Usage: python3 admit.py FILE.yaml   (any Pods, Deployments, StatefulSets, Jobs or CronJobs in the file)
import sys, yaml

REGISTRY = "111122223333.dkr.ecr.eu-west-1.amazonaws.com/"


def pod_spec(obj):
    spec = obj.get("spec", {})
    if obj["kind"] == "Pod":
        return spec
    if obj["kind"] == "CronJob":
        return spec["jobTemplate"]["spec"]["template"]["spec"]
    return spec["template"]["spec"]


def problems(obj):
    spec, found = pod_spec(obj), []
    pod_sc = spec.get("securityContext", {})
    if spec.get("hostNetwork") or spec.get("hostPID"):
        found.append("restricted: shares the node's network or processes")
    if any("hostPath" in v for v in spec.get("volumes", [])):
        found.append("restricted: mounts a directory from the node")
    for c in spec.get("initContainers", []) + spec.get("containers", []):
        sc, name = c.get("securityContext", {}), c["name"]
        if not (sc.get("runAsNonRoot") or pod_sc.get("runAsNonRoot")):
            found.append(f"restricted: {name} may run as root (runAsNonRoot not true)")
        if sc.get("privileged"):
            found.append(f"restricted: {name} is privileged")
        if sc.get("allowPrivilegeEscalation") is not False:
            found.append(f"restricted: {name} allows privilege escalation")
        if "ALL" not in sc.get("capabilities", {}).get("drop", []):
            found.append(f"restricted: {name} doesn't drop all capabilities")
        if (sc.get("seccompProfile") or pod_sc.get("seccompProfile") or {}).get("type") not in ("RuntimeDefault", "Localhost"):
            found.append(f"restricted: {name} has no seccomp profile")
        image = c["image"]
        if "@sha256:" not in image:
            found.append(f"stagedoor: {name} image not pinned by digest ({image.rsplit('/', 1)[-1]})")
        if not image.startswith(REGISTRY):
            found.append(f"stagedoor: {name} image not from Stagedoor's registry")
        if "memory" not in c.get("resources", {}).get("limits", {}):
            found.append(f"stagedoor: {name} has no memory limit")
    if "team" not in obj["metadata"].get("labels", {}):
        found.append("stagedoor: no team label")
    return found


WORKLOADS = {"Pod", "Deployment", "StatefulSet", "DaemonSet", "Job", "CronJob"}
for obj in yaml.safe_load_all(open(sys.argv[1])):
    if not obj or obj["kind"] not in WORKLOADS:
        continue                                          # Services, ConfigMaps and the rest have no pods
    found = problems(obj)
    print(f"{obj['kind']} {obj['metadata']['name']}: {'admitted' if not found else 'rejected'}")
    for p in found:
        print(f"    {p}")
