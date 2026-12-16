# The Rust Workshop: the POS system

The working point-of-sale system that Series 7 (*The Rust Workshop*, plan in `docs/PLAN-rust.md`) builds chapter by
chapter. Philippine pesos, VAT and BIR invoicing; rules and sources in `docs/pos-reference.md`.

**A teaching system, not BIR-accredited.** Don't use it for real sales: a POS must be registered with the BIR, and
several invoice rules are still marked "to verify" in the reference.

| Crate | What |
| --- | --- |
| `pos-core` | money in centavos (with exact parsing), tax rules as dated data, the invoice (checks, serial numbers, VAT breakdown, senior citizen / PWD discount) and its printed layout, and a double-entry ledger. No I/O, no dependencies |
| `pos-cli` | the `pos` command |
| `book1/chNN` | Book 1's chapter crates: examples, tests, and `broken/` files that must not compile (Part VI's test the real `pos-core`) |
| `pos-till-logic` | the till's state and logic (catalogue, cart, checkout, the views), shared by every till screen (Book 2) |
| `pos-till` | the till as a Tauri desktop app: Svelte page in `ui/`, SQLite, ESC/POS printer (Book 2, Part II). Not a default member: `npm ci && npm run build` in `ui/` first, then `-p pos-till` |
| `pos-till-egui` | the same till screen in egui (Book 2, ch. 9). Not a default member |
| `pos-till-slint` | the same till screen in Slint (Book 2, ch. 10), under Slint's royalty-free licence. Not a default member |
| `back-office` | Book 3's server and web app: Axum, Postgres (sqlx), sign-in, telemetry (feature `ssr`, the default); from ch. 10 a Leptos web app in `src/web/`; from ch. 11 full-stack: `cargo leptos build` (in `crates/back-office`) builds the server with `ssr` and the library for wasm32 with `hydrate` into `target/site`; run the server with `BACK_OFFICE_SITE` pointing there. Pages, server functions (`/api/*`) and `/pkg` are served by the same Axum app as the API |
| `book3/ch01`, `ch08`, `ch09`, `ch13` | Book 3's chapter crates: one HTTP answer three ways (ch. 1); `pos-core` in a WebAssembly module with no glue, loaded by `js/run.mjs` (ch. 8; `--target wasm32-unknown-unknown`, `--profile wasm-small`); the price breakdown through wasm-bindgen, tests in Node, and a price page built with `trunk` (ch. 9); `pos-core`'s price rules as a module for a TypeScript page built with Vite in `web/` (ch. 13; `npm ci` there, glue generated into `web/pkg`) |
| `book2/chNN` | Book 2's per-chapter copies of the till (`snapshot/`, `crates/`) and terminal sessions |

```bash
cargo test
```

```bash
cargo run -p pos-cli -- invoice --senior
```

```bash
cargo run -p pos-cli -- invoice --business --width 32
```

Options: `--width 32|42|48` (58 mm or 80 mm paper), `--senior` (senior citizen discount), `--business` (a business
buyer with a sale over ₱1,000), `--non-vat` (a non-VAT seller), `--journal` (the sale's double-entry journal entry).

Checks before a commit: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and from the
repository root `python3 scripts/rust_outputs.py --check` (the book's captured outputs; needs nightly with Miri).
