# Plan: Series 7 · The Rust Workshop

Status **2026-12-15**: **approved, nothing written yet.** The owner asked for a new series for learning Rust and building
with it for the desktop and the web. Owner decisions (2026-12-15): four books, handbook chapters, Tauri + Leptos, and
**no story: the running example is a fully working point-of-sale (POS) system** (§4). Still open: §8, decisions 6–8. Each book gets its own `docs/HANDOFF-rust-<n>-<key>.md` when writing starts.

## 1. What the series is

A course, not a reference: a reader who has programmed before (any language) but never written Rust finishes able to
**build, test and ship** a Rust app as a desktop program and as a web app, and to share one core library between them.

| | Handbooks (Series 3) | **The Rust Workshop (Series 7)** |
| --- | --- | --- |
| Unit | a chapter, 30–60 minutes | a chapter, 30–60 minutes, **plus a step of one app you build** |
| Goal | competence in a topic | competence **and a working app** at the end of every book |
| Code | labs, some not run (Terraform, EKS) | **every listing compiles and its tests pass**: Rust and cargo run in this environment |
| Story | Stagedoor / Larder | **no story**: one real POS system that grows book by book (§4) |

Why a series of its own and not Handbook 9: four books that share one codebase, a workshop look (§6) and its own tile
on the bookcase. It reuses the handbook machinery (`scripts/build_handbooks.py`, `book.css` blocks, generated glossary
and answers), so the build cost is mostly configuration.

## 2. The four books

| Book | Title (working) | Chapters | Ends with |
| --- | --- | --- | --- |
| 1 | **Rust from the Ground Up** | ~20 | the POS core library (catalogue, cart, tax, payments, stock) and a `pos` command-line tool, tested |
| 2 | **Rust on the Desktop** | ~16 | the till: a Tauri desktop app with barcode scanning, receipts and offline sales, packaged for three systems |
| 3 | **Rust on the Web** | ~18 | the back office: an Axum API and a Leptos web app for products, stores, staff and reports, deployed |
| 4 | **One Core, Every Screen** | ~10 | the capstone: tills sync with the server, one workspace, one CI pipeline |

### Book 1 · Rust from the Ground Up

| Part | Chapters |
| --- | --- |
| I · First steps | 1 Why Rust, and installing it (rustup, cargo, editor) · 2 Values, types and functions · 3 Control flow and pattern matching · 4 Structs, enums and methods |
| II · Ownership | 5 Ownership and moves · 6 Borrowing and references · 7 Lifetimes without fear · 8 Strings, slices and collections |
| III · Abstractions | 9 Error handling (`Result`, `?`, thiserror, anyhow) · 10 Traits · 11 Generics · 12 Closures and iterators · 13 Smart pointers (`Box`, `Rc`, `RefCell`, `Arc`) |
| IV · Real projects | 14 Modules, crates and workspaces · 15 Testing (unit, integration, doc tests, property tests) · 16 A command-line tool (clap, serde, files) · 17 Concurrency with threads and channels |
| V · Async and beyond | 18 Async Rust and Tokio · 19 Talking to a database (SQLite with sqlx) · 20 Performance, unsafe and the FFI, honestly |
| Appendices | A Rust for JS/TS, Python, Java and C# programmers · B Reading compiler errors · C Toolchain and editor setup · D Glossary (generated) · E Answers (generated) |

### Book 2 · Rust on the Desktop

| Part | Chapters |
| --- | --- |
| I · Choosing | 1 How desktop GUIs work (event loop, retained vs immediate mode, web view) · 2 The landscape: Tauri, egui, iced, Slint, gtk-rs, compared on one screen |
| II · Tauri (main path) | 3 A first Tauri 2 app · 4 Commands: calling Rust from the UI · 5 State, events and background work · 6 Files, dialogs, tray and menus · 7 Local data (SQLite) and settings · 8 Security: capabilities and the IPC boundary |
| III · Native Rust UI | 9 egui: a tool window in 200 lines · 10 Slint or iced: a fully native screen · 11 When to choose which |
| IV · Shipping | 12 Icons, signing and notarising · 13 Installers for Windows, macOS and Linux · 14 Auto-update · 15 Crash reports and logs · 16 CI builds for three systems |

### Book 3 · Rust on the Web

| Part | Chapters |
| --- | --- |
| I · The server | 1 HTTP in Rust: Tokio, hyper and Axum · 2 Routing, extractors and JSON · 3 A database layer (Postgres with sqlx, migrations) · 4 Errors, validation and API design · 5 Sign-in, sessions and tokens · 6 Testing a web service · 7 Tracing and metrics |
| II · Rust in the browser | 8 WebAssembly: what it is and is not · 9 wasm-bindgen and calling JS · 10 Leptos: components and signals · 11 Server functions and full-stack Leptos · 12 Forms, routing and state · 13 When to keep a JS front end and only ship Wasm modules |
| III · Shipping | 14 Containers for Rust (small images, musl, cargo-chef) · 15 Deploying: a VM, a container platform, an edge Worker · 16 Configuration and secrets · 17 Load, profiling and tuning · 18 CI/CD for a Rust web app |

### Book 4 · One Core, Every Screen

1 A workspace with a shared core crate · 2 Keeping the core free of I/O (ports and adapters, as in Series 1 Vol. 8) ·
3 Sync: offline first on the desktop, online on the web · 4 One test suite for three front ends · 5 Versioning and
releases · 6 Sharing types with TypeScript (ts-rs / specta) · 7 Mobile, briefly (Tauri mobile) · 8 Performance budget
across targets · 9 One CI pipeline · 10 Capstone review: what you built, what to do next.

## 3. Shape of a chapter

The handbook blocks (`docs/HANDOFF-handbooks.md` §2): opener, chapter card, numbered sections, side notes, key idea,
watch out, figures, tables, summary, key terms, quiz with answers. Rust adds four:

| Block | Class | Use |
| --- | --- | --- |
| The compiler says | `.box-compiler` | a real `rustc` error, pasted from a run, and how to read it. Rust is learned by arguing with the compiler; show the argument |
| Coming from… | `.box-from` | the same idea in JS/TS, Python, Java or C#, side by side (one or two per chapter) |
| Build step | `.box-build` | replaces the lab: the next commit of the workshop app, with the files to change and `cargo test` output |
| Borrow diagram | figure | stack/heap boxes and arrows for ownership, moves and borrows (a reusable SVG helper) |

Code listings show a file path and are taken from a real crate in the repository (§5), never typed into the HTML by hand.

## 4. The running example: a working POS system (owner, 2026-12-15)

No story and no cast. Every chapter adds to one real, working **point-of-sale system** that a small shop could use.
Working name **Tillpoint** (crates `pos-core`, `pos-cli`, `pos-till`, `pos-server`, `pos-web`; name to confirm).
"Fully working" means it handles the parts real shops trip over, and each has tests:

| Area | What it does | Book |
| --- | --- | --- |
| Money | integer minor units (cents), one `Money` type, rounding rules, no floats anywhere | 1 |
| Catalogue | products, variants, barcodes (EAN-13 check digit), categories, prices per store | 1, 3 |
| Cart and pricing | line items, quantity and weighed items, discounts (line, basket, percentage, fixed), promotions | 1 |
| Tax | VAT/sales tax per product rate, tax-inclusive and tax-exclusive prices, per-rate totals on the receipt | 1 |
| Payments | cash with change, card (a simulated terminal behind a trait), split tender, refunds and voids | 1, 2 |
| Stock | stock per store, movements (sale, refund, receive, adjust), low-stock alerts | 1, 3 |
| Receipts | plain-text and ESC/POS printer output, PDF/email copy, receipt numbers without gaps | 1, 2 |
| Shifts | cashier sign-in with PIN, cash drawer float, X report (mid-shift) and Z report (end of day) | 2 |
| Till hardware | barcode scanner (keyboard wedge), receipt printer, cash drawer kick; simulated when absent | 2 |
| Offline | the till keeps selling without the network and queues sales | 2, 4 |
| Back office | products, prices, stores, staff and roles, sales and stock reports, CSV import/export | 3 |
| Audit | every sale, refund, void and price change is an append-only event | 1, 3 |
| Sync | tills push sales and pull catalogue changes; conflict rules; idempotent upload | 4 |

Card payments are simulated (no real payment provider, no card data stored); Book 2 says so and shows where a real
terminal SDK would plug in. Example data: a small café-and-shop with two stores, about 60 products and three VAT rates,
in `rust/fixtures/`. Facts the chapters rely on (prices, rates, store names) live in `docs/pos-reference.md`, in place
of a casebook.

## 5. Code lives in the repository

- `rust/` at the repository root: one Cargo workspace (`pos-core`, `pos-cli`, `pos-till`, `pos-server`, `pos-web`).
- Every build step is a **git tag** or a numbered folder (`rust/steps/b1-ch05/`), so readers can check out any chapter's
  state. To decide: tags keep the tree small, folders are easier to browse on GitHub (§8, decision 5).
- The build pulls listings from these files by marker comments (`// ANCHOR: name` … `// ANCHOR_END: name`, the mdBook
  convention), so the book can never drift from code that compiles.
- CI: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` on the workspace, in the Pages workflow or its own
  workflow.

## 6. Look

A **workshop manual**: warm off-white paper, rust-orange accent (`#B7410E`) with steel grey and a blueprint blue for
diagrams, headings in a condensed industrial face (Archivo Narrow), body Literata, code JetBrains Mono. Each book
cover is a different metal plate (iron, copper, brass, steel). Same reading column, margin notes, light and dark,
A4 print and PDFs as the handbooks.

## 7. What runs here (checked 2026-12-15)

| Tool | Here? | Note |
| --- | --- | --- |
| rustc / cargo 1.97, clippy, rustfmt, rust-analyzer | yes | Book 1 and the core of every book compile and test here |
| crates.io, static.rust-lang.org | reachable | dependencies and `rustup target add wasm32-unknown-unknown` |
| Tauri system libraries (WebKitGTK, GTK 3) | not in the apt index yet | try `apt-get update`; if missing, Book 2's Tauri apps are built in CI and said so |
| Xvfb | in apt | headless screenshots of egui / Slint windows |
| Windows / macOS builds | no | GitHub Actions runners; signing needs the owner's certificates (or is shown, not run) |

Rule carried over: anything not run is said plainly in the handoff, never presented as tested.

## 8. Decisions

Made by the owner on 2026-12-15:

1. **Scope**: four books, as in §2.
2. **Format**: handbook-style chapters.
3. **Desktop**: Tauri 2 as the main path (egui and Slint/iced compared in Part III).
4. **Web front end**: Leptos, with Axum on the server.
5. **Running example**: no story; a fully working POS system (§4).

Still open (proposed defaults in brackets):

6. **Code layout**: [`rust/` workspace with a git tag per build step] or a folder per step.
7. **Order**: [Book 1 first, with a sample chapter for a look and voice check: ch. 5 Ownership and moves, using the cart].
8. **Name**: [Tillpoint] for the POS system.

## 9. Next steps

1. Outline file `content/rust/<book>/book.py` (handbook format) and register it; tile on the bookcase (`series` in
   `render_landing()`), cover CSS, `theme-rust` in `book.css` or a new `rust.css`.
2. `rust/` workspace with `pos-core`, `docs/pos-reference.md` and CI checks; the listing extractor in the build.
3. Sample chapter; owner review; then Book 1 part by part, with the per-part checks from the handbooks
   (unique ids, links, figures at 1280 px and 375 px, light and dark, print).
