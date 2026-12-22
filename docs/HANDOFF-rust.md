# Handoff: Series 7 · The Rust Workshop

Status as of **2026-12-17**. Read this first, then `docs/PLAN-rust.md` (the plan, and the progress log in §8a with
every decision and gotcha in order), then `docs/pos-reference.md` (the tax rules, their sources and the open CPA
questions).

## 1. Where things stand

| Book | Status | Site | Content |
| --- | --- | --- | --- |
| 1 · Rust from the Ground Up | **complete** (24 chapters, appendices A–E) | `/rust/ground-up/` | `content/rust/ground-up/` |
| 2 · Rust on the Desktop | **complete** (21 chapters, appendices A–E) | `/rust/desktop/` | `content/rust/desktop/` |
| 3 · Rust on the Web | **complete** (24 chapters, appendices A–E) | `/rust/web/` | `content/rust/web/` |
| 4 · One Core, Every Screen | **complete**: 14 chapters, appendices A–E | `/rust/one-core/` | `content/rust/one-core/` |

Everything is committed, pushed to `main` and deployed (GitHub Pages and the Cloudflare mirror deploy on every push).
CI is now two workflows (Book 4, ch. 13): **System** (`.github/workflows/system.yml`, with the shared setup in
`.github/actions/rust-setup`) and **Deploy to GitHub Pages**. The Till, Back office, Budget and Till on Android workflows
are gone; the chapters that quoted them list frozen copies (`{{listing .github/workflows/till.yml@book2-ch21}}` reads
`rust/book2/ch21/snapshot/.github/workflows/till.yml`; Book 4 snapshots copy all workflows). Edit `system.yml`
freely, but add `@book4-chNN` to any new listing of it. The repository's default branch is not `main`
(`claude/design-patterns-notebook-site-6p22em`): System's change detection compares pushes with `github.event.before`.
Its one required check would be **ci-passed**. macOS and Windows runners are slow (Windows tests take ~17 min).

**Book 4 is complete** (14 chapters, appendices A–E). Nothing is planned after it in `RUST_BOOKS`; ask the owner
what comes next. Open threads: the CPA questions in `docs/pos-reference.md` §4; the System workflow's release jobs
have never run (no `v*` tag pushed); the Android app hasn't run on a device.
Outlined 2026-12-18 in `content/rust/one-core/book.py` (14 chapters); Parts I and II (ch. 1–8) written the same day. Book 4 snapshots the whole system per
chapter (`python3 scripts/rust_snapshot.py book4-chNN`, see `docs/PLAN-rust.md` §8a's Book 4 entry). The owner asked
for Parts I and II: ask before starting Part III.

Part IV in short (ch. 20–24): a distroless image with cargo-chef (`Dockerfile`, `Dockerfile.static` for musl on
scratch), graceful shutdown, owner and app database roles (`deploy/roles.sql`, migration 0009), `back-office
migrate`, a hardened systemd unit, Compose + Caddy with secrets (`deploy/`), a Cloudflare Worker
(`rust/book3/ch21/edge`), typed layered config (`src/config.rs`, figment), a trigram index (migration 0010) and
Argon2 on `spawn_blocking`, and CI/CD: lint/test/image/deploy jobs, `/health`'s `back-office-version` header,
`deploy/deploy.sh` with automatic rollback. The image is built in CI but not published (no `PUBLISH_IMAGE`), and
the deploy job is skipped (no `DEPLOY_HOST`).

Part IV environment notes: start Docker with `dockerd > /tmp/dockerd.log 2>&1 &`. Containers can't reach the
internet through the agent proxy by themselves: sessions build `workshop/rust-builder:1.97` from
`rust/book3/ch20/session/agent-proxy.Dockerfile` (the proxy's CA + `HTTPS_PROXY`) and build with
`--build-arg BUILDER=… --network host`. Debian's apt mirrors are blocked, hence distroless and no `apt-get` in
images. The Docker build cache grows past 30 GB: `docker builder prune -af`. Ch. 23's load numbers aren't a
replayed session (`rust/book3/ch23/measure.sh`), nor is ch. 24's CI timing (`rust/book3/ch24/ci-timings.sh`).

Part III in short: the back office keeps the shop's books in Postgres. Migrations 0003–0008: the ledger (balanced
and append-only by triggers), the tills' documents, inventory, period locks, withholding certificates, the audit
trail. Modules `ledger`, `posting`, `inventory`, `reports` (shared with the web app's `/reports` page), `taxes`,
`books`, `audit`. Tax points not confirmed are CPA questions 9 and 12–18 in `docs/pos-reference.md`.
Part IV notes from Part III: run the server with a database role that can't disable triggers or alter tables
(ch. 14 and 19 promise it), keep the audit trail's head hash outside the database (ch. 19), and the server needs
`BACK_OFFICE_SITE` and cargo-leptos's `target/site` (ch. 11).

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
- `rust_outputs.py --check`: Book 3 reproduces after Part IV (2026-12-17; needs dockerd and ~40 GB free for ch. 20–24's
  image builds), except `ch08-wasm`, which lists installed targets: ch. 20 adds `x86_64-unknown-linux-musl`, and the
  saved output is kept as a reader at ch. 8 sees it. Earlier: Book 2 after Part II. Book 1's
  `ch01-install-check` differs on a machine with the wasm32 target installed (`rustup component list --installed`
  adds `rust-std-wasm32-unknown-unknown`); the saved output is kept as a fresh install shows it.
- Disk: `rust/target` grows past 50 GB; `rm -rf rust/target` is always safe.

## 5. Gotchas learned the hard way

- Only `main` can be pushed (tags get HTTP 403): that's why chapters use committed snapshots, not git tags.
- An open old PR (jepzman/oni-alien#73) has `main` as its head, so pushes also start `pull_request` runs, which
  cancel each other; check the `push` run.
- GitHub's Actions cache is 10 GB per repository, shared by every workflow. The Back office image job's Docker layers
  (`type=gha,mode=max`, Book 3 ch. 24) can evict the Pages workflow's PDF cache when `Cargo.lock` changes; a cold
  render of every PDF takes ~27 min, so the PDF step's timeout is 50 min (it was 30, and timed out on 2026-12-18).
- The Pages artifact is ~1.3 GB (over GitHub's 1 GB guidance); `deploy-pages` sometimes needs more than its default
  10 minutes, so `pages.yml` gives it 30. If it still times out, re-run the deploy job, or shrink the site.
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
