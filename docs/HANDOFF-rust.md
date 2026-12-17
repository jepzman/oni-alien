# Handoff: Series 7 · The Rust Workshop

Status as of **2026-12-17**. Read this first, then `docs/PLAN-rust.md` (the plan, and the progress log in §8a with
every decision and gotcha in order), then `docs/pos-reference.md` (the tax rules, their sources and the open CPA
questions).

## 1. Where things stand

| Book | Status | Site | Content |
| --- | --- | --- | --- |
| 1 · Rust from the Ground Up | **complete** (24 chapters, appendices A–E) | `/rust/ground-up/` | `content/rust/ground-up/` |
| 2 · Rust on the Desktop | **complete** (21 chapters, appendices A–E) | `/rust/desktop/` | `content/rust/desktop/` |
| 3 · Rust on the Web | **Chapters 1–18 done**; ch. 19 (end of Part III) in progress; Part IV and appendices A–C not written | `/rust/web/` | `content/rust/web/` |
| 4 · One Core, Every Screen | planned (cover on the landing page) | n/a | n/a |

Everything is committed, pushed to `main` and deployed (GitHub Pages and the Cloudflare mirror deploy on every push).
On the last commit all three workflows were green: **Deploy to GitHub Pages**, **Till** (`.github/workflows/till.yml`)
and **Back office** (`.github/workflows/back-office.yml`).

**Next: finish Book 3, chapter 19 "Books of accounts and the audit trail"**, the last chapter of Part III. The
owner said "stop before part 4" (2026-12-17): after ch. 19, stop and ask before Part IV (chapters 20–24) and the
appendices.

Chapter 19's state (paused for the session's time limit, nothing of it committed except a draft):
- `rust/book3/ch19/wip/0008_audit.sql` is a **draft migration, written but never run or tested**: an append-only
  `audit_log` with a SHA-256 hash chain, filled by one trigger function `audit_change(key_column)` on products,
  staff, till_tokens, journal_entries, closed_periods, cash_counts, stock count movements and withholding
  certificates. Actor = `current_setting('app.actor', true)`, else "database user …"; `pg_advisory_xact_lock`
  serializes the chain; secrets (`password_hash`, `token_hash`) are stripped. Move it to
  `rust/crates/back-office/migrations/0008_audit.sql`, try it in psql, then `sqlx migrate run`.
- To write: `src/audit.rs` (`act_as(tx, actor)` = `SELECT set_config('app.actor', $1, true)`; `trail`; `verify`
  recomputing each hash with the `sha2` crate over `prev_hash, actor, action, subject, key, old_row or "",
  new_row or ""` joined by `\u{1f}`, reporting the first broken id). Call `act_as` in `db::insert` and
  `db::set_price` (they need an actor parameter and a transaction; callers in server.rs and web/api.rs),
  `ledger::post_in` (posted_by), `reports::close`, `taxes::record_certificate`, `posting::post_cash_count`,
  `auth::add_staff` / `new_till_token` ("command line").
- To write: `src/books.rs`, CSV exports with the `csv` crate (workspace dep; add as an optional `ssr` dependency):
  general journal, general ledger with opening and running balances, sales book (every sale and credit memo with
  its breakdown via `posting::breakdown_of`). Routes `/v1/books/{general-journal,general-ledger,sales-book}.csv`
  (manager), `/v1/audit`, `/v1/audit/verify` (owner).
- Then: tests (a DB test that a superuser edit of `audit_log`, with its trigger disabled, is found by `verify`),
  `rust_snapshot.py book3-ch19`, `rust/book3/ch19/session/*.sh`, `content/rust/web/19-audit.html` (the BIR's
  books of accounts and computerized-books registration are **to verify**: add CPA question 18), PLAN log, commit.
- Then the wrap-up: `rust_outputs.py --check` for book3 (with `CHROMIUM_PATH`), CI green, this file updated.

## 2. The code

All in `rust/` (one Cargo workspace; `rust/README.md` lists the crates):

- `crates/pos-core`: money, VAT, invoices, the ledger (Book 1). No dependencies.
- `crates/pos-till`: Book 2's till (Tauri 2.13 + Svelte 5 page in `ui/`). Not a default member: run `npm ci && npm run
  build` in `ui/` first. `crates/pos-till-logic`, `pos-till-egui`, `pos-till-slint`: shared logic and the two native
  screens.
- Part III (ch. 14–18) added to `crates/back-office`: migrations 0003–0007; `src/ledger.rs`, `posting.rs`,
  `inventory.rs`, `reports.rs` (types shared with the web app; `/reports` page), `taxes.rs`. Per chapter in
  `docs/PLAN-rust.md` §8a.
- `crates/back-office`: Book 3's server (Axum 0.8, sqlx 0.9 + Postgres, `query!` macros, auth, telemetry) and, from
  ch. 10, its Leptos 0.8 web app (`src/web/`: pages, `Session` context, server functions in `api.rs`). Features:
  `ssr` (default: the server; `cargo test`, CI and `sqlx prepare` use it) and `hydrate` (the browser half, built by
  `cargo leptos build --release` in `crates/back-office`, into `rust/target/site`). Run the server with
  `BACK_OFFICE_SITE=<site folder>`; the web app is the API router's fallback (pages, `/api/*`, `/pkg`).
- `book1/chNN`, `book3/ch01`, `ch08`, `ch09`, `ch13`: chapter crates (ch. 13 has a Vite/TypeScript app in `web/`). `book2/chNN/` and `book3/chNN/` (from ch. 2) hold per-chapter
  `snapshot/` copies of the app (and `crates/` copies of Book 2's other crates), plus `session/*.sh` scripts.

## 3. How a chapter is made (Books 2 and 3)

1. Change the code in the live crate; `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, tests.
2. Back office only: if any query changed, `cd rust/crates/back-office && DATABASE_URL=postgres://workshop:workshop@127.0.0.1/back_office cargo sqlx prepare -- --all-targets`
   (run `sqlx migrate run` first if there's a new migration) and commit `.sqlx/`.
3. `python3 scripts/rust_snapshot.py book3-chNN` (or `book2-chNN`): copies the app to `rust/bookN/chNN/snapshot/`.
4. Write `rust/bookN/chNN/session/*.sh`, then `python3 scripts/rust_outputs.py` (captures into
   `content/rust/<key>/out/`). Sessions run against the chapter's snapshot in a temporary workspace; start servers from
   `${CARGO_TARGET_DIR:-target}/debug/…`; `@ ` = hidden line, `! ` = expected failure; mask random values with sed.
5. Write `content/rust/<key>/NN-slug.html` (copy the structure of the previous chapter). Listings:
   `{{listing rust/crates/back-office/src/x.rs#anchor@book3-chNN}}`; outputs: `{{output chNN-name}}`.
6. `python3 scripts/build_notes.py`, `python3 scripts/rust_outputs.py --check`, then commit, push, and check CI
   (`gh api repos/jepzman/oni-alien/actions/workflows/<file>/runs?per_page=1`).

Screenshots (Book 2): `bash rust/crates/pos-till/screenshots.sh content/rust/desktop/img chNN` (Xvfb + xdotool).

## 4. Environment this needs (a fresh container has none of it)

- Rust stable ≥ 1.92 (Tauri 2.13), nightly with Miri (one Book 1 session).
- Book 2: `apt-get install libwebkit2gtk-4.1-dev build-essential libxdo-dev libssl-dev libayatana-appindicator3-dev
  librsvg2-dev libxkbcommon-x11-0 xvfb xauth xdotool imagemagick librsvg2-bin`; Node 22; `npm ci` in
  `rust/crates/pos-till/ui` (installs the Tauri CLI as `ui/node_modules/.bin/tauri`).
- Book 3: `apt-get install postgresql` (16), then `pg_ctlcluster 16 main start`,
  `su postgres -c "psql -c \"CREATE ROLE workshop LOGIN SUPERUSER PASSWORD 'workshop'\""`,
  `su postgres -c "createdb -O workshop back_office"`; `cargo install sqlx-cli --version ^0.9 --no-default-features
  --features postgres,rustls --locked`; `jq` and `curl`. **`rust_outputs.py` needs this Postgres running.**
- Book 3, Part II: `rustup target add wasm32-unknown-unknown`; `cargo install wasm-tools` (1.264),
  `wasm-bindgen-cli --version 0.2.130` (must equal the pinned `wasm-bindgen` crate), `trunk` (0.22.2; it downloads
  wasm-opt on first use), `cargo-leptos` (0.3.13), all `--locked`. Node 22 + npm (ch. 13 runs `npm ci`).
  Sessions drive pages with Playwright: **run `rust_outputs.py` with `CHROMIUM_PATH=/opt/pw-browsers/chromium`**
  here (the repo's own Playwright wants another Chromium build). Screenshots: `SHOTS=content/rust/web/img`.
- `rust_outputs.py --check` (2026-12-16, after Part II): Books 2 and 3 reproduce exactly. Book 1's
  `ch01-install-check` differs on a machine with the wasm32 target installed (`rustup component list --installed`
  adds `rust-std-wasm32-unknown-unknown`); the saved output is kept as a fresh install shows it.
- Disk: `rust/target` grows past 50 GB; `rm -rf rust/target` is always safe.

## 5. Gotchas learned the hard way

- Only `main` can be pushed (tags get HTTP 403): that's why chapters use committed snapshots, not git tags.
- An open old PR (jepzman/oni-alien#73) has `main` as its head, so pushes also start `pull_request` runs, which
  cancel each other; check the `push` run.
- macOS runners are sometimes unavailable ("not acquired by Runner"): re-run with
  `gh api -X POST repos/jepzman/oni-alien/actions/runs/<id>/rerun-failed-jobs`.
- sqlx: with `DATABASE_URL` set at build time the macros check online (an empty DB fails); use `SQLX_OFFLINE=true`
  for test runs. DB tests are `#[ignore]`d; run with `-- --include-ignored`.
- The update-signing key in `crates/pos-till/tauri.conf.json` is a demo key whose private half was discarded.
- `.gitattributes` marks `crates/pos-till/tests/fixtures/**` binary (Windows CRLF broke a signature).
- Part III sessions: the back office logs to stdout, so take a till token with `new-till-token … | tail -n 1`; a
  failed session leaves its server on :3000 (`pkill -f 'back-office$'`); `DATABASE_URL` must be set for clippy (the
  `query!` macros check online) and `cargo sqlx prepare` after any query change. `rust/target` refilled the disk
  in ch. 17 (53 GB): `rm -rf rust/target` and rebuild.
- Leptos: a `#[server] fn x` generates a struct named `X`, so `fn me` / `fn product` clash with types `Me` /
  `Product` (hence `who_am_i`, `find_product`, with explicit `endpoint`s). `generate_route_list(App)` renders the
  app outside any request: server functions must use `use_context`, never `expect_context`. Resolver 3 picks old
  Leptos for the workspace's rust-version 1.85: back-office pins `leptos = "0.8.23"` and declares 1.92.
- Facts: anything tax-related not marked "confirmed" in `docs/pos-reference.md` is "to verify" (CPA questions 1–14);
  chapters must say so.
