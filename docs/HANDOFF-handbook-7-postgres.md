# Handoff: Handbook 7 · Running PostgreSQL in Production

Status as of **2026-12-03**: **book registered, outline in `book.py`, no chapters written.** The shelf card reads "coming soon · 25 chapters planned".
Read first: `docs/HANDOFF-handbooks.md` §1–2 (voice, building blocks, look) and `docs/HANDOFF-handbooks-next.md` §0 (mechanics) and §6 (the original outline).

## 1. Decisions

| # | Decision | Status |
| --- | --- | --- |
| 1 | Number **7**, key `postgres` (Cloudflare took 6; the old outline called this Handbook 6) | done |
| 2 | 25 chapters in six parts, appendices A–C by hand, D and E generated | as in the outline |
| 3 | Story: **Stagedoor**, spanning 2023–2028, chapters move forward in time (`docs/stagedoor-casebook.md`, section 7 to be added as chapters are written) | decided |
| 4 | Labs: real PostgreSQL 16 in a scratch cluster (`initdb`, `pg_ctl`, `pgbench`), all free | checked: 16.15 here |
| 5 | Aurora: one section of ch. 21, not a chapter | proposed, confirm |
| 6 | Cover plum `#3D1F3A`, band `#D47FC0` (`.book--hb7`) | done |

## 2. Where things are

`content/handbooks/postgres/book.py` (outline) · `postgres` in `BOOKS`, `scripts/build_handbooks.py` · `.book--hb7` in `public/assets/bujo.css` ·
chapters `content/handbooks/postgres/<nn>-<slug>.html` · build with `python3 scripts/build_notes.py`. When Part I exists: remove `next=1`
as chapters finish, and add `handbooks/postgres` to `rebuild` in `pdf-build.json`, then `node scripts/build-pdf.mjs --dry-run`.

## 3. Canon already fixed by other books (do not contradict)

- 2023: Leonor's schema on `door-1`, Debian 11, **PostgreSQL 13**, 8 GB shared buffers, ~200 connections, 32 GB, no swap at first.
- Fri 8 May 2026: the weekly full backup ran into an on-sale (Handbook 3, ch. 9); "back up from a replica" is left for this book.
- Fri 5 Jun 2026: OOM kill from a report with `work_mem` 4 GB; fixes: report role (`work_mem` 64 MB, statement timeout), "a read replica for reports" left for this book.
- Aug 2026: new database server **`door-4`** (Ubuntu 24.04, `10.40.0.14`, `db.stagedoor.internal`), data on its own volume.
- 2027: move to AWS eu-west-1 with Terraform; RDS with `manage_master_user_password` (Handbook 5, ch. 20); Handbook 5 leaves the real RDS move to this book.
- 2028: the ticketing database **stays on Amazon RDS**, as do payments' data (Handbook 4); RDS load test before the Bike-week-style on-sale (check the casebook, section 5, before dating anything).

## 4. Episodes to place (from the original outline)

Two fans sold the same seat (race, fixed with constraints and `FOR UPDATE SKIP LOCKED`) · an `ALTER TABLE` stuck behind a long report with checkout queued
behind it · bloat on the seat-holds table · the move to RDS · connection exhaustion at an on-sale, fixed with a pooler · read replicas for event pages ·
a four-hour restore that became fifteen minutes · a major-version upgrade with logical replication · partitioning tickets · payments in their own database.
Dates must be checked against a calendar and against the casebook before use.

## 5. Rules

Same as the other handbooks: every printed lab script byte-identical to the file run, outputs pasted from real runs, anything not run said plainly,
product limits and prices checked against current docs with a "checked on" date (ch. 21 and Appendix B especially), unique ids per book, cross-links
`#ch<n>` and `#app<X>`, figures checked at 1280 and 375 px in light and dark.

## 6. Progress

1. [x] Outline, registration, cover, shelf card (2026-12-03).
2. [ ] Part I (ch. 1–4) · [ ] Part II · [ ] Part III · [ ] Part IV · [ ] Part V · [ ] Part VI · [ ] Appendices A–C
