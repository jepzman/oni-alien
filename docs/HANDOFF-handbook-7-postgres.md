# Handoff: Handbook 7 · Running PostgreSQL in Production

Status as of **2026-12-03**: **All 25 chapters and appendices A–C are written** (`next` removed from `book.py`). The owner decided Aurora gets one section of chapter 21.
Read first: `docs/HANDOFF-handbooks.md` §1–2 (voice, building blocks, look) and `docs/HANDOFF-handbooks-next.md` §0 (mechanics) and §6 (the original outline).

## 1. Decisions

| # | Decision | Status |
| --- | --- | --- |
| 1 | Number **7**, key `postgres` (Cloudflare took 6; the old outline called this Handbook 6) | done |
| 2 | 25 chapters in six parts, appendices A–C by hand, D and E generated | as in the outline |
| 3 | Story: **Stagedoor**, spanning 2023–2028, chapters move forward in time (`docs/stagedoor-casebook.md`, section 7 to be added as chapters are written) | decided |
| 4 | Labs: real PostgreSQL 16 in a scratch cluster (`initdb`, `pg_ctl`, `pgbench`), all free | checked: 16.15 here |
| 5 | Aurora: one section of ch. 21, not a chapter | decided 2026-12-03 |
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
2. [x] Part I (ch. 1–4) and Part II (ch. 5–8) written 2026-12-03. Every lab ran for real on PostgreSQL 16.15 (4-core cloud container, scratch cluster as the `postgres` user, port 5433, in `/var/tmp/pglab`); outputs in the chapters are pasted from those runs by `docs/postgres-lab/build.py`, which expands `{{sql:file}}` and `{{out:file}}` markers from the lab scripts, so printed scripts are byte-identical to the ones run. The Part II sample data (~1 M tickets) needs `lab/ch05_load.sql`. Order of the capture script: `capture.sh c1 … c8`. Checks done: unique ids, aria targets, markers, no dangling links, no horizontal overflow at 1280 and 375 px in light and dark, print emulation of `all.html`.
3. [x] Part III (ch. 9–12) and Part IV (ch. 13–16) written 2026-12-03, same method; labs and gotchas in `docs/postgres-lab/README-part3-4.md`. Checks done: markers resolved, unique ids, no dangling `#ch`/`#app` links, tag balance, no overflow at 1280 and 375 px in light and dark, print emulation of `all.html`. Casebook section 7 extended.
4. [x] Parts V and VI (ch. 17–25) and appendices A–C written 2026-12-04 (labs in `docs/postgres-lab/README-part3-4.md`). Checks: markers resolved, unique ids, no missing link targets, tag balance, no overflow at 1280/375 px light and dark across all 30 pages, print emulation of `all.html`. Remaining ideas: the PDF build (`node scripts/build-pdf.mjs`), a real 13/14 to 16 upgrade lab, provider checks with prices if wanted.
4b. [ ] (old line) Part V (ch. 17–21) · [ ] Part VI (ch. 22–25) · [ ] Appendices A–C

## 7. Notes for the next session

- Lab scripts and the capture and build helpers are in `docs/postgres-lab/`. They expect `/var/tmp/pglab/{lab,out,book}`; copy them back. The cluster has `shared_preload_libraries = 'pg_stat_statements'` and the Part II data; `random_page_cost` is still at the default 4.0 (chapter 12 changes it, as chapter 7 promises).
- Forward promises made in chapters 1–8: ch. 9 (lock queue, `lock_timeout`), ch. 10 (HOT updates, bloat on `seat_holds`, wraparound), ch. 11 (pooling; N+1 connection time), ch. 12 (`random_page_cost`, `work_mem`, WAL settings), ch. 15 (replica for reports, closing the chapter 8 gap), ch. 16 (row-level security, report role), ch. 17 (the timestamptz migration online, `CREATE INDEX CONCURRENTLY` in context, schema v1 to v2), ch. 21 (Aurora section), Appendix A (catalog queries from chapters 6 and 7), Appendix C (lab setup).
- Honest gaps: the N+1 round-trip table in ch. 7 (Table 7.3) is arithmetic, not a measurement over a network. Ch. 3's story invents nothing about Spain beyond the casebook; check ch. 17 against it. Schema v2's two known gaps (ch. 4) can be closed with composite foreign keys in the capstone.
- **Parts III–IV, what was not run (said so in the chapters):** pgBackRest/Barman/WAL-G, synchronous replication, `pg_rewind`, logical replication, replication conflicts, an abandoned slot filling a disk, TLS, `pg_hba.conf` changes, `pgaudit` (not available in the container), `pg_checksums`, and every provider feature (RDS Proxy pinning, parameter groups, Multi-AZ, IAM authentication). Provider paragraphs are deliberately general; check them against current docs (with a "checked on" date) in ch. 21 and Appendix B.
- **State left in the lab cluster:** `archive_mode = on` with archive in `/var/tmp/pglab/archive` (about 2.2 GB), `random_page_cost` still 4, PgBouncer running on 6432, table `drill_marker`, the `amcheck` extension; `backup/`, `restore/` and `replica/` directories. Chapter 13's text says the lab is reset by turning archiving off.
- **Forward promises from ch. 9–16:** ch. 17 (migrations: lock rules, `CREATE INDEX CONCURRENTLY`, backfills), ch. 18 (major upgrades: `pg_dump`, `pg_upgrade`, logical replication; `pg_rewind`), ch. 19 (partitioning), ch. 21 (provider detail; Appendix B translation table), ch. 22 (monitoring: `pg_stat_archiver`, slot lag, `cl_waiting`), ch. 24 (incident playbook: disk full from WAL, slots, wraparound), ch. 25 (the "four hours became fifteen minutes" restore story).
- Chapter cross-references use the outline numbers: major upgrades are ch. 18 (not 20); ch. 20 is splitting a database.
- **Canon decision for Parts V–VI:** production RDS exists by Sep 2027 only as the destination; the cutover from `door-4` (PostgreSQL 13) is Sat 6 Nov 2027 (ch. 18), before the Fri 10 Dec 2027 on-sale on ECS (Handbook 4 ch. 1). Ch. 25's Maré day matches Handbook 4 ch. 25.
- **Honest gaps in Parts V–VI:** ch. 18 labs upgrade 16 to 16 (no other version installable); ch. 21 is a written exercise with provider facts dated 2026-12-03 and "check" cells; ch. 24 does not reproduce wraparound; capacity numbers come from a 4-core container with clients on the same host; the on-sale table in ch. 25 and the "after" stories are fiction, marked as such.
