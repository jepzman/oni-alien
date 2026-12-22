# Handoff: Handbook 5 · Terraform for Teams

Status as of **2026-12-02**: **complete: all 25 chapters and Appendices A–C written; D and E are generated; `next` removed from
`book.py`.** The title was shortened from "Infrastructure as Code with Terraform" to **"Terraform for Teams"** for the cover (subtitle
unchanged). Every lab is **written, not run** (to-do when an AWS account exists), **except** the labs built on small scripts, which were
**run** on Python 3 or Bash with the files and outputs printed in the chapter: ch. 13 `repo-check.py`, ch. 14 `plan-summary.py`,
ch. 17 `ip-plan.py`, ch. 18 `iam-lint.py`, ch. 19 `why-replace.py`, ch. 20 `state-secrets.py`, ch. 21 `drift-check.sh` (against a
stand-in `terraform-stub`), ch. 22 `lock-diff.py`, ch. 23 `new-env.py`, ch. 24 `split-advisor.py` and `make-state-list.py`, ch. 25
`freeze-check.py`. They were tested on hand-written inputs in the documented formats, not on real Terraform output.

Read first: `docs/HANDOFF-handbooks.md` §1–2 (what a handbook is, voice, building blocks, look),
`docs/HANDOFF-handbooks-next.md` §0 (mechanics) and §5 (where this outline came from),
`docs/HANDOFF-handbook-4-kubernetes.md` (how the last book was planned and written) and
**`docs/stagedoor-casebook.md`** (facts this book must match, §4).

## 1. Owner decisions (2026-12-02)

| # | Question | Decided |
| --- | --- | --- |
| 1 | Length | **25 chapters** (owner asked for a view; recommendation: keep 25; ch. 11 and 24 stay short) |
| 2 | Other tools (CloudFormation/CDK, Bicep, Pulumi) | **Appendix B only** |
| 3 | The story in §3 | **approved** |
| 4 | Installing Terraform here | **No.** Do not install it while labs can't be run and deployed to AWS. |
| 5 | Labs | **Written, not run.** Running and validating them (including Handbook 1's untested Terraform labs) is a **to-do for when an AWS account is available**, same as Handbook 4's cluster labs. Mark outputs "Expected output · not from a recorded run". |
| 6 | Version pinning, `postgresql` provider lab (ch. 7), budget guardrails for AWS steps | open; decide when writing starts. Defaults: pin latest stable 1.x then; keep the lab, written not run; tiny manual AWS steps with a clean-up script |
| 7 | Start writing | when the owner says start (Part I first) |

## 2. Where things are

| What | Where |
| --- | --- |
| Outline | `content/handbooks/terraform/book.py` (key `terraform`, no. 5, `next=1`) |
| Chapters | `content/handbooks/terraform/<nn>-<slug>.html` (none yet); appendices A–C hand-written, D and E generated |
| Build | `terraform` added to `BOOKS` in `scripts/build_handbooks.py`; `python3 scripts/build_notes.py` |
| Cover | `.book--hb5` in `public/assets/bujo.css` |
| PDFs | when Part I is written, add `handbooks/terraform` to `rebuild` in `pdf-build.json` and check `node scripts/build-pdf.mjs --dry-run` (no PDF exists until a chapter does) |
| Story | proposal in §3; move into `docs/stagedoor-casebook.md` §6 when Part I is written |

## 3. The story: Stagedoor in 2027 (proposal)

**Facts this book must match** (already canon from other books):

- Stagedoor moves from Atlantica Hosting to AWS **eu-west-1 (Ireland)** in **2027**, "everything in Terraform from
  day one", with the **Spain launch** in 2027 (casebook §3).
- **Network canon** (casebook §5, Part III): VPCs **production `10.60.0.0/16`, staging `10.61.0.0/16`**, one private
  `/24` per zone for compute (staging `10.61.0.0/24` 1a, `10.61.1.0/24` 1b, `10.61.2.0/24` 1c); three zones. The
  secondary `100.64.0.0/16` ranges come only in June 2028 (Handbook 4), so they must **not** appear in this book.
- In January 2028 the platform runs about **25 services on ECS** (Fargate for most; payouts and reports on a few EC2
  instances) with data on RDS for PostgreSQL, **built with Terraform**. Handbook 6 owns the RDS move; this book builds
  the database resource and the protection around it.
- **Inês Carvalho** joined (Venues) and **Javier Ortega** joined in Madrid for the Spain launch, both in 2027.
- Handbook 3, ch. 21 ends with servers rebuilt from a checklist and script "ready for the move to AWS (Handbook 5)",
  with the same baseline "as Terraform and images". The `door-5` Ubuntu 24.04 host is where that story stops.
- Each Handbook 3 firewall rule "becomes a security group too (Handbook 5)".
- **Tiago Neves** joins the platform group only on **Mon 6 Mar 2028** (Handbook 4). In 2027 he is a developer on the **venue tools team** (Handbook 4 has him "still on the Venues team" in Feb 2028)
  who spends one day a week with Rafaela on the Terraform. Written that way in Part I.

**Proposed episodes** (dates are proposals; weekdays checked with Python; exact times when writing each chapter):

| Ch. | When (2027) | Episode |
| --- | --- | --- |
| 1 | Mon 11 Jan | the decision: after Handbook 3's rebuilt servers, Leonor says the AWS account is born in code; Rafaela lists what went wrong with hand-built servers (a firewall rule nobody could explain, a server that couldn't be rebuilt) |
| 2 | Mon 8 Feb | the first configuration: a `local_file` and `random_pet`, then the first real resource; the plan symbols read aloud |
| 3 | Feb | the three zones' subnets from one `for_each`, and a `count` that renumbered everything when an item was removed from the middle |
| 4 | Mar | a rename in code that Terraform reads as destroy-and-create: a security group replaced while attached; `create_before_destroy` |
| 5 | Mar | what the state holds: an RDS-test password in plain text, found by Tiago with `terraform show` |
| 6 | Mon 15 Mar | **the two-apply afternoon**: local state on two laptops; two applies at the same time; a corrupted state and an afternoon of recovery from a backup; remote state with locking afterwards |
| 7 | Apr | the Route 53 zone and the first S3 bucket were made in the console before Leonor's rule; imported with `import` blocks, plan reaching zero changes |
| 8 | Tue 13 Apr | the big refactor: one flat configuration split into modules with `moved` blocks and a plan that says "No changes" |
| 9 | Apr | the `ecs-service` module (Fargate service, task role, log group, alarm) and its validation rules |
| 10 | May | versioning modules in a registry-style repository; a breaking change in the module and how teams upgrade at their own pace |
| 11 | May | the public VPC module read line by line, then wrapped; why the platform team keeps its own for IAM |
| 12 | Tue 18 May | **the wrong workspace**: `terraform destroy` run in `prod` instead of `staging`; stopped by `prevent_destroy` and a typo-proof prompt; the move to directories per environment |
| 13 | May | repository layout and CODEOWNERS: Platform owns `network/` and `identity/`; teams own their service directory |
| 14 | Jun | plan on pull request, apply on merge, GitHub Actions authenticating to AWS with OIDC; the last access key deleted |
| 15 | Jun | `terraform test` and variable validation catch a CIDR that overlaps staging before it reaches review |
| 16 | Tue 22 Jun | Conftest refuses a public S3 bucket and an unencrypted volume; exceptions with expiry dates |
| 17 | Jun | the network module: `cidrsubnet`, three zones, VPC endpoints, the `10.60.0.0/16` and `10.61.0.0/16` plan |
| 18 | Jul | roles and IAM Identity Center assignments as code; a reviewed policy diff; Handbook 2 for the concepts |
| 19 | **Tue 7 Sep** | **the provider upgrade whose plan wanted to replace the production database**: caught in review by reading the plan, fixed by pinning, a `lifecycle` rule and reading the provider's upgrade guide |
| 20 | Sep | database passwords: generated by Terraform and so in state; moved to Secrets Manager with rotation; state bucket access narrowed |
| 21 | Tue 19 Oct | **drift**: someone widened a security group in the console during an on-sale; `plan` finds it two days later; decide, adopt or revert, and add a scheduled drift job |
| 22 | Oct | upgrading Terraform and the AWS provider by layers; the OpenTofu question answered with a compatibility test |
| 23 | Tue 2 Nov | **Spain launch as one module call**: `module "country"` with a few inputs; Javier's team gets its environment through a pull request |
| 24 | Nov | one big state takes 11 minutes to plan: split by change rate; the one time `-target` was the right call, and what followed |
| 25 | Dec | capstone: the whole estate, a pipeline change, a drift review and a recovery drill, set around Fri 10 Dec 2027, the sold-out tour on-sale that Handbook 4's chapter 1 opens with |

Open points to settle with the owner: ch. 19's database already exists in September 2027 (Handbook 6 covers the RDS
move across 2027–2028); ch. 25's Dec 2027 on-sale must match Handbook 4's chapter 1 (check that wording when
writing).

## 4. Labs

**Owner decision (2026-12-02): Terraform is not installed here and won't be; every lab is written, not run until an AWS account is available (to-do).** Findings from the 2026-12-02 check: What was learned:

| Host | Reachable? |
| --- | --- |
| `releases.hashicorp.com` (Terraform; probably the HashiCorp providers `random`, `local`, `null`, `http`) | the Terraform index responds 200; the provider paths were not checked |
| `registry.terraform.io` | **403, blocked by the network policy** (so `terraform init` cannot download providers the normal way) |
| `registry.opentofu.org` | no response |
| `github.com` release assets | `opentofu` zip answers 302; provider repositories under `/releases` gave 403 |

An attempt to download and unzip the Terraform binary was declined by the permission classifier and was **not
retried or worked around**. To run labs here, the owner would need to allow that download (or add a permission rule
for it); a **filesystem mirror** (`provider_installation { filesystem_mirror { … } }`) filled from
`releases.hashicorp.com` could then replace the registry for the local-provider labs. The `postgresql` provider and
`aws` are not on that host in the same way; the AWS steps and the ch. 7 `postgresql` lab are **written, not run**
unless the owner runs them. Until then, the book's rule from Handbooks 1–4 applies: **say plainly what was not run;
never present it as tested.** Handbook 1's untested Terraform labs should be validated at the same time.

| Ch. | Lab (free, local providers) | Optional AWS step (under $1) |
| --- | --- | --- |
| 2 | `local_file`, `random_pet`, read the plan symbols | an S3 bucket, then destroy |
| 3 | a `for_each` over a map of zones; a `count` that renumbers | subnets from `cidrsubnet` (plan only) |
| 4 | a replacement from a changed immutable argument | `create_before_destroy` on a security group |
| 5 | state inspection on a copy | |
| 6 | a lock conflict from two terminals (local backend lock) | an S3 backend with a lock file |
| 7 | import a local file, then a Postgres role (`postgresql` provider) | import an S3 bucket |
| 8 | a `moved` refactor with a zero-change plan | |
| 9–10 | a module whose validation rules fail; a versioned module | |
| 15 | a `terraform test` suite with mocks | |
| 16 | a Conftest policy failing a plan's JSON | |
| 21 | drift: change a local file or database outside Terraform, then plan | a security group edited in the console |

## 5. Notes for consistency

- Cross-book wording: "Handbook 4 tells how Stagedoor moved its services to EKS", never "as you saw". This book ends
  in December 2027, so it **cannot** mention EKS as a fact.
- A single Terraform and provider version is pinned in Appendix C when writing starts.
- Everything on the shelf's site uses reserved names: `.example` domains, `203.0.113.0/24` and `198.51.100.0/24`
  for public IPs, and AWS account IDs like `111122223333`.
- No other story's characters appear.

## 5b. Parts I and II as written (2026-12-02)

Episodes as built are in `docs/stagedoor-casebook.md` §6. Differences from the plan in §3: ch. 3 and 6 have a lab
that uses only local files or the built-in `terraform_data` (no cloud); ch. 4's episode is a security group rename
(plan: same); ch. 5 is dated Wed 10 Mar and ch. 6 spans Thu 11 – Mon 15 Mar; ch. 7's Route 53 zone and bucket come
from Leonor's December experiments; ch. 8's modules are `network`, `dns`, `storage`.

| Ch. | Lab | Run? |
| --- | --- | --- |
| 2 | two files, plan symbols, saved plan, deleted state; optional AWS bucket | written, not run |
| 3 | `terraform console` with `cidrsubnet`; `count` vs `for_each` on local files | written, not run (the `cidrsubnet` values were checked by hand) |
| 4 | `terraform_data` update vs replace; `create_before_destroy`, `prevent_destroy`, `ignore_changes` | written, not run |
| 5 | `random_password` in state; `state list/show/rm/pull` | written, not run |
| 6 | a local lock from two terminals; optional S3 bootstrap, migrate, lock object, old-version push | written, not run |
| 7 | import a PostgreSQL role and database (`cyrilgdn/postgresql`) from a Docker Postgres; optional S3 bucket | written, not run; **check the provider's argument names and the first plan's diffs** |
| 8 | rename, `moved` into a module, `count` to `for_each`, `removed` | written, not run |

Things to check on the first real run: the provider versions in the labs (`local ~> 2.5`, `random ~> 3.6`, `aws ~> 6.0`,
`postgresql ~> 1.25`) and the exact wording of plan output and errors; the lock error text on the local backend; whether
a moves-only plan exits 0 or 2 with `-detailed-exitcode` (ch. 8 says it varies); `terraform_data` with `ignore_changes
= [input]` (ch. 4 step 5); the `removed` block's plan wording; `-generate-config-out` on a Route 53 zone (ch. 7).

Checks done: unique ids, aria-labelledby and marker references, no unresolved links, balanced tags (a small script,
not kept); all pages at 375 and 1280 px in light and dark with no horizontal overflow; `all.html` printed with no
clipped code; figures looked at (Figures 1.2, 3.1, 4.2, 5.1, 6.1, 8.1). Not done: no PDF render (done by the deploy).

## 5c. Parts III and IV as written (2026-12-02)

Episodes as built are in `docs/stagedoor-casebook.md` §6. Differences from the plan in §3: ch. 12's date is Tue 25 May
(ch. 10 took 18 May), and its near miss is a **load-test twin** workspace inside the staging account (so the "bucket
per account" rule of ch. 6 still holds); ch. 11 reviews a public **load balancer** module, not the VPC (ch. 8 had
already moved a hand-written `network` module); ch. 16's episode is an open SSH port, not a public bucket.

| Ch. | Lab | Run? |
| --- | --- | --- |
| 9 | the `notice` module with validation and a precondition (local files) | written, not run |
| 10 | a module in a local Git repo, tags v1.0.0, v2.0.0 (unmoved rename), v2.0.1 (moved block) | written, not run; **check `git::file://` sources** |
| 11 | review a public module (`terraform-aws-modules/s3-bucket`) with grep, no apply | written, not run; the module's contents will have changed |
| 12 | workspaces, the wrong-workspace near miss, a guard; a directory per environment | written, not run |
| 13 | `repo-check.py` (six rules), a broken repo and a fixed one | **run** (Python 3); the files and output printed are the ones run |
| 14 | `plan-summary.py` on two hand-written plan JSONs; optional OIDC roles and workflow | part A **run** (on hand-written JSON, not a real plan); part B written, not run |
| 15 | a `terraform test` suite for the `notice` module (apply, plan, expect_failures) | written, not run |
| 16 | five Rego rules for Conftest against hand-written plans; an expiring exception | written, not run (no OPA or Conftest here): **check the Rego first** |

Things to check on the first real run, beyond Parts I–II: the `ecs-service` module's arguments (ch. 9, abridged, uses the
AWS provider 6.x `data.aws_region.current.region`); `git::file://` module sources (ch. 10); that Terraform 1.9+ lets a
validation read `var.reserved_cidrs` (ch. 15); `terraform test` wording, `mock_provider` with the `aws_vpc` resource and
`expect_failures` on a resource precondition (ch. 15); the OIDC subject formats and that `thumbprint_list` is optional in the
provider version used (ch. 14); every Rego rule, `object.keys`, `net.cidr_intersects`, `time.parse_rfc3339_ns` and the
`--data` file layout (ch. 16); whether a plan that only moves addresses exits 0 or 2 with `-detailed-exitcode` (ch. 8).

Figure fixes made after looking at renders: arrow removed in Figure 12.1, a label moved in 14.2, text shortened in 15.1.

## 5d. Parts V and VI as written (2026-12-02)

Episodes are in `docs/stagedoor-casebook.md` §6. Differences from the plan in §3: ch. 16's SCP idea was corrected (an SCP can't
express "SSH open to the world"; a detective Config rule with remediation backs the pipeline policy, and SCPs are for coarse limits
such as regions); ch. 19's provider-upgrade replacement uses `db_name` as an *illustrative* argument (the page says so); ch. 21's
console change is a break-glass edit on an on-sale night; ch. 23 uses the real output of `new-env.py` (Madrid test `10.62.0.0/16`
rejected, Spain `10.63.0.0/16`); ch. 25 ends at the Fri 10 Dec 2027 on-sale that Handbook 4's chapter 1 opens with.

| Ch. | Lab | Run? |
| --- | --- | --- |
| 17 | `ip-plan.py` address plan and overlap check; `terraform test` for the network module (mocked provider) | A **run**; B written, not run |
| 18 | `iam-lint.py` on five policies | **run** |
| 19 | `why-replace.py` on two hand-written plans | **run** |
| 20 | `state-secrets.py` on two hand-written states | **run** |
| 21 | `drift-check.sh` with `terraform-stub`; real drift with local files | A **run** (stub); B written, not run (the `local` provider re-creates a changed file, so the output is hedged) |
| 22 | `lock-diff.py` on two hand-written lock files | **run**; the optional Terraform steps not |
| 23 | `new-env.py` with an address register | **run** |
| 24 | `split-advisor.py` + `make-state-list.py`; `-target`/`-replace` with local files | A **run**; B written, not run |
| 25 | `freeze-check.py` for five dates; the reader's own estate page | **run** |

Appendix A (cheat sheet) and B (tools compared, with the same bucket in six tools) are hand-written; B's snippets and claims about
other tools were written from memory and not run: check them when the book is next reviewed. Appendix C covers all labs.

Things to check on the first real run, beyond Parts I–IV: the `network` module as a whole (ch. 17 is abridged; `aws_nat_gateway`,
`aws_eip`, route tables, the gateway endpoint, `data.aws_region.current.region` with provider 6.x); the `ecs-service`/`country`
modules and the `aws_budgets_budget` cost filter (ch. 23: `format("user:country%s%s", "$", …)`); the `aws_ssoadmin_*` and
`aws_identitystore_group` blocks and the region-lock SCP (ch. 18); `manage_master_user_password` with the ECS `valueFrom` form
`ARN:password::` (ch. 20); the existence of `ephemeral "aws_secretsmanager_secret_version"` and the `_wo` arguments in the provider
version used (ch. 20); `aws_ssm_parameter` data source `insecure_value` (ch. 24); that `plan -refresh-only` and the `local_file`
behaviours in ch. 21 are as described; the OpenTofu differences table (ch. 22) against the current OpenTofu release; the
provider-upgrade-guide URL for AWS 6 (ch. 19, 22).

Figure fixes made after looking at renders: a clipped label in Figure 21.1 and in 24.1.

## 6. Next steps

1. When an AWS account exists: run the labs, replace expected outputs with real ones, and validate Handbook 1's Terraform labs.
