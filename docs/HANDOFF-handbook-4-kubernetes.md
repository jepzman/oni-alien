# Handoff: Handbook 4 · Kubernetes in Practice

Status as of **2026-12-02**: **complete: all 25 chapters and Appendices A–E written and checked; `next` removed from `book.py`.** Parts I–IV deployed with PRs #58 and #59; Parts V–VI and Appendices A–B deployed together after them. Progress: §7;
this book's own conventions (owner: "make the better judgment on what fits"): §8. The book is
on the shelf, complete. Outline,
story (§3, team leads named), the two-track lab plan (kind and EKS, §4) and the EKS budget guardrails (§4.2) are
approved. **Every lab is written, not run** (§4.3) until the owner runs them on their own machine. The story moves into
`docs/stagedoor-casebook.md` §5 when Part I is written.

Read first: `docs/HANDOFF-handbooks.md` §1–2 (what a handbook is, voice, building blocks, look),
`docs/HANDOFF-handbooks-next.md` §0 (mechanics) and §4 (where this outline came from),
`docs/HANDOFF-handbook-3-linux.md` (how the last book was written and checked) and **`docs/stagedoor-casebook.md`**.

## 1. Owner decisions

All decided by the owner on 2026-12-01:

- **The recommendations below**: Argo CD, Karpenter, 25 chapters, Kyverno with ValidatingAdmissionPolicy as a
  section, the 2028 story in §3, Part I first.
- **An EKS version of every lab** (§4.1). **The cost (about $4–5 for the whole track) is fine**, on condition that the
  book ships **guardrails that make overspending hard even if the reader forgets** (§4.2).
- **Labs are written, not run** for now (§4.3). The owner will run them later from a local machine; the book is then
  updated with real outputs.
- **Team leads**: two men and one woman, named in §3 (Diogo Ramos, Inês Carvalho, Javier Ortega).
- **Plan first, writing later**: no chapters until the owner says start.

| # | Question | Decided |
| --- | --- | --- |
| 1 | GitOps tool in ch. 20: **Argo CD** or Flux? | **Argo CD** (its UI helps teaching; Flux in a side note) |
| 2 | Node autoscaling in ch. 15: **Karpenter** or Cluster Autoscaler? | **Karpenter** (EKS's direction; Cluster Autoscaler compared, since it's what AKS and GKE build on) |
| 3 | Length: **25 chapters** as outlined, or trim to ~21 like Handbook 3 (e.g. merge 8 into 6, 21 into 20, 24 into 23)? | **25** (the platform part, V, is what sets this book apart) |
| 4 | Policy engine in ch. 19: **Kyverno**, or the built-in **ValidatingAdmissionPolicy** (CEL) as the main tool? | **Kyverno** main, ValidatingAdmissionPolicy as a section (it needs no install, so readers should know it) |
| 5 | The story in §3 (dates, episodes, the payment service staying on ECS Fargate) | **approved** |
| 6 | Writing approved? Start with Part I (ch. 1–3) like Handbook 3? | yes, Part I first, **when the owner says start** |

## 2. Where things are

| What | Where |
| --- | --- |
| Outline | `content/handbooks/kubernetes/book.py` (key `kubernetes`, no. 4, `next=4`) |
| Chapters | `content/handbooks/kubernetes/<nn>-<slug>.html`; written: 01–03; appendices A–C `appendix-a-cheat-sheet.html`, `appendix-b-providers.html`, `appendix-c-lab-setup.html`; D and E generated |
| Build | `kubernetes` added to `BOOKS` in `scripts/build_handbooks.py`; `python3 scripts/build_notes.py` |
| Cover | `.book--hb4` in `public/assets/bujo.css` (pine `#1F3D2E`, green band `#5CC98A`) |
| PDFs | `handbooks/kubernetes` added to `rebuild` in `pdf-build.json` (first PDFs: Part I) |
| Story | approved in §3 below; Part I's facts and the three new people are in `docs/stagedoor-casebook.md` §2 and §5 |

## 3. The story: Stagedoor in 2028 (approved)

**Where Stagedoor is at the start** (must match Handbook 5 when that's written; whichever is written first sets it):
since 2027 on AWS in **eu-west-1** (Ireland), three zones, built with Terraform; Spain live since 2027; about
**25 services** on **ECS** (Fargate for most, EC2 capacity for the batch jobs); data on RDS for PostgreSQL (Handbook 6).
Four product teams plus a small platform group:

| Team | Owns | Lead |
| --- | --- | --- |
| Checkout | ticketing, seat holds, the waiting room | Sasha Petrova |
| Fans | web, app API, accounts, notifications | Diogo Ramos |
| Venues | venue tools, posters, payouts, reports | Inês Carvalho |
| Door | `scan.stagedoor.example`, the door app's API | Javier Ortega |
| Platform | AWS, Terraform, the cluster | Rafaela Costa (lead), Tiago Neves joins in March 2028 |

New characters (owner, 2026-12-01: two men and one woman; names checked against every other story on the shelf, no
clashes). Pronouns are canon and go into the casebook's people table with them:

| Who | Pronouns | Role and background |
| --- | --- | --- |
| **Diogo Ramos** | he/him | Fans team lead; joined in 2025 as a web developer and built the fan app's API. Was given `cluster-admin` during the EKS trial and argues to keep it (ch. 17); ends up the golden path's first happy customer (ch. 21) |
| **Inês Carvalho** | she/her | Venues team lead; joined in 2027 from a bank's payments team. Owns the payouts job, so the near double payment (ch. 7) is hers to fix; insists on the idempotency key |
| **Javier Ortega** | he/him | Door team lead; joined in Madrid in 2027 for the Spain launch and took over the door-scanning API Marco built in 2024. His scan API is the one reachable from every pod until ch. 12 |

Spain launch and Javier's arrival (2027) are facts Handbook 5 must keep.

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

Every lab has **two tracks**: **kind** on a laptop (free, the default) and **EKS** (§4.1, about $4–5 for the whole
book, protected by the guardrails in §4.2). All of them are **written, not run** for now (§4.3). The kind track teaches every idea; the EKS track adds what only a real cloud shows: real zones, real load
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
- **The guardrails stack** (§4.2) deployed before the first sitting: budget alerts, a spending lock and an automatic
  clean-up that deletes a forgotten lab cluster on its own.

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

In practice the reader runs `lab-down.sh` (§4.2), which does steps 1–6 in this order; the list stays in Appendix C
so a reader can do it by hand and knows what the script does.

### 4.2 Budget guardrails: so a forgotten cluster can't run up a bill

The owner's condition for the EKS track: protection that works **even if the reader forgets to clean up**. Five layers,
from "you're told" to "it's deleted for you". The reader deploys them once, before sitting 1, from Appendix C.

| Layer | What it does | When it acts | Cost |
| --- | --- | --- | --- |
| 1 · Budget alerts | an AWS Budget `hb4-lab` of **$5 a month**; email at $2.50 and $4 actual, and at $5 forecast | hours after the spend (billing data lags up to a day), so a backstop, not the main guard | free (first two budgets) |
| 2 · Spending lock | a **budget action** at $5 actual attaches a deny policy to the `hb4-lab` IAM role used for the labs: no new clusters, instances, volumes, load balancers, NAT gateways or Elastic IPs | at $5; nothing new can start, so the bill stops growing once the reaper runs | free |
| 3 · **The reaper** | a small Lambda run **every 15 minutes** by EventBridge Scheduler: anything tagged `project=hb4-lab` whose `expires-at` tag has passed (or, with no tag, older than 5 hours) is deleted in the clean-up order of §4.1; it emails what it deleted | at most 15 minutes after the deadline | free tier (a few hundred short runs) |
| 4 · Cost Anomaly Detection | AWS's own monitor on the account, emailing on unusual spend | daily | free |
| 5 · The sitting scripts | `lab-up.sh`, `lab-extend.sh`, `lab-down.sh`, `leftovers.sh` (below) | every sitting | free |

**The sitting scripts** (Appendix C; also in the book's lab files):

- `lab-up.sh [hours]` (default 3, maximum 5): **refuses to start** if a cluster `hb4-lab` already exists or the month's
  spend is past $4; tags everything with `project=hb4-lab` and `expires-at` = now + hours; creates the cluster from
  `lab-cluster.yaml`; prints the deadline in local time; rings the terminal and prints a reminder 30 minutes before it.
- `lab-extend.sh [hours]`: moves `expires-at` later, never past 6 hours from creation.
- `lab-down.sh`: the clean-up order of §4.1, steps 1–5, then `leftovers.sh`.
- `leftovers.sh`: lists anything still tagged or named `hb4-lab` (instances, load balancers, `available` EBS volumes,
  ENIs, Elastic IPs, CloudFormation stacks, ECR repositories, secrets, queues, buckets, log groups); **prints nothing
  and exits 0 when clean**, exits 1 otherwise.

**Worst case with the guardrails**: a reader who creates a cluster and walks away loses one sitting's time plus at
most 15 minutes, about **$1**, instead of $150 a month. Without the reaper (if it were ever removed), the lock and
alerts still cap new spend at about $5, but a running cluster keeps costing until someone deletes it; the book says so.

**At the end of the book**: `lab-down.sh`, `leftovers.sh`, then delete the guardrails stack. Keep the budget alerts for
one more month (late charges arrive after the resources are gone).

How it's built: one CloudFormation template, `guardrails.yaml` (budget, budget action and its execution role, the
`hb4-lab` lab role, the reaper Lambda in Python with only the delete permissions it needs, the schedule, an SNS topic
for the emails, the anomaly monitor). The reader's own administrator access is never locked, so they can always clean
up by hand.

### 4.3 Lab status: written, not run (owner, 2026-12-01)

**To-do (owner, 2026-12-02): run and validate the kind and EKS labs, and replace expected outputs with real ones, once an AWS account is available** (the same to-do as Handbook 5's labs).

Every lab in this book, kind and EKS, is **written, not run** until the owner runs them from a local machine. Rules
while that's so:

- The text never claims a lab was run. Outputs in the lab boxes are labelled **"Expected output"** with a short note
  ("written from the documentation, not yet captured from a run"), not presented as real. Python simulators (ch. 11,
  14, 24) *can* run here and are printed from real runs, as before.
- This handoff keeps a table per part: chapter, lab, kind status, EKS status (`written` → `run` → `outputs updated`).
- When the owner runs them: replace each "Expected output" with the captured output, fix anything that didn't work,
  remove the note, and record the versions used in Appendix C. Same for `guardrails.yaml` and the sitting scripts,
  which must be run (and the reaper seen deleting a cluster) before the book says they work.

Why not here (checked 2026-12-01 in this cloud environment): Docker 29.9.3 starts and runs containers, but the
machine uses **cgroup v1** and `kind create cluster` (kind v0.33.0, node images v1.37.3 and v1.34.11) fails during
`kubeadm init`. The network also blocks `registry.k8s.io`, `get.helm.sh` and `quay.io` (`dl.k8s.io`, GitHub release
downloads and Docker Hub work). There's no AWS account here, and AWS request signing needs the secret key on the
machine making the calls, so the EKS track has to run on the owner's machine.

## 5. Links to the rest of the shelf

Cite, don't repeat: Handbook 3 ch. 19 (containers are Linux) for ch. 2–3; Handbook 1 ch. 19 (containers and
Kubernetes networking) for ch. 9–12; Handbook 2 ch. 16 (Kubernetes and workload identity) for ch. 17–18; the Cloud &
DevOps notebook (blue-green, canary, autoscaling, GitOps) for ch. 5, 15 and 20.

## 6. Next steps

Owner said start (2026-12-01); all six parts done (§7). Remaining:

1. ~~Copy the story into the casebook~~ (done with Part I).
2. ~~Write Part I (ch. 1–3)~~ done. Then Part II (ch. 4–8) with labs marked as in §4.3; run the page checks in `docs/HANDOFF-handbooks-next.md` §0
   (ids, links, figures at 1280 and 375 px, print); move `next` to 4. Continue part by part.
3. Write Appendix C early (with Part I or II): `lab-cluster.yaml`, `guardrails.yaml`, the four sitting scripts.
4. Later, on the owner's machine: run the kind labs, then the guardrails and the five EKS sittings; update the book
   with real outputs (§4.3).

## 7. Progress

### Part I (chapters 1–3): written 2026-12-01

| Ch. | Story (casebook §5) | Lab | kind / local | EKS variant |
| --- | --- | --- | --- | --- |
| 1 | 10 Dec 2027 on-sale; decision record Tue 11 Jan 2028 | Exercise: `platformcost.py` + a decision record | **run** (Python; output printed as captured) | none (no cluster) |
| 2 | Feb 2028, the posters image: 731 MB → 55 MB | Docker: before/after builds, stop times, read-only, cache, local registry and digests | **run** (Docker 29.9.3 here), except step 7 (Trivy scan): **written, not run** | ECR push, immutable tag, scan on push: **written, not run** |
| 3 | Mon 6 – Wed 8 Mar 2028, the context trap on staging | kind three-node cluster, control plane as pods, posters deployment, reconciliation, lost node, context trap | **written, not run**: outputs marked "Expected output · not from a recorded run" | `lab-up.sh`, nodes and add-ons, terminate a node: **written, not run** |

How Lab 2 was run here (record of deviations; the book prints the plain commands):

- Builds ran with `--network host`, and each Dockerfile was copied with two extra lines after every `FROM`
  (`COPY sandbox-ca.crt …`, `ENV PIP_CERT=…`) so pip could reach PyPI through this environment's TLS-intercepting
  proxy. The printed Dockerfiles are byte-identical to the originals (checked). Effect on the printed outputs: none
  visible (the `docker history … | head -4/-6` lines shown don't include the extra layers; they add ~190 kB).
- The first `Dockerfile.before` had `apt-get install build-essential libjpeg-dev`; apt can't reach Debian's mirrors
  here (the proxy refuses plain HTTP), and the full `python:3.12` image already contains both, so the line was
  dropped from the book's version rather than worked around.
- Trivy's image pull was refused by this session's permission check, so step 7 has no output.
- Measured: before 731 MB content / 2.26 GB disk; after 55.2 MB / 225 MB; stop 10.14 s (137) vs 0.42 s (0);
  rebuild after a one-line change 4.66 s vs 0.51 s (12 s for the old one without `.dockerignore`).

Lab 3 couldn't run: kind v0.33.0 fails at `kubeadm init` here (cgroup v1), see §4.3. Its expected outputs were
written from the documentation and kept generic (`v1.xx.x`, `…` for random suffixes); replace them with real ones on
the owner's machine.

Checks run for Part I: lab files byte-identical (`platformcost.py`, `posters.py`, `requirements.txt`,
`Dockerfile.before`, `Dockerfile`, `.dockerignore`); the two YAML files in ch. 3 parse; unique ids across
`all.html`, `aria-labelledby` and SVG markers resolve, every `#ch`/`#app` link in range (unwritten chapters and
Appendix C fall back to the contents page); all 7 figures inspected at 1280 px light and dark and 375 px dark (fixed:
Figure 1.2's label wider than its box, Figure 2.1's missing arrow to the configuration); no page-level horizontal
overflow; print (A4) of `all.html`: 0 clipped blocks.

**Appendix C written 2026-12-01** (after Part I): see §8.

## 8. This book's own conventions (decided 2026-12-01)

The owner asked for judgment over copying Handbooks 1–3's pattern exactly. What Handbook 4 does differently, and why:

1. **One lab cluster file for the whole book**: `lab/kind-lab.yaml`, one control plane and three workers labelled
   `topology.kubernetes.io/zone` = `lab-a/b/c` (for ch. 14). (The ingress port mappings were removed on 2026-12-02:
   ch. 10 uses Envoy Gateway reached with `kubectl port-forward`, since ingress-nginx is retired.) Chapter 3 now uses it (four nodes; expected outputs updated). If ch. 12's network
   policies need Calico (kindnet may or may not enforce them in the pinned kind version: check when writing),
   Part III creates its own cluster with `disableDefaultCNI`.
2. **One cluster per part**, on both tracks: created at the part's first lab, deleted at its end. The kind track
   mirrors the EKS sittings, so the two tracks read the same.
3. **Lab files are downloads.** `content/handbooks/kubernetes/lab/` is copied to `public/handbooks/kubernetes/lab/`
   by `scripts/build_handbooks.py` (new: any book with a `lab/` folder) and printed byte-identical in Appendix C.
   Appendix C is generated: `content/handbooks/kubernetes/appendix-c-lab-setup.tmpl` (the prose, with
   `{{FILE:name}}` markers) + `scripts/gen_lab_appendix.py` (escapes each lab file, marks comments). To change a lab
   file or the appendix, edit the file or the template, run `python3 scripts/gen_lab_appendix.py`, then build.
   Later chapters may add their manifests to `lab/` too when a file is reused across chapters.
4. **"When it goes wrong" tables from Part II on**, where workloads fail in visible ways (ch. 4, 5, 6, 7, 9, 13, 22
   at least): symptom → first command → likely cause → where it's explained. Chapters whose errors are design
   errors keep "Common mistakes"; a chapter has one or the other, or both if short. Kubernetes is learnt by
   debugging, so this earns its space.
5. **EKS variants as an "On EKS" box after the numbered steps**, not interleaved, so the kind track reads cleanly.

### Appendix C and the guardrails, as built

Files (all in `lab/`): `kind-lab.yaml`, `lab-cluster.yaml` (eksctl; placeholders `EXPIRES_AT`, `YOUR_IP`,
`KUBERNETES_VERSION` filled by `lab-up.sh`), `guardrails.yaml` (CloudFormation), `reaper.py` (embedded in the
template, identical), `lab-up.sh`, `lab-extend.sh`, `lab-down.sh`, `leftovers.sh`.

Differences from the plan in §4.2:
- Labs run as an IAM role **`hb4-lab-operator`** (profile `hb4-lab` in `~/.aws/config`), so the budget action has
  a role to attach the deny policy to. The reader's own admin access is never locked.
- The reaper is **stepwise** (a controller, in ch. 3's sense): each 15-minute run deletes what it can (controllers'
  load balancers, Karpenter instances, node-group/add-on stacks, then the cluster stack, spare ENIs, the load balancer
  controller's security groups, unattached volumes tagged `project=hb4-lab`) and retries failures next time. A
  forgotten cluster is gone within about an hour of its deadline. Hard ceiling **6 h** from creation
  (`MAX_HOURS`), whatever `expires-at` says. Unattached volumes are only deleted after the deadline (they're briefly
  unattached when a pod moves during ch. 8). It emails every run that did something, so a stuck clean-up shows up as
  repeated emails.
- `lab-up.sh` refuses past **80 %** of the budget (from `aws budgets describe-budget`, free), not a fixed $4.
- **Cost Anomaly Detection is a console step**, not in the template (a second default-type monitor is refused in
  accounts that have one).
- The spending lock stops the *reader*; controllers already running (Karpenter's own role) aren't affected; the
  reaper handles those. Appendix C says so.

Tested here: `reaper.py` against moto 5.2.6 (before deadline: nothing; after: only the lab's LB, Karpenter
instance, node-group stack then cluster stack, tagged volume; unrelated stack, LB, instance and volume untouched;
the 6 h ceiling beats a far-future tag); `guardrails.yaml` with cfn-lint 1.61.0 (clean); all four scripts with
ShellCheck 0.11.0 (clean) and `bash -n`; `leftovers.sh` with a fake `aws` (clean → no output, exit 0; leftovers →
listed, exit 1). **Not verified, check on the first real run**: `aws eks describe-cluster-versions --default-only`
(the reader can set `KUBERNETES_VERSION` instead); deploying `AWS::Budgets::Budget` and `BudgetsAction` from
eu-west-1; whether the budget action's execution role needs more than `iam:Attach/DetachRolePolicy`; that deleting
eksctl's stacks needs no permission beyond the reaper's policy; the tagging API's lag after deletions.

### Part II (chapters 4–8): written 2026-12-01

| Ch. | Story (casebook §5) | Lab | Run here? | EKS variant |
| --- | --- | --- | --- | --- |
| 4 | Tue 14 Mar 2028, liveness on the database takes checkout down | `probelab.py` (db + checkout roles), trap vs fixed probes, init container, clean stop | step 1 (Docker) **run**, output as printed; kind steps **written, not run** | same steps with the ECR image: **written, not run** |
| 5 | Thu 13 Apr 2028, posters `2028.04.2` at half capacity | rollouts with a load pod, the 50 % release, `rollout status`, undo, the safe settings | the broken release's exit **run** with Docker; kind steps **written, not run** | repeat on EKS; the ALB part moved to ch. 10 (needs the load balancer controller): **written, not run** |
| 6 | Wed 19 Apr 2028, the base64 password in Git | ConfigMap env vs file, Kustomize hashed names, immutable, Secret decoded | `base64` values checked; kind steps **written, not run** | External Secrets + Secrets Manager + Pod Identity: **written, not run** |
| 7 | Tue 2 May 2028, 212 venues ordered twice | `bank.py` + `payouts.py`: kill and retry, keys; Job and a deleted pod; CronJob Allow vs Forbid | step 1 **run** locally (12 payments without keys, 8 with); the image **run** with Docker (killed + retry: 12); kind steps **written, not run** | Spot node group for the Job: **written, not run** |
| 8 | Tue 16 May 2028, `search-1` stuck on its zone | emptyDir, WaitForFirstConsumer, StatefulSet identity, a cordoned node and a pinned volume | **written, not run** | EBS CSI add-on + Pod Identity, tagged gp3 class: **written, not run** |

New lab files in `lab/` (downloads, printed via `.tmpl` templates): `probelab.py`, `probelab.Dockerfile`, `bank.py`,
`payouts.py`, `payouts.Dockerfile`. Chapters 4 and 7 are now generated from `04-pods.tmpl` and `07-jobs.tmpl`
(edit those, run `python3 scripts/gen_lab_appendix.py`, then build).

Deviations in the runs (the book prints the plain commands):
- Ch. 7 step 1 was run in a non-interactive shell: `kill %1` was done with `pkill -f bank.py`, and bash printed the
  killed job as `/bin/bash: line 1:  1031 Killed …`; the book shows `Killed` and says shells differ.
- Ch. 4 step 1 was re-run exactly as printed for the final output (an earlier run's IDs differ).
- Docker builds here used `--network host`; the probelab and payouts images need nothing from the network beyond
  the base image, so no CA injection was needed.

Checks run for Part II: 14 printed lab files byte-identical to `lab/`; 21 YAML documents in chapters parse, with
selectors matching template labels, containers named with images, Job restart policies valid (no schema validator:
downloading kubeconform was refused by this session's permission check); unique ids, `aria-labelledby` and markers
resolve; no stray markup in figure descriptions; all 10 new figures inspected at 1280 px light and dark and 375 px
(fixed: Figure 4.3's dashed lines through text, Figure 6.2's long path, Figure 7.1's box widths); no page overflow;
print of `all.html`: 0 clipped blocks.

Facts stated that weren't verifiable here, to check on the first real run: the `preStop.sleep` action (current
Kubernetes versions); native sidecars stable since 1.33; ESO's `external-secrets.io/v1` API (older releases
`v1beta1`, the chapter says so); EKS's default KMS envelope encryption on current versions; the EBS CSI
`tagSpecification_N` parameter and service-account name `ebs-csi-controller-sa`.

### Part III (chapters 9–12): written 2026-12-02

| Ch. | Story (casebook §5) | Lab | Run here? | EKS variant |
| --- | --- | --- | --- | --- |
| 9 | Tue 9 May 2028, `app: event` vs `events`; ndots DNS timeouts | Service with a typo, EndpointSlices, kube-proxy rules, resolv.conf, `ndots.py`, CoreDNS query log | `ndots.py` **run** (ndots 5 and 2), outputs as printed; cluster steps **written, not run** | installs the AWS Load Balancer Controller (Pod Identity, `defaultTags`), NLB with `ip` targets: **written, not run** |
| 10 | Wed 24 May 2028, IngressGroup conflict; waiting-room canary | Envoy Gateway on kind: GatewayClass, Gateway with allowed namespaces, two teams' HTTPRoutes, 90/10 then 50/50, a refused route | **written, not run** (version pinned by the reader: `EG=v1.x.y`) | ALB Ingress with readiness gates and a 30 s deregistration delay; Ch. 5's step 7 behind it: **written, not run** |
| 11 | Fri 12 May 2028, a full `/24` | `ipbudget.py` (warm ENI, WARM_IP_TARGET, prefixes, custom networking); kind's pod ranges | `ipbudget.py` **run**, output as printed; kind step **written, not run** | fill a t3.medium (17 pods), prefix delegation via the add-on's configuration, a `--max-pods-per-node 110` node group: **written, not run** |
| 12 | Tue 13 Jun 2028, scan-api open to all | `policycheck.py`; five pods in four namespaces; `matrix.sh`; deny, AND allow, the OR dash, egress + DNS | `policycheck.py` **run**; `matrix.sh` ShellCheck-clean; cluster steps **written, not run** | `enableNetworkPolicy` in the VPC CNI add-on, repeat: **written, not run** |

Changes to earlier work made with Part III:
- `kind-lab.yaml` lost its ingress port mappings and `ingress-ready` label (ch. 10 uses Envoy Gateway via
  `kubectl port-forward`; ingress-nginx is retired); ch. 3's printed copy and text updated, Appendix C's table row
  about busy ports removed.
- Pod Identity roles in ch. 6, 8 and 9 are now named by eksctl (`--role-name` removed), so they're
  `eksctl-hb4-lab-…` and inside the reaper's IAM permissions; `lab-down.sh` now also deletes customer-managed IAM
  policies named `hb4-lab-…` except `hb4-lab-stop-spending` (ShellCheck clean; not run against AWS).
- New lab files: `ndots.py`, `ipbudget.py`, `policycheck.py`; chapters 9, 11 and 12 are generated from `.tmpl`.

Checks run for Part III: 17 printed lab files identical to `lab/`; 39 YAML documents parse and pass the sanity
checks; `matrix.sh` ShellCheck-clean; ids, `aria-labelledby`, markers and in-page links resolve; the 6 new figures
inspected at 1280 px light and dark and 375 px (fixed: Figure 10.1's label, Figure 12.1's arrow through a box); no
page overflow; print of `all.html`: 0 clipped blocks.

Facts to check on the first real run: kindnet enforcing NetworkPolicies in the pinned kind version (step 3 of
Lab 12 detects it); the ingress-nginx retirement dates as stated (announced Nov 2025, maintenance ended Mar 2026);
Envoy Gateway's Helm chart installing the Gateway API CRDs and its Service labels
(`gateway.envoyproxy.io/owning-gateway-name/-namespace`); the AWS Load Balancer Controller's Gateway API support
and `defaultTags` value; `aws eks update-addon` keys `ENABLE_PREFIX_DELEGATION`, `WARM_PREFIX_TARGET`,
`enableNetworkPolicy`; the 1,024 packets-per-second limit per interface to the VPC resolver; eksctl's naming of
Pod Identity roles.

### Part IV (chapters 13–16): written 2026-12-02

| Ch. | Story (casebook §5) | Lab | Run here? | EKS variant |
| --- | --- | --- | --- | --- |
| 13 | 1 Jun payouts OOM; 9 Jun checkout throttled at 250m | `burn.py` under `--cpus` none/2/1/0.5/0.25 + `cpu.stat`; OOMKilled pod; QoS classes; allocatable; LimitRange + ResourceQuota | `burn.py` **run** with Docker (4 CPUs, cgroup v1), outputs as printed; kind steps **written, not run** | metrics-server add-on, repeat: **written, not run** |
| 14 | 20 Jun, six checkout pods in one zone | `schedsim.py`; spread on kind's pretend zones; a zone with no room; taint + toleration | `schedsim.py` **run**; kind steps **written, not run** | scale the node group to 3, spread across real zones: **written, not run** |
| 15 | 14 Jul on-sale, CPU HPA too late | `onsale.py` (4 strategies); HPA on php-apache; KEDA cron pre-scaling | `onsale.py` **run** (trace checked: CPU+CA reaches 34/36 pods by 9 min); kind steps **written, not run** | Karpenter (stack `Karpenter-hb4-lab`, NodePool with an 8-CPU limit and `project` tag), inflate, consolidation: **written, not run** |
| 16 | 12 Sep node update, 14 Sep consolidation | `drainsim.py`; drain without and with a PDB; a budget that blocks | `drainsim.py` **run**; kind steps **written, not run** | real drain; Karpenter budgets "0" then "10%": **written, not run** |

Changes made with Part IV: `lab-down.sh` deletes a `Karpenter-hb4-lab` CloudFormation stack and `leftovers.sh`
reports it (ShellCheck clean; fake-aws tested); Appendix C lists the four new downloads and Part IV's status.
Ch. 14's step 5 was redesigned while writing: tainting a zone's only node with checkout's zone spread in force would
leave 4 of 6 pods Pending (default `nodeTaintsPolicy: Ignore`); the chapter explains `nodeTaintsPolicy: Honor`.

Checks run for Part IV: 21 printed lab files identical; 47 YAML documents sound; ids, markers and links resolve;
4 new figures inspected at 1280 px light/dark and 375 px; no overflow; print clipping 0.

Facts to check on the first real run: HPA default scale-up policy (4 pods or 100% per 15 s, max) and the php-apache
numbers; metrics-server's `components.yaml` URL and `--kubelet-insecure-tls` on kind; KEDA cron trigger fields and
the `keda-hpa-<name>` HPA name; Karpenter v1 field names (`consolidateAfter`, `budgets` with `schedule`/`duration`,
`expireAfter`, `alias: al2023@latest`) and the pause image; the metrics-server EKS add-on name; t3.medium allocatable
memory on EKS (~3.4 GiB stated).

### Part V (chapters 17–21): written 2026-12-02

| Ch. | Story (casebook §5) | Lab | Run here? | EKS variant |
| --- | --- | --- | --- | --- |
| 17 | 18 Sep access review, `trial-diogo` | `rbaccheck.py`; team role + RoleBinding, `auth can-i --as`, a Secret read through a pod, finding cluster-admin bindings | `rbaccheck.py` **run**; kind steps **written, not run** | access entry + `AmazonEKSViewPolicy` for one namespace with a test role: **written, not run** |
| 18 | 19 Sep, two IAM user keys in Secrets | `iamcheck.py`; decode a pod's token; `create token --audience`; automount off; search for key-shaped values | `iamcheck.py` **run**; kind steps **written, not run** | S3 bucket, policy, Pod Identity association, allowed and denied reads: **written, not run** |
| 19 | 18 Sep audit → 2 Oct enforce | `admit.py` + `pods-to-check.yaml`; PSA labels; a CEL ValidatingAdmissionPolicy; Kyverno audit → enforce | `admit.py` **run**; kind steps **written, not run** | same + cosign/KMS signature check (outline, points to Kyverno's docs): **written, not run** |
| 20 | 20 Sep, Argo CD vs KEDA on replicas | `posters-deploy` base + staging/production/kind overlays; render, diff, admit; the no-selector PDB; Argo CD sync and self-heal | steps 1–4 **run** with kubectl v1.37.3 / Kustomize v5.8.1; Argo CD steps **written, not run** | same with an ECR overlay: **written, not run** |
| 21 | 26 Sep, `door-sync` in 15 minutes | `newservice.py` end to end (render + admit), a critical service with KEDA; a design exercise (the platform contract) | steps 1–3 **run** | none (design) |

Bugs found by running Part V's labs for real (all fixed and written into the chapters as lessons):
- **Kustomize doesn't add a selector to a PodDisruptionBudget that has none**: the first `posters-deploy` base
  rendered a budget selecting no pods (ch. 20 step 4 now reproduces it on purpose).
- **Kustomize's `labels` with `includeSelectors: true` also rewrites NetworkPolicy peer selectors**: the first
  `newservice.py` produced a policy that would have blocked all gateway traffic. The template now uses
  `includeSelectors: false`, `includeTemplates: true` and explicit selectors (ch. 21 explains).
- Envoy Gateway's proxies run in `envoy-gateway-system`, not the Gateway's namespace: the template's policy allows
  that namespace.
- Critical services in the template had a fixed `replicas` in the overlay, contradicting ch. 15 and 20: they now get
  a KEDA ScaledObject with per-environment minimums and no `replicas`.

Other changes: `scripts/build_handbooks.py` now publishes `lab/` subfolders (`posters-deploy/`); `book.css` lets
code-block titles wrap (`.code-title span { overflow-wrap: anywhere }`), fixing a 20 px overflow at 375 px caused by
a long file path (affects every handbook's code titles harmlessly).

Checks run for Part V: 33 printed lab files identical (now including subfolder files); 59 YAML documents sound; ids,
markers and links resolve; 6 new figures inspected (fixed Figures 18.1 and 20.1); no overflow at 375 px after the
CSS fix; print clipping 0.

Facts to check on the first real run: EKS access policy names and `--access-scope` syntax; Pod Identity session tag
names and the `AWS_CONTAINER_CREDENTIALS_FULL_URI` variable; Kyverno's rule-level `validate.failureAction`
(1.13+) and its webhook name in error messages; PSA's error message format; the ValidatingAdmissionPolicy error
format; Argo CD install URL and `ignoreDifferences` syntax; Envoy proxies' `app.kubernetes.io/name: envoy` label;
`kubeadm:cluster-admins` binding on kind; AWS's managed Argo CD capability for EKS.

### Part VI (chapters 22–25) and Appendices A–B: written 2026-12-02 — the book is complete

| Ch. | Story (casebook §5) | Lab | Run here? | EKS variant |
| --- | --- | --- | --- | --- |
| 22 | Tue 3 Oct, events crash loop (`CACHE_TTL: 5m`), 11 minutes | `podcheck.py` + `broken-pods.json` (triage by pod state); four broken deployments; ephemeral container into distroless; a debug copy | `podcheck.py` **run**; kind steps **written, not run** | sitting 5 starts at `1.OLD` (`./lab-up.sh 4`); audit log on for minutes, a Logs Insights query: **written, not run** |
| 23 | Tue 3 Oct insight, Wed 4 Oct staging 1.41→1.42; production moved to Tue 17 Oct | `apicheck.py` + `old-chart.yaml` (real removals 1.16–1.32) at 1.23/1.25; blue/green kind clusters | `apicheck.py` **run**; kind steps **written, not run** | a real in-place upgrade: insights, control plane, four managed add-ons, node group: **written, not run** |
| 24 | Thu 5 Oct first cost report, $861 | `costcalc.py` (requests vs p95 use, idle split CPU/memory, right-sized, Graviton); requests vs `kubectl top`; per-namespace sum | `costcalc.py` **run**; kind steps **written, not run** | same on t3.medium; a Cost Explorer query by service ($0.01): **written, not run** |
| 25 | Mon 2 Oct review, Thu 5 Oct tabletop, Fri 13 Oct on-sale, Tue 17 Oct decision review | `capacity.py` (pods/nodes with and without a zone spare); `zoneloss.yaml` (Honor vs Ignore after `docker stop lab-worker2`); a tabletop | `capacity.py` **run**; kind steps **written, not run** | ARC zonal shift on the cluster, then `lab-down.sh` + `leftovers.sh`, the track's last clean-up: **written, not run** |

Appendix A (kubectl and manifest cheat sheet, eight tables by question) and Appendix B (EKS/AKS/GKE translation,
four tables) are plain pages. `book.py` no longer has `next`: the shelf shows the book as complete.

Decisions made while writing Part VI:
- **Batch was already on Spot** (canon ch. 14–15), so ch. 24's levers are right-sizing, node shape (idle is mostly
  memory: m5 has 4 GiB per vCPU, services ask for about 1) and Graviton; `costcalc.py` keeps batch on Spot in every
  scenario. Spot and Graviton prices are labelled assumptions (35% and 80% of on-demand).
- The 1.42 API removal in ch. 23's story is deliberately **unnamed** (a future version); the lab's table holds only real
  removals. Sitting 5 starts one version below the newest so ch. 23's upgrade needs no second cluster.
- Maré plan: admission 1,000 fans/s (canon: one checkout pod per 25 fans/s → 40), run 60 (20 per zone) to survive a
  zone at full rate: 24 vs 18 `m5.large`, $0.64/hour more. Payment slowdown 10:07–10:13 handled by lowering admission
  to 700/s; sold out 10:24. Zonal shift wasn't enabled on production until the tabletop found it.

Checks run for Part VI: 39 printed lab files identical; 67 YAML documents sound; ids, markers and links resolve;
5 new figures inspected at 1280 px light and dark (none needed fixing); no overflow at 375 px; print clipping 0.

Facts to check on the first real run: `kubectl debug --profile=restricted` with a non-root image under PSA restricted;
`gcr.io/distroless/python3-debian12:nonroot` having `python3` on its path; eksctl `utils update-cluster-logging`
flags; `aws eks describe-cluster-versions` field `versionStatus`; `list-insights` field names; `eksctl upgrade
nodegroup --kubernetes-version`; EKS zonal shift config flag and the `arc-zonal-shift` resource identifier for a
cluster; node eviction timing on kind after `docker stop`; terminating pods excluded from spread counts.
