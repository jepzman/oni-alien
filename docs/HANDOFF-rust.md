# Handoff: Series 7 · The Rust Workshop

Status as of **2026-12-16**. Read this first, then `docs/PLAN-rust.md` (the plan, and the progress log in §8a with
every decision and gotcha in order), then `docs/pos-reference.md` (the tax rules, their sources and the open CPA
questions).

## 1. Where things stand

| Book | Status | Site | Content |
| --- | --- | --- | --- |
| 1 · Rust from the Ground Up | **complete** (24 chapters, appendices A–E) | `/rust/ground-up/` | `content/rust/ground-up/` |
| 2 · Rust on the Desktop | **complete** (21 chapters, appendices A–E) | `/rust/desktop/` | `content/rust/desktop/` |
| 3 · Rust on the Web | **Parts I and II done: chapters 1–13** of 24; appendices A–C not written | `/rust/web/` | `content/rust/web/` |
| 4 · One Core, Every Screen | planned (cover on the landing page) | n/a | n/a |

Everything is committed, pushed to `main` and deployed (GitHub Pages and the Cloudflare mirror deploy on every push).
On the last commit all three workflows were green: **Deploy to GitHub Pages**, **Till** (`.github/workflows/till.yml`)
and **Back office** (`.github/workflows/back-office.yml`).

**Next: Book 3, Part III, chapter 14 "Chart of accounts and the general ledger"** (outline in
`content/rust/web/book.py`): then 15–19 (posting the till, inventory and COGS, closing, tax returns data, audit
trail), Part IV (containers, deploying, config, performance, CI/CD), appendices A–C (D glossary and E answers are
generated). The owner asked to stop before Part III (2026-12-16); ask before starting.

Part II in short: ch. 8–9 and 13 are chapter crates (`rust/book3/ch08`, `ch09`, `ch13`); ch. 10–12 grow the back
office into a full-stack Leptos 0.8 app (`crates/back-office/src/web/`), built with cargo-leptos. Part III's
screens should be new pages and server functions in `src/web/`, reusing `db.rs`/`auth.rs` as ch. 12 does.

## 2. The code

All in `rust/` (one Cargo workspace; `rust/README.md` lists the crates):

- `crates/pos-core`: money, VAT, invoices, the ledger (Book 1). No dependencies.
- `crates/pos-till`: Book 2's till (Tauri 2.13 + Svelte 5 page in `ui/`). Not a default member: run `npm ci && npm run
  build` in `ui/` first. `crates/pos-till-logic`, `pos-till-egui`, `pos-till-slint`: shared logic and the two native
  screens.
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
- Leptos: a `#[server] fn x` generates a struct named `X`, so `fn me` / `fn product` clash with types `Me` /
  `Product` (hence `who_am_i`, `find_product`, with explicit `endpoint`s). `generate_route_list(App)` renders the
  app outside any request: server functions must use `use_context`, never `expect_context`. Resolver 3 picks old
  Leptos for the workspace's rust-version 1.85: back-office pins `leptos = "0.8.23"` and declares 1.92.
- Facts: anything tax-related not marked "confirmed" in `docs/pos-reference.md` is "to verify" (CPA questions 1–14);
  chapters must say so.
