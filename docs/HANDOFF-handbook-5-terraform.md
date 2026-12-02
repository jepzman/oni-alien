# Handoff: Handbook 5 · Infrastructure as Code with Terraform

Status as of **2026-12-02**: **outline only; no chapter written.** `content/handbooks/terraform/book.py` has the 25
chapters, six parts and appendices A–E (drafted from `docs/HANDOFF-handbooks-next.md` §5, with summaries and topics
per chapter); the book is registered in `BOOKS`, has its cover (`.book--hb5`, rust `#4A2A1C` with a copper band
`#E08A4F`), a contents page ("being written", chapter 1 badged "next up") and a "coming soon · 25 chapters planned"
shelf card. **Writing waits for the owner's answers in §1**, as for Handbooks 3 and 4.

Read first: `docs/HANDOFF-handbooks.md` §1–2 (what a handbook is, voice, building blocks, look),
`docs/HANDOFF-handbooks-next.md` §0 (mechanics) and §5 (where this outline came from),
`docs/HANDOFF-handbook-4-kubernetes.md` (how the last book was planned and written) and
**`docs/stagedoor-casebook.md`** (facts this book must match, §4).

## 1. Questions for the owner

Recommendations in bold; nothing below is decided.

| # | Question | Recommendation |
| --- | --- | --- |
| 1 | Length: **25 chapters** as outlined, or trim (e.g. merge 11 into 10 and 24 into 22) to ~22? | **25**: Handbooks 1, 2 and 4 are 25; chapters 11 and 24 are short by design |
| 2 | Tool: Terraform as the main tool, OpenTofu in side notes (owner's earlier decision). Pin which version, and note the BSL licence in chapter 1? | Pin the latest stable 1.x when writing starts; one short licence paragraph in ch. 1 and the OpenTofu compatibility section in ch. 22 |
| 3 | CloudFormation/CDK, Bicep and Pulumi: Appendix B only, or a full chapter? | **Appendix B only** (the book is about Terraform; a comparison table is what most readers need) |
| 4 | Labs: free local providers (`local`, `random`, `null`, `http`) plus **optional AWS steps under $1** with clean-up. Add the budget guardrails Handbook 4 uses (budget alert, reaper) or keep AWS steps tiny and manual? | Tiny and manual with a clean-up script: under $1 doesn't justify a reaper. Reuse Handbook 4's budget-alert recipe from its Appendix C if any step could cost more |
| 5 | Are the labs "written, not run" (like Handbook 4) or must they be run here before they're printed? | Run them here if Terraform can be installed (§4); otherwise written, not run, said plainly |
| 6 | The `postgresql` provider lab in ch. 7 (import a local Postgres role) needs a provider from the registry: keep it? | Yes if it can be run; else a `docker`-free fallback with `local` files only |
| 7 | The story in §3 (dates, episodes) | approve or change |
| 8 | Start writing with Part I (ch. 1–4)? | yes, when the owner says start |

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
- **Tiago Neves** joins the platform group only on **Mon 6 Mar 2028** (Handbook 4). In 2027 he is a developer who
  pairs with Rafaela on the Terraform. **Check this reads naturally** (the plan's "Tiago pairing" must say he's on
  loan from the Checkout team, not on the platform team).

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

**Tool availability here (checked 2026-12-02): Terraform is not installed in this environment, and I did not install
it.** What was learned:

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

## 6. Next steps

1. Owner answers §1 (especially 5: can Terraform be installed here?).
2. Create `docs/stagedoor-casebook.md` §6 for this book.
3. Write Part I (ch. 1–4), run the §0 checks from `docs/HANDOFF-handbooks-next.md`, add `handbooks/terraform` to
   `pdf-build.json`, push. Then Parts II–VI in order, each with its checks.
