# Handoff: Handbook 4 · Kubernetes in Practice

Status as of **2026-12-01**: **outline drafted; no chapters written.** The book is registered and on the shelf as
"coming soon · 25 chapters planned", with a "next up" badge on Chapter 1. Outline, story (§3) and a two-track lab
plan (kind and EKS, §4) approved 2026-12-01; the story moves into `docs/stagedoor-casebook.md` §5 when Part I is written.

Read first: `docs/HANDOFF-handbooks.md` §1–2 (what a handbook is, voice, building blocks, look),
`docs/HANDOFF-handbooks-next.md` §0 (mechanics) and §4 (where this outline came from),
`docs/HANDOFF-handbook-3-linux.md` (how the last book was written and checked) and **`docs/stagedoor-casebook.md`**.

## 1. Owner decisions

**2026-12-01: the owner approved the recommendations below** ("your recommendation looks good"): Argo CD, Karpenter,
25 chapters, Kyverno with ValidatingAdmissionPolicy as a section, the 2028 story in §3 and Part I first. The same day
the owner asked for an **EKS version of every lab**, with its cost: §4.1. Still open: names (and pronouns) for the
three new team leads; whether the EKS track's total of about $4 is acceptable (the series' rule so far is labs under
about $1, which each EKS sitting meets but the whole track doesn't).

| # | Question | Decided |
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

Every lab has **two tracks**: **kind** on a laptop (free, the default) and **EKS** (§4.1, about $4 for the whole
book). The kind track teaches every idea; the EKS track adds what only a real cloud shows: real zones, real load
balancers, VPC addresses, IAM, EBS volumes, node groups and a real control-plane upgrade. In each chapter's lab box
the EKS steps are a clearly marked variant ("On EKS"), not a separate lab, so the two never drift apart. Versions
are pinned when writing starts (Kubernetes, kind, kubectl, helm, eksctl, Argo CD, Kyverno, KEDA, Karpenter, the AWS
Load Balancer Controller) and stated in Appendix C.

| Ch. | kind track (free) | EKS track (what changes) |
| --- | --- | --- |
| 2 | slim an image; signals with and without `tini`; scan it | push to **ECR**, scan on push, pull by digest |
| 3 | a three-node kind cluster from a config file; watch a controller fix a deleted pod | `eksctl create cluster -f lab-cluster.yaml`; look for the control plane and find it isn't in the cluster |
| 4 | break a probe and watch restarts; a startup probe for a slow start | same, on managed nodes |
| 5 | a bad rollout and `rollout undo`; dropped requests without `preStop` | behind an **ALB**: see requests dropped until `preStop` matches the target group's deregistration delay |
| 6 | ConfigMap as env vs file; a rollout on config change | **External Secrets** syncing from **Secrets Manager** (deleted at once, no recovery window) |
| 7 | CronJob with `concurrencyPolicy` and a deliberately slow job | same, with the job pinned to a **Spot** node group |
| 8 | a StatefulSet with per-pod storage; delete a pod and see its volume follow | **EBS CSI** gp3 volumes: a pod can only return to its volume's zone; cordon that zone and watch it stay Pending |
| 9 | a Service with no endpoints from a label typo; DNS from inside a pod | a `LoadBalancer` Service becomes an **NLB** |
| 10 | ingress-nginx or a Gateway API implementation on kind; weighted routes | **AWS Load Balancer Controller**: Ingress → ALB, then Gateway API; weighted routes |
| 11 | an IP-address budget simulator for VPC CNI (Python) | **VPC CNI**: scale to 40 pods on t3.medium (17-pod limit) → Pending; turn on **prefix delegation** → they start |
| 12 | default deny, then allow, with Calico on kind | the **VPC CNI's own network policy** enforcement, no Calico |
| 13 | OOMKilled from a too-small limit; CPU throttling seen in `cpu.stat` | same |
| 14 | a scheduler scoring simulator (Python); topology spread across fake zones | topology spread across **three real zones** |
| 15 | HPA with a load generator; KEDA on a queue | KEDA on an **SQS** queue; **Karpenter** adds Spot nodes, then consolidates them away |
| 16 | drain a node with and without a PDB | roll a **managed node group** with and without a PDB |
| 17 | an `auth can-i` matrix for three roles | **access entries**: an IAM role mapped to a team's group |
| 18 | (simulated with service-account tokens) | **Pod Identity**: a pod reads one S3 object and is denied another |
| 19 | Kyverno rejecting `:latest`; an exception | verify a **signed image in ECR** |
| 20 | a Helm chart and a Kustomize overlay synced by Argo CD | same, Argo CD on EKS |
| 22 | five broken pods to diagnose | same, plus **control-plane logs** in CloudWatch for one hour |
| 23 | find deprecated APIs before an upgrade; upgrade a kind cluster | a **real EKS upgrade**: control plane one minor version, add-ons, then the node group |
| 24 | a cost-per-namespace estimate from requests (Python) | **OpenCost** with AWS prices on the lab cluster |
| 25 | (design exercise) | zone-outage tabletop: **ARC zonal shift** or cordon one zone, and watch checkout survive |

### 4.1 The EKS track: setup, cost and clean-up

**Design choices that keep it cheap** (all in Appendix C):

- **One cluster per sitting**, created at the start and deleted at the end. Never left running between sittings.
- **No NAT gateway.** eksctl creates one by default (about $0.048/hour plus $0.048/GB in Ireland, $35 a month if
  forgotten); the lab cluster puts its nodes in public subnets with a locked-down security group instead.
- **Two t3.medium on-demand nodes**, 20 GB gp3 disks; Spot only where a lab needs it (ch. 7, 15).
- Control-plane logging off except in ch. 22; no Container Insights; no extended-support Kubernetes version
  (extended support is $0.60/hour instead of $0.10).
- **A budget alert** (AWS Budgets, free) at $5 before the first sitting, and the `leftovers.sh` check after every one.

Draft cluster file (not yet run; versions pinned when writing starts):

```yaml
apiVersion: eksctl.io/v1alpha5
kind: ClusterConfig
metadata:
  name: hb4-lab
  region: eu-west-1
  version: "1.xx"            # a version in standard support, pinned at writing time
  tags: {project: hb4-lab}
availabilityZones: [eu-west-1a, eu-west-1b, eu-west-1c]
vpc:
  nat: {gateway: Disable}
  publicAccessCIDRs: ["<your-ip>/32"]
addons:
  - name: vpc-cni
  - name: coredns
  - name: kube-proxy
  - name: eks-pod-identity-agent
managedNodeGroups:
  - name: lab
    instanceType: t3.medium
    desiredCapacity: 2
    minSize: 0
    maxSize: 3
    volumeSize: 20
    volumeType: gp3
    privateNetworking: false
```

**Cost** (eu-west-1 on-demand prices at the time of writing; check the pricing pages before running):

| Item | Price | Per hour in the lab |
| --- | --- | --- |
| EKS control plane (standard support) | $0.10/hour | $0.100 |
| 2 × t3.medium | $0.0456/hour each | $0.091 |
| 2 public IPv4 addresses (nodes) | $0.005/hour each | $0.010 |
| 2 × 20 GB gp3 | ~$0.088/GB-month | $0.005 |
| **Base cluster** | | **≈ $0.21/hour** |
| + an ALB or NLB (ch. 5, 9, 10) | ~$0.025/hour + LCUs + IPv4 | ≈ $0.05/hour while it exists |
| + Karpenter's Spot nodes (ch. 15) | ~$0.02/hour each | a few cents |
| ECR, Secrets Manager, SQS, S3, CloudWatch | tiny amounts, deleted at the end | < $0.10 for the book |

Creating a cluster takes about 15–20 minutes and deleting it about 10, and both are billed, so labs are grouped into
**five sittings**, one per part:

| Sitting | Chapters | Time incl. create/delete | Cost |
| --- | --- | --- | --- |
| 1 | Parts I–II (2–8) | ~3 h | ~$0.65 |
| 2 | Part III (9–12) | ~2.5 h | ~$0.60 |
| 3 | Part IV (13–16) | ~3 h | ~$0.75 |
| 4 | Part V (17–20) | ~3 h | ~$0.65 |
| 5 | Part VI (22–25), incl. the upgrade | ~3.5 h | ~$0.80 |
| **Whole book** | | **~15 h** | **≈ $3.50, say $4–5 with slack** |

Doing one chapter at a time instead costs about $0.15 more per sitting for the create/delete time, so roughly
$6–8 in total. **The real risk is forgetting**: a lab cluster left running costs about **$5 a day, $150 a month**
(plus $35 a month if the NAT gateway wasn't disabled). New AWS accounts' sign-up credits usually cover the whole
track, but say "check your account" rather than promise it.

**Clean-up, in this order** (eksctl doesn't delete what Kubernetes controllers created in AWS):

1. Delete Ingresses, Gateways and `LoadBalancer` Services → their ALBs/NLBs go.
2. Delete PersistentVolumeClaims → their EBS volumes go (check the reclaim policy).
3. Delete Karpenter's NodePools → its instances terminate (eksctl doesn't know about them).
4. `eksctl delete cluster -f lab-cluster.yaml --wait`.
5. Delete the ECR repository, the Secrets Manager secret (`--force-delete-without-recovery`), the SQS queue, the S3
   bucket and the log group.
6. Run `leftovers.sh`: lists anything tagged `project=hb4-lab` or named `hb4-lab` (instances, load balancers,
   `available` EBS volumes, ENIs, Elastic IPs, CloudFormation stacks). It must print nothing.

**Before writing the EKS steps**: they need a real AWS account to run. This environment has none, so the EKS
variants must be run by the owner (or a session with credentials) before they're called tested, exactly as the AWS
labs of Handbooks 1–2. Until then the handoff lists them as "written, not run".

**Before writing**: install kind, kubectl and helm in the session (GitHub releases, `dl.k8s.io`) and check the Docker
daemon runs here; `docs/HANDOFF-handbooks-next.md` §0 says the daemon wasn't checked. If kind can't run in this
environment, say so in the handoff and never present an unrun lab as tested (the rule from Handbooks 1–3).

## 5. Links to the rest of the shelf

Cite, don't repeat: Handbook 3 ch. 19 (containers are Linux) for ch. 2–3; Handbook 1 ch. 19 (containers and
Kubernetes networking) for ch. 9–12; Handbook 2 ch. 16 (Kubernetes and workload identity) for ch. 17–18; the Cloud &
DevOps notebook (blue-green, canary, autoscaling, GitOps) for ch. 5, 15 and 20.

## 6. Next steps

1. Owner confirms the EKS track's cost (§4.1) and names the three team leads.
2. Move the approved story into `docs/stagedoor-casebook.md` §5 (and name the three new team leads).
3. Install and check the lab tools (§4).
4. Write Part I (ch. 1–3), run the checks in `docs/HANDOFF-handbooks-next.md` §0, move `next` to 4.
