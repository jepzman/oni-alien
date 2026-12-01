# Handoff: Handbook 4 · Kubernetes in Practice. Outline for owner review

Status as of **2026-12-01**: **outline drafted; no chapters written.** The book is registered and on the shelf as
"coming soon · 25 chapters planned", with a "next up" badge on Chapter 1. Nothing in §3 is canon until the owner
approves it; it then moves into `docs/stagedoor-casebook.md` §5.

Read first: `docs/HANDOFF-handbooks.md` §1–2 (what a handbook is, voice, building blocks, look),
`docs/HANDOFF-handbooks-next.md` §0 (mechanics) and §4 (where this outline came from),
`docs/HANDOFF-handbook-3-linux.md` (how the last book was written and checked) and **`docs/stagedoor-casebook.md`**.

## 1. Questions for the owner

| # | Question | Proposed |
| --- | --- | --- |
| 1 | GitOps tool in ch. 20: **Argo CD** or Flux? | **Argo CD** (its UI helps teaching; Flux in a side note) |
| 2 | Node autoscaling in ch. 15: **Karpenter** or Cluster Autoscaler? | **Karpenter** (EKS's direction; Cluster Autoscaler compared, since it's what AKS and GKE build on) |
| 3 | Length: **25 chapters** as outlined, or trim to ~21 like Handbook 3 (e.g. merge 8 into 6, 21 into 20, 24 into 23)? | **25** (the platform part, V, is what sets this book apart) |
| 4 | Policy engine in ch. 19: **Kyverno**, or the built-in **ValidatingAdmissionPolicy** (CEL) as the main tool? | **Kyverno** main, ValidatingAdmissionPolicy as a section (it needs no install, so readers should know it) |
| 5 | The story in §3 (dates, episodes, the payment service staying on ECS Fargate) | approve or change |
| 6 | Writing approved? Start with Part I (ch. 1–3) like Handbook 3? | yes, Part I first |

## 2. Where things are

| What | Where |
| --- | --- |
| Outline | `content/handbooks/kubernetes/book.py` (key `kubernetes`, no. 4, `next=1`) |
| Chapters | `content/handbooks/kubernetes/<nn>-<slug>.html` (none yet); appendices A–C `appendix-a-cheat-sheet.html`, `appendix-b-providers.html`, `appendix-c-lab-setup.html`; D and E generated |
| Build | `kubernetes` added to `BOOKS` in `scripts/build_handbooks.py`; `python3 scripts/build_notes.py` |
| Cover | `.book--hb4` in `public/assets/bujo.css` (pine `#1F3D2E`, green band `#5CC98A`) |
| PDFs | none until a chapter exists; then add `handbooks/kubernetes` to `rebuild` in `pdf-build.json` |
| Story | proposed in §3 below; `docs/stagedoor-casebook.md` §5 once approved |

## 3. The story (proposal): Stagedoor in 2028

**Where Stagedoor is at the start** (must match Handbook 5 when that's written; whichever is written first sets it):
since 2027 on AWS in **eu-west-1** (Ireland), three zones, built with Terraform; Spain live since 2027; about
**25 services** on **ECS** (Fargate for most, EC2 capacity for the batch jobs); data on RDS for PostgreSQL (Handbook 6).
Four product teams plus a small platform group:

| Team | Owns | Lead |
| --- | --- | --- |
| Checkout | ticketing, seat holds, the waiting room | Sasha Petrova |
| Fans | web, app API, accounts, notifications | (new character, to name) |
| Venues | venue tools, posters, payouts, reports | (new character, to name) |
| Door | `scan.stagedoor.example`, the door app's API | (new character, to name) |
| Platform | AWS, Terraform, the cluster | Rafaela Costa (lead), Tiago Neves joins in March 2028 |

Pronouns of any new character are decided when they're named and recorded in the casebook, never inferred.

**Pain points in January 2028**: 25 copies of nearly the same task definition and pipeline, each drifting; ECS
service autoscaling on CPU reacts after a ten-minute on-sale has already peaked; the payouts and reports jobs
compete with on-sale capacity; no shared way to give a service its permissions, secrets or dashboards.

**Constraint carried over from Handbook 3, ch. 19**: the payment service must not share a kernel with other
services. Proposed: it **stays on ECS Fargate** through this book (ch. 1 records it in the ADR; ch. 14 and 19
explain why taints and policies alone wouldn't satisfy the rule).

| Ch. | When (2028) | Episode |
| --- | --- | --- |
| 1 | Tue 11 Jan | the decision record: Rafaela for EKS, Sasha for staying on ECS; decision: EKS, staging first, ticketing last, payments stay on Fargate; review the decision after Maré |
| 2 | Feb | the posters service image: 1.2 GB, root, shell-form `CMD`; down to under 150 MB, non-root, pinned by digest |
| 3 | Mon 6 Mar | Tiago joins the platform group; his first kind cluster; the staging EKS cluster built with Terraform |
| 4 | Mar | staging load test: a liveness probe that checks the database restarts every checkout pod when RDS slows; probes split |
| 5 | Apr | first production service (posters) on EKS; a bad rollout with `maxUnavailable: 50%`, then `rollout undo` |
| 6 | Apr | a Secret committed to Git (base64) found in review; External Secrets + Secrets Manager |
| 7 | Tue 4 Apr | payouts as a CronJob: a missed 03:00 run plus `concurrencyPolicy: Allow` nearly pays venues twice; `Forbid`, `timeZone: Europe/Lisbon`, an idempotency key |
| 8 | May | why the database stays on RDS; the one StatefulSet (a search index) |
| 9 | May | the events service: a Service with no endpoints because of a label typo (`app: event` vs `events`) |
| 10 | May | the AWS Load Balancer Controller, then the Gateway API; the waiting room in front of on-sales |
| 11 | Fri 12 May | staging load test: pods stuck in `ContainerCreating`, subnets out of addresses; prefix delegation, then a `100.64.0.0/10` secondary range |
| 12 | Jun | default deny per namespace; the scan API reachable from everywhere until then |
| 13 | Fri 9 Jun | checkout CPU-throttled at a 250m limit during an on-sale; payouts OOMKilled; requests from measurements |
| 14 | Jun | all six checkout pods found in one zone; topology spread |
| 15 | Fri 14 Jul | HPA on CPU too late again; KEDA on the waiting-room queue length, pre-scaling 30 minutes before a known on-sale, Karpenter |
| 16 | Sep | a node upgrade drains every checkout pod at once; PodDisruptionBudgets; disruption freeze around on-sales |
| 17 | Sep | a namespace and quota per team; a developer's `cluster-admin` from the trial removed |
| 18 | Sep | the last access keys in pods replaced by EKS Pod Identity |
| 19 | Sep | Kyverno in audit for two weeks, then enforce: no `:latest`, non-root, signed images only |
| 20 | Sep | Helm for third-party charts, Kustomize for Stagedoor's services, Argo CD syncs from Git |
| 21 | Tue 12 Sep | the golden path: a new service in 15 minutes; the last ECS services move (not payments) |
| 22 | Oct | Tiago's on-call: a pod in `CrashLoopBackOff` after a config change; the method |
| 23 | Oct | an EKS version upgrade with a deprecated API in one Helm chart |
| 24 | Oct | the first cluster bill per team; Spot and Graviton for batch |
| 25 | Fri 13 Oct | **Maré Festival** (fictional) on-sale: readiness review, a zone-outage tabletop the week before, 200,000 fans in the queue in ten minutes |

Dates are proposals; weekdays checked with Python. Fill in exact times when writing each chapter, as Handbook 3 did.
Open: the casebook's arc table says Handbook 6's RDS move is 2027–2028; this book assumes RDS is in place by January 2028.

## 4. Labs

Every lab runs on **kind** (free) unless marked EKS. Versions are pinned when writing starts (Kubernetes, kind,
kubectl, helm, Argo CD, Kyverno, KEDA, Karpenter) and stated in Appendix C.

| Ch. | Lab | Where |
| --- | --- | --- |
| 2 | slim an image; signals with and without `tini`; scan it | Docker |
| 3 | a three-node kind cluster from a config file; watch a controller fix a deleted pod | kind |
| 4 | break a probe and watch restarts; a startup probe for a slow start | kind |
| 5 | a bad rollout and `rollout undo`; dropped requests without `preStop` | kind |
| 6 | ConfigMap as env vs file; a rollout on config change | kind |
| 7 | CronJob with `concurrencyPolicy` and a deliberately slow job | kind |
| 8 | a StatefulSet with per-pod storage; delete a pod and see its volume follow | kind |
| 9 | a Service with no endpoints from a label typo; DNS from inside a pod | kind |
| 10 | ingress-nginx or a Gateway API implementation on kind; weighted routes | kind |
| 11 | an IP-address budget simulator for VPC CNI (Python); optional prefix delegation on EKS | Python, EKS |
| 12 | default deny, then allow, with Calico on kind | kind |
| 13 | OOMKilled from a too-small limit; CPU throttling seen in `cpu.stat` | kind |
| 14 | a scheduler scoring simulator (Python); topology spread across fake zones | Python, kind |
| 15 | HPA with a load generator; KEDA on a queue | kind |
| 16 | drain a node with and without a PDB | kind |
| 17 | an `auth can-i` matrix for three roles | kind |
| 18 | Pod Identity: a pod reads one S3 object and is denied another | EKS |
| 19 | Kyverno rejecting `:latest`; an exception | kind |
| 20 | a Helm chart and a Kustomize overlay synced by Argo CD | kind |
| 22 | five broken pods to diagnose | kind |
| 23 | find deprecated APIs before an upgrade; upgrade a kind cluster | kind |
| 24 | a cost-per-namespace estimate from requests (Python) | Python |

**Before writing**: install kind, kubectl and helm in the session (GitHub releases, `dl.k8s.io`) and check the Docker
daemon runs here; `docs/HANDOFF-handbooks-next.md` §0 says the daemon wasn't checked. If kind can't run in this
environment, say so in the handoff and never present an unrun lab as tested (the rule from Handbooks 1–3).

## 5. Links to the rest of the shelf

Cite, don't repeat: Handbook 3 ch. 19 (containers are Linux) for ch. 2–3; Handbook 1 ch. 19 (containers and
Kubernetes networking) for ch. 9–12; Handbook 2 ch. 16 (Kubernetes and workload identity) for ch. 17–18; the Cloud &
DevOps notebook (blue-green, canary, autoscaling, GitOps) for ch. 5, 15 and 20.

## 6. Next steps

1. Owner answers §1.
2. Move the approved story into `docs/stagedoor-casebook.md` §5 (and name the three new team leads).
3. Install and check the lab tools (§4).
4. Write Part I (ch. 1–3), run the checks in `docs/HANDOFF-handbooks-next.md` §0, move `next` to 4.
