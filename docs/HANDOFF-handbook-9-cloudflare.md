# Handoff: Handbook 9 · Cloudflare for Cloud Engineers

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

## 4. Story (proposal, not yet in the casebook)

Stagedoor (see `docs/stagedoor-casebook.md`) already runs on AWS from 2027 and has on-sale nights with bot traffic. That is a natural
fit for Cloudflare: put it in front of the AWS origin, then move the pieces that suit the edge (a waiting room or queue, the door
scanning API, image delivery) onto Workers, and keep the database where it is. Proposed time: **2028, after Handbook 4's events**.
**Before writing chapter 1, read the casebook and check every date and person against it**, then add this book's facts under a new
section. Tiago and Rafaela are the obvious leads; Javier (Door team, scanning API) owns the Workers migration.
Do not give Cloudflare a role in any earlier book's story.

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
| 2 | Number and key: Handbook **9**, `cloudflare` (6–8 are still outlines) | 9 |
| 3 | 28 chapters in five parts (§3); anything to add or cut | keep |
| 4 | Stagedoor as the running story, in 2028 (§4) | yes |
| 5 | Labs: local and free-plan only, deploy steps written not run (§6) | yes |
| 6 | Cover colour: amber and Cloudflare orange | keep |
| 7 | Start writing Part I | when you say start |

## 8. Progress

1. [x] Outline, registration, cover, shelf card (2026-12-03).
2. [ ] Owner review of §7.
3. [ ] Check the lab toolchain (§6); add Stagedoor 2028 facts to the casebook.
4. [ ] Part I (ch. 1–5), then Part II, III, IV, V, with the per-part checks in `HANDOFF-handbooks-next.md` §0 item 8.
