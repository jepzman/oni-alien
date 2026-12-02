# podcheck.py · Chapter 22: triage pods the way the chapter's method does, from `kubectl get pods -o json`.
# Usage: kubectl get pods -o json | python3 podcheck.py      or      python3 podcheck.py pods.json
import json, sys


def diagnose(pod):
    status, meta = pod.get("status", {}), pod["metadata"]
    if meta.get("deletionTimestamp"):
        return "stuck terminating", "kubectl get pod -o yaml: finalizers; is its node reachable?", "Ch. 3, 16"
    conditions = {c["type"]: c for c in status.get("conditions", [])}
    scheduled = conditions.get("PodScheduled", {})
    if scheduled.get("status") == "False":
        return "not scheduled", scheduled.get("message", "")[:70], "Ch. 13, 14"
    for c in status.get("initContainerStatuses", []) + status.get("containerStatuses", []):
        waiting = c.get("state", {}).get("waiting", {})
        last = c.get("lastState", {}).get("terminated", {})
        reason = waiting.get("reason", "")
        if reason in ("ImagePullBackOff", "ErrImagePull"):
            return "image can't be pulled", f"{c['image']}: name, tag or registry permission", "Ch. 2"
        if reason == "CreateContainerConfigError":
            return "configuration missing", waiting.get("message", "")[:70], "Ch. 6"
        if reason == "CrashLoopBackOff" and last.get("reason") == "OOMKilled":
            return "killed for memory", f"{c['name']}: exit 137, memory limit too low", "Ch. 13"
        if reason == "CrashLoopBackOff":
            return "keeps crashing", f"{c['name']}: exit {last.get('exitCode')}, read kubectl logs --previous", "Ch. 4"
    if status.get("phase") == "Running" and conditions.get("Ready", {}).get("status") == "False":
        return "running, not ready", "readiness probe failing: kubectl describe pod (events)", "Ch. 4, 9"
    return "healthy", "", ""


pods = json.load(open(sys.argv[1]) if len(sys.argv) > 1 else sys.stdin)["items"]
for pod in pods:
    verdict, next_step, chapters = diagnose(pod)
    print(f"{pod['metadata']['name']:<30} {verdict:<24} {chapters}".rstrip())
    if next_step:
        print(f"{'':<30} -> {next_step}")
