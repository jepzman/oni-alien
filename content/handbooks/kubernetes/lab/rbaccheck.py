# rbaccheck.py · Chapter 17: who may do what, from Roles and bindings, like `kubectl auth can-i` for many people at once.
# RBAC only adds permissions: a request is allowed if any binding of the person (or their group) allows it.
RULES = {   # role: list of (verbs, resources); "*" means all
    "view": [({"get", "list", "watch"}, {"pods", "pods/log", "services", "deployments", "configmaps", "events"})],
    "team-developer": [({"get", "list", "watch", "create", "update", "patch", "delete"},
                        {"pods", "services", "deployments", "configmaps", "jobs", "httproutes"}),
                       ({"get"}, {"pods/log"}), ({"create"}, {"pods/exec"})],
    "cluster-admin": [({"*"}, {"*"})],
}
BINDINGS = [   # (subject, role, namespace or "*" for a ClusterRoleBinding)
    ("group:everyone", "view", "*"),
    ("group:fans-team", "team-developer", "fans"),
    ("group:platform", "cluster-admin", "*"),
    ("user:diogo", "cluster-admin", "*"),          # left over from the EKS trial in March
]
MEMBERS = {"diogo": ["group:everyone", "group:fans-team"], "tiago": ["group:everyone", "group:platform"],
           "auditor": ["group:everyone"]}


def can(person, verb, resource, ns, bindings):
    subjects = {f"user:{person}", *MEMBERS[person]}
    for subject, role, where in bindings:
        if subject in subjects and where in ("*", ns):
            if any(("*" in verbs or verb in verbs) and ("*" in res or resource in res) for verbs, res in RULES[role]):
                return True
    return False


QUESTIONS = [("get", "secrets", "checkout"), ("create", "pods", "gateway"), ("create", "pods", "fans"),
             ("get", "secrets", "fans"), ("create", "pods/exec", "door"), ("delete", "namespaces", "*")]


def table(title, bindings):
    print(title)
    print(f"  {'question':<34}" + "".join(f"{p:>10}" for p in MEMBERS))
    for verb, res, ns in QUESTIONS:
        row = []
        for person in MEMBERS:
            if can(person, verb, res, ns, bindings):
                row.append("yes")
            elif res == "secrets" and can(person, "create", "pods", ns, bindings):
                row.append("via pod")        # can't read it, but can mount it in a pod they create
            else:
                row.append("-")
        print(f"  {verb + ' ' + res + ' in ' + ns:<34}" + "".join(f"{r:>10}" for r in row))


table("with the trial's leftover binding:", BINDINGS)
print()
table("after removing user:diogo's cluster-admin:", [b for b in BINDINGS if b[0] != "user:diogo"])
