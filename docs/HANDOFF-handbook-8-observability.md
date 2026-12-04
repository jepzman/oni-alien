# Handoff: Handbook 8 · Observability from Scratch

Status as of **2026-12-04**: **Part I (ch. 1–4) written.** Outline (24 chapters, appendices A–C by hand, D and E generated), registration, cover and shelf card are done; `next=5` in `book.py`. Read first: `docs/HANDOFF-handbooks.md` §1–2 (voice, building blocks, look),
`docs/HANDOFF-handbooks-next.md` §0 (mechanics) and §7 (the original sketch), and `docs/HANDOFF-handbook-7-postgres.md` §5–7 (method and lab helpers).

## 1. Decisions

| # | Decision | Status |
| --- | --- | --- |
| 1 | Number **8**, key `observability` (the old sketch called it 7; Cloudflare took 6 and PostgreSQL 7) | done |
| 2 | 24 chapters in six parts (expanded from the ~20-chapter sketch), appendices A–C by hand, D and E generated | outline in `book.py`, owner to review |
| 3 | Story: **Stagedoor**, autumn 2028 into 2029, after Maré Festival (Fri 13 Oct 2028). Tiago is on the platform group (since Mar 2028), Rafaela leads it | to add to casebook as section 8 |
| 4 | Main stack: **OpenTelemetry** (Python SDK, Collector), **Prometheus** and **Grafana**, with **CloudWatch** and managed options compared (ch. 13, Appendix B) | proposed |
| 5 | Cover midnight ink `#1B2340`, band signal yellow `#E8C547` (`.book--hb8`) | done |
| 6 | Registered in `BOOKS` (`scripts/build_handbooks.py`) and in `pdf-build.json` | done |

Owner answers (2026-12-04): **Loki and Tempo** for logs and traces (ch. 12); the fan's view is **its own chapter** (ch. 9); the telemetry stack (Prometheus and Grafana on EKS, CloudWatch for AWS services, OpenTelemetry everywhere) is **approved**. Opening episode: Fri 17 Nov 2028 (casebook §8).

## 2. Where things are

`content/handbooks/observability/book.py` (outline) · `observability` in `BOOKS` · `.book--hb8` in `public/assets/bujo.css` · chapters go in
`content/handbooks/observability/<nn>-<slug>.html` · build with `python3 scripts/build_notes.py` (it also refreshes the CSS cache-bust hash on every page,
which is why a CSS change touches hundreds of generated files). Remove `next=` from `book.py` as chapters finish.

## 3. Canon already fixed by other books (do not contradict)

- Stagedoor is on AWS eu-west-1 (Terraform since 2027); about 25 services; teams Checkout, Fans, Venues, Door, Platform (Handbook 4 casebook, section 5).
- Two EKS clusters (staging, production since April 2028); payment service stays on ECS Fargate. Maré's on-sale **Fri 13 Oct 2028**: 200,000 fans queued in ten minutes,
  sold out 10:24, checkout errors peaked at 0.08%, payment provider slow 10:07–10:13.
- Handbook 4 ch. 5 (checkout p99 of 4 s for 20 minutes at its first big on-sale, CPU dashboard showed nothing) and ch. 22 (the replication-lag alert noise, Handbook 7 ch. 22)
  are earlier pain points that this book can cite. Handbook 4 ch. 4: health checks never check a dependency. Handbook 7 ch. 22: alert rewrite for the database.
- Handbook 3 ch. 7: *every log has an owner, a level, a size limit and a destination*; logs to stdout and the journal. Handbook 6 (Cloudflare) ch. 25 covers Workers observability; cite it, do not repeat it.
- The deep dive *Data Quality & Pipeline Observability* and the Series 1 notes on observability patterns exist; cite rather than repeat.
- **Not fixed yet:** which telemetry stack Stagedoor runs. Decide and record in casebook section 8 before chapter 1 (suggestion: Prometheus and Grafana on EKS plus CloudWatch for AWS services, OpenTelemetry everywhere).

## 4. Episodes to place (proposed, dates to be checked against a calendar and the casebook)

Fans in Madrid on the app were slow at checkout while every dashboard was green (an average over all fans, the slow slice was one region and one app version) ·
a trace that broke at the queue so the payment step was invisible · a Collector memory spike that dropped telemetry during an on-sale · the burn-rate alert that would
have caught the Maré payment-provider slow minutes early · a log line with a fan's email in it found by a scrubbing rule · a telemetry bill that doubled because of one
high-cardinality label · a nightly payouts job that failed silently for two days (heartbeat check) · a debugging session from symptom to cause with a seeded fault.

## 5. Rules

Same as the other handbooks: every printed lab script byte-identical to the file run, outputs pasted from real runs, anything not run said plainly, product
limits and prices checked against current docs with a "checked on" date (ch. 13 and Appendix B especially), unique ids per book, cross-links `#ch<n>` and `#app<X>`,
figures checked at 1280 and 375 px in light and dark. Reuse the lab helpers from `docs/postgres-lab/` (`build.py` expands `{{sql:…}}`/`{{out:…}}` markers; adapt the marker names).

## 6. Lab feasibility (checked 2026-12-04, to be re-checked when writing)

- Python 3.13 here. `pip download opentelemetry-sdk` (1.45.3) and `prometheus-client` (0.26.0) work through the proxy, so the Python labs are runnable.
- Prebuilt binaries from GitHub releases (Collector, Prometheus) and `dl.grafana.com` are **not** reachable (403 / no route); Docker is installed but has no daemon.
- The Go module proxy works: `go install go.opentelemetry.io/collector/cmd/builder@latest` succeeded, so a Collector can probably be built from source with the OpenTelemetry Collector Builder
  (needs a manifest and a few minutes). Prometheus may be buildable with `go install` (the web UI assets are the risk). Grafana is unlikely; use a written walkthrough and say so,
  or replace it with static rendering of the query results.
- Fallback for anything not runnable: a Python model of the idea (as Handbook 6 did) plus plainly marked "written, not run" configuration.

## 7. Progress

1. [x] Outline, registration, cover, shelf card (2026-12-04). Contents page checked at 1280 px.
2. [x] Casebook section 8 and owner answers (2026-12-04).
3. [x] Part I (ch. 1–4) written 2026-12-04. Labs run for real (Python 3.13, `prometheus-client` 0.26.0, `jq` 1.7); outputs pasted by `docs/obs-lab/build.py`, which expands `{{src:}}`, `{{out:}}` and `{{raw:}}` markers (sources in `docs/obs-lab/book/`, lab scripts in `docs/obs-lab/`, outputs in `docs/obs-lab/out/`). It expects `/var/tmp/obslab/{lab,out,book}`: copy them back. `checkout.jsonl` (the shared sample, 60,000 requests, seed 2028) is made by `checkout_data.py`; `ch01_fig.py` makes Figure 1.2. Checks done: no unclosed tags or duplicate ids, markers resolved, no overflow at 1280 and 375 px in light and dark on all pages, figures looked at. Not run: real Prometheus (ch. 4 re-implements `histogram_quantile` in Python and says so); CloudWatch statements in the provider boxes are general and carry no prices or limits (to be checked, with a "checked on" date, in ch. 13 and Appendix B).
4. [ ] Part II (ch. 5–9) · [ ] Part III (ch. 10–14) · [ ] Part IV (ch. 15–18) · [ ] Part V (ch. 19–22) · [ ] Part VI (ch. 23–24) · [ ] Appendices A–C

## 8. Notes for the next session

- Chapter 5 onward uses the real `opentelemetry-sdk` (pip works here). Before ch. 8 (the Collector) decide whether to build it with `ocb` (the builder installs via `go install`; see §6) and budget the time.
- Forward promises made in Part I are listed at the end of casebook §8. Chapter cross-references use outline numbers (ch. 19 debugging, ch. 20 sampling and cost, ch. 23 rollout).
- Ch. 1's story promises a cause for the Madrid slowness in ch. 19; the invented cause must fit the facts in the lab data: only Madrid and only Android 5.3.0, median 4.8 s, 3% errors, not time-dependent over the half hour. Suggestion to review with the owner before ch. 9 (the fan's view chapter hints at it).
- The two chapters' shared sample is a model, not Rafaela's real export; say so wherever it appears (done in chs. 1 and 4).
