# newservice.py · Chapter 21: the golden path's template. Answer four questions, get a service the platform accepts.
# Usage: python3 newservice.py NAME TEAM HOST [--critical]   writes NAME/base and NAME/overlays/{staging,production}
import pathlib, sys

name, team, host = sys.argv[1:4]
critical = "--critical" in sys.argv
priority = "stagedoor-critical" if critical else "stagedoor-default"
replicas = {"staging": 2, "production": 6 if critical else 3}
REGISTRY = "111122223333.dkr.ecr.eu-west-1.amazonaws.com"

FILES = {
    "base/kustomization.yaml": f"""\
apiVersion: kustomize.config.k8s.io/v1beta1
kind: Kustomization
labels:                       # on every object and pod template, but not in selectors: Kustomize would
  - pairs: {{app: {name}, team: {team}}}    # also rewrite the NetworkPolicy's "from" selector (Chapter 21)
    includeSelectors: false
    includeTemplates: true
resources: [deployment.yaml, service.yaml, pdb.yaml, route.yaml, netpol.yaml]
""",
    "base/deployment.yaml": f"""\
apiVersion: apps/v1
kind: Deployment
metadata: {{name: {name}}}
spec:
  selector: {{matchLabels: {{app: {name}}}}}
  strategy: {{rollingUpdate: {{maxSurge: 25%, maxUnavailable: 0}}}}       # Chapter 5
  minReadySeconds: 10
  progressDeadlineSeconds: 120
  template:
    spec:
      priorityClassName: {priority}                                     # Chapter 14
      topologySpreadConstraints:
        - {{maxSkew: 1, topologyKey: topology.kubernetes.io/zone, whenUnsatisfiable: DoNotSchedule,
           nodeTaintsPolicy: Honor, labelSelector: {{matchLabels: {{app: {name}}}}}, matchLabelKeys: [pod-template-hash]}}
        - {{maxSkew: 1, topologyKey: kubernetes.io/hostname, whenUnsatisfiable: ScheduleAnyway,
           labelSelector: {{matchLabels: {{app: {name}}}}}, matchLabelKeys: [pod-template-hash]}}
      securityContext: {{runAsNonRoot: true, seccompProfile: {{type: RuntimeDefault}}}}     # Chapter 19
      containers:
        - name: {name}
          image: {name}
          ports: [{{name: http, containerPort: 8080}}]
          securityContext: {{allowPrivilegeEscalation: false, readOnlyRootFilesystem: true, capabilities: {{drop: [ALL]}}}}
          resources: {{requests: {{cpu: 100m, memory: 256Mi}}, limits: {{memory: 256Mi}}}}   # Chapter 13: measure, then edit
          startupProbe: {{httpGet: {{path: /livez, port: http}}, periodSeconds: 5, failureThreshold: 24}}   # Chapter 4
          livenessProbe: {{httpGet: {{path: /livez, port: http}}, periodSeconds: 10, timeoutSeconds: 3}}
          readinessProbe: {{httpGet: {{path: /readyz, port: http}}, periodSeconds: 5, timeoutSeconds: 3, failureThreshold: 2}}
          lifecycle: {{preStop: {{sleep: {{seconds: 5}}}}}}
""",
    "base/service.yaml": f"""\
apiVersion: v1
kind: Service
metadata: {{name: {name}}}
spec:
  selector: {{app: {name}}}
  ports: [{{port: 80, targetPort: http}}]
""",
    "base/pdb.yaml": f"""\
apiVersion: policy/v1
kind: PodDisruptionBudget
metadata: {{name: {name}}}
spec:
  maxUnavailable: 1                                                     # Chapter 16
  selector: {{matchLabels: {{app: {name}}}}}
  unhealthyPodEvictionPolicy: AlwaysAllow
""",
    "base/route.yaml": f"""\
apiVersion: gateway.networking.k8s.io/v1
kind: HTTPRoute
metadata: {{name: {name}}}
spec:
  parentRefs: [{{name: web, namespace: gateway}}]                        # Chapter 10
  hostnames: ["{host}"]
  rules:
    - backendRefs: [{{name: {name}, port: 80}}]
""",
    "base/netpol.yaml": f"""\
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata: {{name: {name}-from-gateway}}
spec:
  podSelector: {{matchLabels: {{app: {name}}}}}                           # Chapter 12: one item, AND
  policyTypes: [Ingress]
  ingress:
    - from:
        - namespaceSelector: {{matchLabels: {{kubernetes.io/metadata.name: envoy-gateway-system}}}}   # where the proxies run
          podSelector: {{matchLabels: {{app.kubernetes.io/name: envoy}}}}
      ports: [{{port: 8080}}]
""",
}
for env, count in replicas.items():
    if critical:   # autoscaled: KEDA owns the replica count, so Git mustn't set it (Chapters 15 and 20)
        scaling = "resources: [../../base, scaledobject.yaml]"
        FILES[f"overlays/{env}/scaledobject.yaml"] = f"""\
apiVersion: keda.sh/v1alpha1
kind: ScaledObject
metadata: {{name: {name}}}
spec:
  scaleTargetRef: {{name: {name}}}
  minReplicaCount: {count}
  maxReplicaCount: 60
  triggers:                     # a starting point: add the calendar and queue triggers of Chapter 15
    - {{type: cpu, metricType: Utilization, metadata: {{value: "60"}}}}
"""
    else:
        scaling = f"resources: [../../base]\nreplicas: [{{name: {name}, count: {count}}}]"
    FILES[f"overlays/{env}/kustomization.yaml"] = f"""\
apiVersion: kustomize.config.k8s.io/v1beta1
kind: Kustomization
namespace: {team}
{scaling}
images:
  - {{name: {name}, newName: {REGISTRY}/{name}, digest: sha256:{'0' * 64}}}   # the pipeline writes real digests
"""

for path, text in FILES.items():
    target = pathlib.Path(name) / path
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(text)
print(f"{name}: {len(FILES)} files for team {team}, {priority}, "
      f"{replicas['staging']} pods in staging and {replicas['production']} in production"
      + (", autoscaled by KEDA from those minimums" if critical else ""))
