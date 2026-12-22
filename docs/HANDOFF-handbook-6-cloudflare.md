# Handoff: Handbook 6 · Cloudflare for Cloud Engineers

Status as of **2026-12-03**: **outline drafted, awaiting owner review. No chapters written.** The book is registered and shows
on the shelf as "coming soon · 28 chapters planned". Read first: `docs/HANDOFF-handbooks.md` §1–2 (voice, building blocks, look)
and `docs/HANDOFF-handbooks-next.md` §0 (mechanics).

## 1. What was asked

A handbook to learn the Cloudflare ecosystem for **developers, architects and DevOps engineers**. Reader: **beginner to Cloudflare,
some AWS and Google Cloud experience**. Detailed but easy to digest. **Write the tracks in this order: developer, architect,
DevOps.** (The shared foundations come first, then the three tracks.)

The first plan proposed a Starlight site. The repo already has a handbook series with its own build, style and PDF pipeline, so
the book is built **inside that series** instead. This is a deviation from what the owner approved in chat; confirm it.

## 2. Where things are

| What | Where |
| --- | --- |
| Outline | `content/handbooks/cloudflare/book.py` (key `cloudflare`, no. 9, `next=1`) |
| Chapters | `content/handbooks/cloudflare/<nn>-<slug>.html` (none yet); appendices A–C hand-written, D and E generated |
| Build | `cloudflare` added to `BOOKS` in `scripts/build_handbooks.py`; `python3 scripts/build_notes.py` |
| Cover | `.book--hb9` in `public/assets/bujo.css` (deep amber `#5A3410`, band `#F6821F`) |
| PDFs | when Part I is written, add `handbooks/cloudflare` to `rebuild` in `pdf-build.json`; check `node scripts/build-pdf.mjs --dry-run` |

Editing `bujo.css` changes its cache-busting hash, so a full build rewrites about 700 generated pages by one line each. That is normal here.

## 3. Shape of the book (28 chapters)

| Part | Chapters | Writing order |
| --- | --- | --- |
| I · Foundations (everyone) | 1 What Cloudflare is · 2 The network · 3 Accounts and zones · 4 DNS, proxy, cache · 5 TLS, WAF, DDoS, bots | **first** (the developer track needs 1–5) |
| II · Developer | 6 First Worker · 7 Runtime · 8 Bindings and local dev · 9 KV and R2 · 10 D1 and Hyperdrive · 11 Durable Objects · 12 Queues and Workflows · 13 Front ends · 14 AI · 15 Containers | **second** |
| III · Architect | 16 Translation guide · 17 Choosing state · 18 Reference architectures · 19 Zero Trust · 20 Alongside AWS/GCP · 21 Limits, cost, risk | **third** |
| IV · DevOps | 22 Wrangler and environments · 23 Terraform · 24 CI/CD · 25 Observability · 26 Operations · 27 Runbooks | **fourth** |
| V · Together | 28 Capstone | last |

Every chapter has an "On AWS and Google Cloud" comparison where they differ (the repo's `.box-provider` block), because the reader's
anchor is the cloud they already know. Appendix B is the long-form translation table; chapter 16 is the readable version.

## 4. Story (decided)

Standalone: **Spokeful**, a refurbished-bicycle marketplace in Utrecht, told through 2027. Full people, dates and per-chapter facts are in
`docs/cloudflare-casebook.md`; read it before writing any chapter and add rows to its section 4 as you go. Do not give Cloudflare a role in
any other book's story. Pronouns: Sam they/them; Noor, Mei Lin she/her; Bas, Ravi he/him.

Open questions planted for the capstone (ch. 28): what if the purge call on sale fails; will the Free-plan rate limit and rules survive Bike Week.

## 5. Facts and accuracy rules

Cloudflare changes fast, and this book will date faster than the others.

1. **Check every product claim against the docs when writing the chapter** (the Cloudflare docs search tool, or `developers.cloudflare.com`
   with `/index.md` appended for plain text). Limits, prices and plan names are the most likely to be stale.
2. Put numbers in tables with a "checked on" date, and say "at the time of writing" (the other handbooks' convention).
3. Link to the official page for each product in "Going further". Do not copy long passages.
4. Known to be current at the outline stage (2026-12-03 docs search): SQLite-backed Durable Objects are recommended for new classes;
   Containers are controlled through Durable Objects and have a `scheduling_policy` setting; Workflows have retryable steps; the Wrangler
   configuration file can declare `exports`; Pages sits beside Workers static assets. Re-verify before relying on any of it.
5. Product names that appeared in the docs index and need a decision on whether to cover them: Sandboxes, Workers VPC, Cloudflare Mesh,
   Secrets Store, Flagship, Artifacts, Browser Run, AI Search, Email Service, Realtime, Stream, Images, Waiting Room, Load Balancing,
   API Shield, Spectrum, Turnstile. Recommendation: mention each in one line in Appendix A, give a full section only to those a reader of
   the story would use (Waiting Room, Turnstile, Load Balancing, Secrets Store, Workers VPC).

## 6. Labs

Labs run on the **free plan** or entirely locally (`wrangler dev` simulates KV, R2, D1, Durable Objects, Queues and Workflows).
**Not yet checked whether this cloud environment can install Wrangler or reach Cloudflare** (no account is attached). Until that is checked,
the rule from Handbooks 1–5 applies: **say plainly what was not run; never present it as tested.** To do before writing Part II:
`npm view wrangler version`, then try `wrangler dev` on a hello-world Worker with local mode. Deploy labs need the owner's account and are
written, not run. Each lab states cost (usually nothing on the free plan, with the limits named) and clean-up.

## 7. Owner decisions needed

| # | Question | Default if you don't mind |
| --- | --- | --- |
| 1 | Built in this repo's handbook series instead of Starlight (§1) | yes |
| 2 | Number and key: Handbook **6**, `cloudflare` (decided; the old outlined 6–8 become 7–9 when they start) | done |
| 3 | 28 chapters in five parts (§3); anything to add or cut | keep |
| 4 | Standalone Spokeful story (§4) | decided |
| 5 | Labs: local and free-plan only, deploy steps written not run (§6) | yes |
| 6 | Cover colour: amber and Cloudflare orange | keep |
| 7 | Start writing Part I | when you say start |

## 8. Progress

1. [x] Outline, registration, cover, shelf card.
2. [x] Owner decisions: handbook series, number 6, standalone story, start Part I.
3. [x] Lab toolchain: Wrangler 4.170.0 installs via npm and `wrangler dev` runs locally (verified). `wrangler whoami` reports not authenticated. cloudflare.com is blocked by the agent proxy (403), so anything on Cloudflare's network is **written, not run** and labelled so. openssl 3.0.13 and Python 3 are available: ch. 2 (RTT model), ch. 4 (cache model) and ch. 5 (TLS modes) labs were run for real and print real output.
4. [x] Part I (ch. 1–5) written, built, ids/links/markers checked, figures checked at 1280 and 375 px (the narrow figure scrolls inside its frame like the other books).
5. [x] Part II (ch. 6–15) written 2026-12-03: labs 6–13 ran locally with Wrangler 4.170.0 (real output); ch. 14 (AI) and ch. 15 (Containers) are paper labs, not run; Hyperdrive, deploys, routes, remote bindings and anything on Cloudflare's network are written, not run.
5b. [x] Parts III and IV (ch. 16–27) written 2026-12-03. Labs run for real (Python models, openssl/curl, local Wrangler): 16–22, 24–27 (24 lints workflow YAML and runs a dry run, no GitHub run). Ch. 23 (Terraform) is a model plus HCL written from the docs, not run (Terraform and its registry are unreachable here). Anything needing a Cloudflare account is written, not run. Facts checked against the docs this session: Access, Tunnel, AOP, versions and rollbacks, observability and pricing, Terraform v5, billing controls.
5c. [x] Part V (ch. 28 capstone, autumn Bike Week Mon 20 Sep 2027) and appendices A–C written 2026-12-03. The capstone lab (300 buyers, 3 bikes, a drill) ran locally in one process; it proves logic, not load. Appendix C lists the honest status of every lab.
5d. [x] Print-emulation check of `all.html` (A4 width): no element wider than the page.
5e. [ ] Owner review. Anything a real Cloudflare account would confirm: deploys, routes, Hyperdrive, purges, gradual rollouts, Access and Tunnel setup, Logpush, Terraform (never run here). Re-verify prices and limits before publishing; several change within months (Workers Logs moved to Observability pricing 1 Dec 2026). Per-part checks in `HANDOFF-handbooks-next.md` §0 item 8.
6. [ ] When Part II starts, drop `next=1` logic if needed and renumber the old outlined Handbooks 6–8 in `HANDOFF-handbooks-next.md` to 7–9.
7. [ ] Print-clipping check of `all.html` for Part I not yet done.
