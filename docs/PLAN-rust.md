# Plan: Series 7 · The Rust Workshop

Status **2026-12-15**: **approved, nothing written yet.** The owner asked for a new series for learning Rust and building
with it for the desktop and the web. Owner decisions (2026-12-15): four books, handbook chapters, Tauri + Leptos, and
**no story: the running example is a fully working point-of-sale (POS) system** (§4), **with real double-entry
accounting and the Philippine (BIR) tax and invoicing rules** (§4a, added the same day). All decisions in §8 made (11: CPA consult on the "to verify" items only). Each book gets its own `docs/HANDOFF-rust-<n>-<key>.md` when writing starts.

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
| 1 | **Rust from the Ground Up** | ~24 | the POS core library (catalogue, cart, Philippine VAT and statutory discounts, payments, stock, a double-entry ledger) and a `pos` command-line tool, tested |
| 2 | **Rust on the Desktop** | ~21 | the till: a Tauri desktop app with barcode scanning, BIR-format invoices, X and Z readings, an electronic journal and offline sales, packaged for three systems |
| 3 | **Rust on the Web** | ~24 | the back office: an Axum API and a Leptos web app for products, stores, staff, the general ledger, tax returns data and reports, deployed |
| 4 | **One Core, Every Screen** | 14 | the capstone: tills sync with the server, one workspace, one CI pipeline |

### Book 1 · Rust from the Ground Up

| Part | Chapters |
| --- | --- |
| I · First steps | 1 Why Rust, and installing it (rustup, cargo, editor) · 2 Values, types and functions · 3 Control flow and pattern matching · 4 Structs, enums and methods |
| II · Ownership | 5 Ownership and moves · 6 Borrowing and references · 7 Lifetimes without fear · 8 Strings, slices and collections |
| III · Abstractions | 9 Error handling (`Result`, `?`, thiserror, anyhow) · 10 Traits · 11 Generics · 12 Closures and iterators · 13 Smart pointers (`Box`, `Rc`, `RefCell`, `Arc`) |
| IV · Real projects | 14 Modules, crates and workspaces · 15 Testing (unit, integration, doc tests, property tests) · 16 A command-line tool (clap, serde, files) · 17 Concurrency with threads and channels |
| V · Async and beyond | 18 Async Rust and Tokio · 19 Talking to a database (SQLite with sqlx) · 20 Performance, unsafe and the FFI, honestly |
| VI · Real rules in types | 21 Money: centavos, rounding and why floats lose pesos · 22 Philippine VAT in the type system: VATable, VAT-exempt and zero-rated sales, VAT-inclusive prices · 23 Statutory discounts: senior citizen, PWD, solo parent and athlete, and how they interact with VAT · 24 Double-entry bookkeeping in types: accounts, journal entries that must balance, a ledger that can't be edited |
| Appendices | A Rust for JS/TS, Python, Java and C# programmers · B Reading compiler errors · C Toolchain and editor setup · D Glossary (generated) · E Answers (generated) |

### Book 2 · Rust on the Desktop

| Part | Chapters |
| --- | --- |
| I · Choosing | 1 How desktop GUIs work (event loop, retained vs immediate mode, web view) · 2 The landscape: Tauri, egui, iced, Slint, gtk-rs, compared on one screen |
| II · Tauri (main path) | 3 A first Tauri 2 app · 4 Commands: calling Rust from the UI · 5 State, events and background work · 6 Files, dialogs, tray and menus · 7 Local data (SQLite) and settings · 8 Security: capabilities and the IPC boundary |
| III · Native Rust UI | 9 egui: a tool window in 200 lines · 10 Slint or iced: a fully native screen · 11 When to choose which |
| IV · A BIR-ready till | 12 The invoice: what the BIR requires on it, VAT breakdown lines, buyer details at ₱1,000 and over · 13 Serial numbers that never skip or repeat; voids and returns · 14 X and Z readings, the accumulated grand total and resets · 15 The electronic journal and keeping five years of it · 16 Registering a POS: machine identification, the acknowledgement certificate, and what a software vendor needs (described, not done) |
| V · Shipping | 17 Icons, signing and notarising · 18 Installers for Windows, macOS and Linux · 19 Auto-update · 20 Crash reports and logs · 21 CI builds for three systems |

### Book 3 · Rust on the Web

| Part | Chapters |
| --- | --- |
| I · The server | 1 HTTP in Rust: Tokio, hyper and Axum · 2 Routing, extractors and JSON · 3 A database layer (Postgres with sqlx, migrations) · 4 Errors, validation and API design · 5 Sign-in, sessions and tokens · 6 Testing a web service · 7 Tracing and metrics |
| II · Rust in the browser | 8 WebAssembly: what it is and is not · 9 wasm-bindgen and calling JS · 10 Leptos: components and signals · 11 Server functions and full-stack Leptos · 12 Forms, routing and state · 13 When to keep a JS front end and only ship Wasm modules |
| III · The books | 14 Chart of accounts and the general ledger · 15 Posting the till: sales, refunds, discounts, cash over and short, card settlements · 16 Inventory and cost of goods sold (weighted average) · 17 Closing a period: trial balance, income statement, balance sheet · 18 Tax returns data: quarterly VAT (2550Q) or percentage tax (2551Q), the summary list of sales, withholding certificates received · 19 Books of accounts, exports for the accountant, and the audit trail |
| IV · Shipping | 20 Containers for Rust (small images, musl, cargo-chef) · 21 Deploying: a VM, a container platform, an edge Worker · 22 Configuration and secrets · 23 Load, profiling and tuning · 24 CI/CD for a Rust web app |

### Book 4 · One Core, Every Screen

**Outlined 2026-12-18** in `content/rust/one-core/book.py` (14 chapters, four parts; no chapter written yet). The
first sketch (11 chapters, below) was reworked against what Books 2 and 3 actually built:

| Part | Chapters |
| --- | --- |
| I · One core | 1 Three programs, one workspace · 2 Keeping the core free of I/O (ports and adapters; link Series 1 Vol. 8, `../../inside-app/notes/ports-adapters.html`) · 3 One wire format (a `pos-protocol` crate, golden JSON files, ts-rs for the till's page) |
| II · Sync | 4 Offline first: the till's outbox · 5 Pulling the catalogue · 6 When the till and the server disagree · 7 The tills in the field (heartbeats, versions, Z readings and the head hash, crash reports with consent) · 8 Electronic invoicing (to verify; simulated endpoint, nothing sent to the BIR) |
| III · Every screen | 9 One test suite for three front ends · 10 Mobile, briefly (Tauri Android) · 11 A performance budget across targets |
| IV · One release | 12 Versioning and releases · 13 One CI pipeline · 14 What you built, and what's next |
| Appendices | A The sync protocol · B From teaching system to a shop's system · C Running the whole system · D Glossary · E Answers |

Why the changes: "Sharing types with TypeScript" is no longer a chapter, because the till has used ts-rs since Book 2
ch. 4; it is part of ch. 3. "Sync" became four chapters (4–7), because Books 2 and 3 promised several pieces of it:
sales sync (Book 2 ch. 6, Book 3 ch. 15, which built the receiving side, idempotent by till and invoice number), the
till's CSP `connect-src` (Book 2 ch. 8), request ids from the till (Book 3 ch. 7), the e-journal's head hash on a
server (Book 2 ch. 15) and crash reports with consent (Book 2 ch. 20). Releases and CI got a part of their own.

Before ch. 1: `scripts/rust_snapshot.py` needs a book4 mode that snapshots several crates per chapter (the new
`pos-protocol` and `pos-sync`, the till, the back office, pos-core), and `rust_outputs.py` a matching workspace
copy. Ch. 8 needs the BIR's e-invoicing rules checked first (RR 11-2025, RR 26-2025 in §4a): CPA/BIR questions go in
`docs/pos-reference.md`. Ch. 10 needs the Android SDK, which this environment can't download (dl.google.com isn't
allowed): build it on a GitHub runner, which has the SDK.

The first sketch, kept for reference: 1 A workspace with a shared core crate · 2 Keeping the core free of I/O ·
3 Sync: offline first on the desktop, online on the web · 4 One test suite for three front ends · 5 Versioning and
releases · 6 Sharing types with TypeScript (ts-rs / specta) · 7 Mobile, briefly (Tauri mobile) · 8 Performance budget
across targets · 9 One CI pipeline · 10 Electronic invoicing · 11 Capstone review.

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
| Philippine tax | VAT 12% with VATable, exempt and zero-rated lines; non-VAT shops on percentage tax; statutory discounts; tax rules as data with an effective date | 1, 2 |
| BIR invoicing | invoice layout and wording, gap-free serials per machine, X and Z readings, accumulated grand total, electronic journal | 2 |
| Accounting | double-entry general ledger, chart of accounts, automatic postings from the till, inventory at weighted average cost, period close, trial balance, income statement, balance sheet | 1, 3 |
| Tax reports | the figures for quarterly VAT or percentage tax returns, summary list of sales, sales books; exports for the accountant | 3 |

Card payments are simulated (no real payment provider, no card data stored); Book 2 says so and shows where a real
terminal SDK would plug in. Example data: a small café-and-shop with two stores, about 60 products and three VAT rates,
in `rust/fixtures/`, priced in pesos. Facts the chapters rely on (prices, rates, store names, tax rules and their
sources) live in `docs/pos-reference.md`, in place of a casebook.

## 4a. Accounting and Philippine tax (owner, 2026-12-15)

The owner asked for **real accounting and the Philippine tax requirements**. The money is pesos and centavos, the
jurisdiction is the Philippines (BIR), and the books are proper double entry.

**How it is built.** Tax rules are **data with an effective date**, not constants in code (`TaxRule { from, to, … }`),
because they change: VAT labels changed for a year under RR 9-2025, and invoicing deadlines moved twice in 2024–25.
The core computes a sale once; the invoice, the Z reading, the ledger postings and the tax reports all read that same
result, so they can't disagree. Every posting is an immutable journal entry whose debits equal its credits (checked by
the type system and by property tests); corrections are reversing entries, never edits.

**What the app covers** (each to be checked against the BIR's own text before its chapter is written):

| Rule | What the app does | Source to check |
| --- | --- | --- |
| VAT at 12%; VAT-registered vs non-VAT (percentage tax, 3%) | a shop is set up as one or the other; the invoice and reports follow | Tax Code (NIRC) §106–109, §116; registration threshold ₱3,000,000 |
| Invoices replace official receipts for sales of goods and services | prints "Invoice" (never "Official Receipt"), with the VAT breakdown: VATable sales, VAT amount, VAT-exempt, zero-rated, total | RA 11976 (Ease of Paying Taxes Act), RR 7-2024, RR 11-2024 |
| An invoice for each sale of ₱500 or more; smaller sales may go on a daily summary invoice | the till enforces it | NIRC §237 as amended by EOPT |
| Buyer's name, address and TIN on the invoice for B2B sales of ₱1,000 or more | the till asks for them | RR 7-2024 |
| Senior citizen and PWD: 20% discount and VAT exemption on covered goods and services; solo parent and national athlete discounts | discount rules with ID capture, the VAT-exempt base, and the report the shop needs to claim the discount as a deduction | RA 9994, RA 10754, RA 11861, RA 10699, RR 7-2010, RR 5-2017 |
| POS machines must be registered; each has a machine identification number; Z readings, an accumulated grand total and an electronic journal | X/Z readings, a non-resettable grand total, a reset counter, an append-only e-journal | RR 11-2004, RMO 24-2023, RMC 72-2025 |
| POS invoices count as paper invoices unless the system can send sales data electronically; e-invoicing for POS users deferred | an export in the shape of the e-invoicing data, ready for when it applies | RR 11-2025, RR 26-2025 |
| Books and records kept for five years | retention settings and exports | NIRC §235 as amended by EOPT |

**Honest limits, stated in the books.** A POS used for real sales must be **registered with the BIR**, and software
sold to others needs accreditation; this app is a teaching system that follows the rules but is **not accredited**.
Book 2 shows what registration involves; the reader does not do it. Rules are checked as of the writing date and every
tax chapter carries that date and its sources; a freshness check is due every six months. The books are not tax
advice: a CPA should check the reader's own set-up. Withholding (EWT received on B2B sales, Form 2307) is recorded, not
calculated; payroll is out of scope.

Sources read while planning (law-firm and BIR summaries; re-check the BIR text when writing):
[RR 11-2025 (BIR)](https://bir-cdn.bir.gov.ph/BIR/pdf/RR%2011-2025.pdf) ·
[RMO 24-2023 digest (BIR)](https://bir-cdn.bir.gov.ph/local/pdf/RMO%20No.%2024-2023%20Digest%20FINAL.pdf) ·
[Grant Thornton on RR 7-2024](https://www.grantthornton.com.ph/insights/articles-and-updates1/lets-talk-tax/clarification-for-compliance-with-invoicing-requirements-bir-rr-no-7-2024/) ·
[KPMG on registration and invoicing](https://kpmg.com/ph/en/home/insights/2024/07/compliance-an-update-to-registration-procedures-and-invoicing-requirements.html) ·
[Forvis Mazars on EOPT invoicing](https://www.forvismazars.com/ph/en/insights/tax-alerts/ease-of-paying-taxes-act/vat-invoicing-requirements-eopt-act) ·
[Reyes Tacandong on RR 11-2025](https://www.reyestacandong.com/bir-issuances-rr-no-11-2025/) ·
[Reyes Tacandong on RR 9-2025](https://www.reyestacandong.com/bir-issuances-rr-no-9-2025/).
Not yet confirmed: whether the e-invoicing deadline for POS users really is 31 Dec 2026 (one vendor guide says so;
another source says it waits for separate regulations); the exact Z-reading and e-journal fields in force today.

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

Accepted by the owner on 2026-12-15 (the proposed defaults):

6. **Code layout**: `rust/` workspace, a git tag per build step.
7. **Order**: Book 1 first; sample chapter ch. 5 Ownership and moves, using the cart.
8. **Name**: Tillpoint.
9. **Accounting**: parts inside Books 1–3, no fifth book.
10. **Jurisdiction**: Philippines only, tax rules as data.

11. **Review of the tax and accounting content** (owner, 2026-12-15: option c). Every rule cites its source and is
    marked "to verify" until checked against the BIR's own text; the books say plainly they are not tax advice. A
    Philippine CPA is consulted **only on the items still marked "to verify"** in `docs/pos-reference.md`, as one
    short consult with that list, before the tax chapters are published. The questions for the CPA are kept in
    `docs/pos-reference.md` §4.

## 8a. Built so far

- **2026-12-15: the mandatory invoice** (`rust/crates/pos-core`, `pos-cli`): money in centavos, tax rules as data,
  TIN with branch code, gap-free serial numbers (a rejected sale never uses a number), the VAT breakdown, senior
  citizen and PWD discounts, the ₱1,000 business-buyer check, and the printed layout for 32-, 42- and 48-column receipt
  printers. 17 tests (unit, integration, doc). Run `cargo run -p pos-cli -- invoice --senior`. Field-by-field status:
  `docs/pos-reference.md` §1. Not yet: the ₱500 daily summary invoice, X/Z readings and the e-journal (Book 2).
- **2026-12-15: sample chapter, Book 1 ch. 5 Ownership and moves** (`content/rust/ground-up/05-ownership.html`, live at
  `/rust/ground-up/05-ownership.html`; on the landing page as the **Rust Workshop** tile, `#rust`). Code in
  `rust/book1/ch05` (crate `b1-ch05`: examples, a `compile_fail` doc test, and `broken/*.rs` files that must not compile).
  Approved by the owner on 2026-12-15 ("approve and continue").
- **2026-12-15: Book 1 Part I, chapters 1–4** (Why Rust and installing it; Values, types and functions; Control flow
  and pattern matching; Structs, enums and methods), crates `rust/book1/ch01`–`ch04`. Book 1 now has chapters 1–5.
  Checked: unique ids across `all.html`, internal links, anchors and SVG markers; no page overflow at 1280 px and
  375 px, light and dark; nothing clipped in print.
- **2026-12-15: Book 1 chapters 6–8** (Borrowing and references; Lifetimes without fear; Strings, slices and
  collections), crates `rust/book1/ch06`–`ch08`. **Parts I and II are complete: chapters 1–8.** Same checks as
  above, all passing; 34 tests in the workspace.
- **2026-12-15: Book 1 Part III, chapters 9–13** (Error handling; Traits; Generics; Closures and iterators; Smart
  pointers), crates `rust/book1/ch09`–`ch13`. **Book 1 now has chapters 1–13 (Parts I–III).** First external crates:
  `thiserror` 2 and `anyhow` 1, declared once in `[workspace.dependencies]` of `rust/Cargo.toml`. Same checks, all
  passing; 47 tests in the workspace.
- **2026-12-15: Book 1 Part IV, chapters 14–17** (Modules, crates and workspaces; Testing; A command-line tool;
  Concurrency with threads and channels), crates `rust/book1/ch14`–`ch17`. **Book 1 now has chapters 1–17
  (Parts I–IV).** New workspace dependencies: `proptest` (dev), `clap` (derive), `serde` (derive), `serde_json`, `csv`.
  Chapter 16's teaching tool is called `till` (the binary name `pos` belongs to `crates/pos-cli`); its sessions build
  it and put it on the session's PATH (`$WORKSHOP_RUST`, `bin/`). Exit codes: 0 success, 1 failure, 2 wrong usage.
  61 tests in the workspace.
- **2026-12-15: Book 1 Part V, chapters 18–20** (Async Rust and Tokio; Talking to a database; Performance, unsafe
  and the FFI), crates `rust/book1/ch18`–`ch20`. **Book 1 now has chapters 1–20 (Parts I–V).** New workspace
  dependencies: `tokio` (rt-multi-thread, macros, time, sync; `test-util` in dev), `sqlx` 0.9 (sqlite,
  runtime-tokio, macros, migrate: it compiles SQLite from C, so the first build is slow). Chapter 19 uses runtime
  queries, not `query!` macros (those need a database or `cargo sqlx prepare` at build time); Book 3 switches.
  Chapter 20's speed example runs with `--release` (a `// run: --release` line); its timings vary per run and the
  check ignores them. **`scripts/rust_outputs.py` now needs the nightly toolchain with Miri** for chapter 20's
  session: `rustup toolchain install nightly --profile minimal --component miri,rust-src`. 68 tests in the
  workspace.
- **2026-12-15: Book 1 Part VI, chapters 21–24** (Money; Philippine VAT in the type system; Statutory discounts;
  Double-entry bookkeeping in types). **All 24 chapters of Book 1 are written; appendices A–C are not** (D and E
  are generated). These chapters quote the real core (`rust/crates/pos-core`) rather than chapter copies; crates
  `rust/book1/ch21`–`ch24` hold their examples and property tests against it. Core changes: `Money::parse` (no
  floats), overflow-checked `times` and `checked_add`, `RuleBook` (tax rules chosen by date), per-kind discount rates
  (`senior_citizen_percent`, `pwd_percent`, `discount_percent(kind)`), a new `ledger` module (accounts, balanced-by-
  construction `JournalEntry`, append-only `Ledger` with reversals and a trial balance, `sale_entry` from an invoice),
  a `sample` module (the made-up shop), and `pos invoice --journal`. Solo parent and athlete discounts are
  deliberately not built until confirmed. `docs/pos-reference.md` gained §2a (the books) and CPA questions 9–10.
  77 tests in the workspace.
- **2026-12-15: appendices A–C written; Book 1 is complete** (24 chapters, appendices A–E; D and E generated).
  Appendix B's error table was cross-checked against every error code actually captured. Hand-written appendices
  can use `{{listing}}` and `{{output}}` too. Deployed on the owner's request. **Next: Book 2, Rust on the Desktop**
  (Tauri; check first whether WebKitGTK can be installed in the build session, see §7), and the accountant's
  answers to the questions in `docs/pos-reference.md` §4.
- **2026-12-15: Book 2 started** (owner: "start Book 2"; then "finish as much as we can tonight"). Owner decision:
  the till's screen is **TypeScript with a framework**; chosen: **Svelte 5 + TypeScript + Vite** (Tauri's own
  template; say if React is wanted). Tauri 2.13 (3.0 is alpha), WebKitGTK 2.52 installed from Ubuntu 24.04 in the
  build session, plus Xvfb, xdotool and ImageMagick for real screenshots (`rust/crates/pos-till/screenshots.sh`).
  The till is `rust/crates/pos-till` (workspace member, **not** a default member: it needs `npm run build` in `ui/`
  first). Code per chapter: **committed snapshots** in `rust/book2/chNN/snapshot/` (`scripts/rust_snapshot.py`),
  because tags can't be pushed from the build session (HTTP 403 on refs/tags). Book 2 outline: 21 chapters, five
  parts (`content/rust/desktop/book.py`); Part II restructured: ch. 6 local data, ch. 7 till hardware.
- `scripts/rust_outputs.py` also replays `session/*.sh` terminal sessions (`! ` = expected to fail, `@ ` = hidden
  setup), and its `--check` ignores timings, thread ids and the order of parallel test lines.
  `{{output name lines=N}}` shows only the first N lines of a long error.
- Book 2 sessions run against the chapter's own snapshot: `rust_outputs.py` builds a temporary workspace in which
  `crates/pos-till` is `rust/book2/chNN/snapshot` (other crates linked, builds share `rust/target`), so ch. 3's
  `cargo test` shows ch. 3's two tests, not today's eighteen. Take the snapshot **before** capturing outputs.
- Ch. 7 (hardware) wrote ESC/POS bytes and a `Printer` trait; **no physical printer was tested** (the chapter says
  so). CPA question 11 added: must a reprinted receipt be marked or recorded? The till doesn't reprint until answered.
- Ch. 8 (security): the till's commands are declared in `build.rs` (`AppManifest::commands`), so each needs an
  `allow-…` grant; the capability is narrowed from `core:default` to two event permissions plus the till's commands.
  `tauri` with the `test` feature is a dev-dependency for the refusal test. `permissions/autogenerated` is ignored.
- Ch. 9 (egui): the till's logic moved to `crates/pos-till-logic` (`pub use pos_till_logic as till;` in pos-till;
  bindings unchanged). `crates/pos-till-egui` (eframe 0.38, Inter bundled under OFL, egui_kittest test). From ch. 9
  `rust_snapshot.py` also copies the other till crates to `rust/book2/chNN/crates/<name>/`, and listings/outputs use
  them. Correction made while writing: eframe 0.38 falls back to system fonts, so ₱ showed even without Inter.
- Ch. 10 (Slint 1.19): `crates/pos-till-slint`, markup in `ui/till.slint`, Inter + JetBrains Mono bundled (licences
  in `fonts/`), test via `i-slint-backend-testing = "=1.19.1"` (needs `with_debug_info` in debug builds). Uses the
  royalty-free licence (AboutSlint in an About popup); the chapter flags that a till *appliance* may be an embedded
  system needing Slint's commercial licence. Fixes found on the way: snapshot copies must get fresh mtimes (cargo
  reused another chapter's build script), session restores use `cp` not `mv`, and eframe's `system_fonts` feature
  is off (its fontique enables fontconfig's dlopen API, breaking Slint's fontique when both build together).
- Ch. 11 (choosing): `rust/book2/ch11/measure.sh` writes `out/ch11-measurements.txt` (not part of rust_outputs'
  --check: timings vary). Measured in the container with software rendering; the chapter says so. Decision: the
  till stays on Tauri (document-like screens in Part IV, web skills for Books 3–4, installed on PCs).
- Ch. 12 (invoice): `pos-till-logic::clock` (Philippine time from Unix time, no date crate; `TILL_CLOCK` fixes the
  clock for screenshots only), `BuyerInput` (business buyer's name/address/TIN; pos-core applies the ₱1,000 rule,
  still "to verify"), and a bug fix: `checkout` issues from a copy of the cart, so a refusal keeps it. Listings can
  now use `<!-- ANCHOR: x -->` in Svelte/HTML markup.
- Ch. 13 (serial numbers): `Store::begin_sale` (BEGIN IMMEDIATE, next number read inside; `NewSale` rolls back on
  drop), `checkout_numbered`/`restore` in the logic crate, voids in their own table (`0002_voids.sql`) with
  `void_invoice` (declared and granted), day totals count voids apart. Returns wait for CPA question 12. Page fix:
  the receipt panel scrolls (`min-height: 0`); before, long receipts pushed the buttons off screen.
- Ch. 14 (X and Z readings): `0003_readings.sql` stores each sale's breakdown and a `z_readings` table; periods
  are bounded by invoice numbers; `Store::x_reading` / `z_reading` (BEGIN IMMEDIATE); `readings::render`. Fields
  and the grand total's definition are "to verify" (pos-reference §2b, CPA question 13).
- Ch. 15 (e-journal, 2026-12-16; owner: "finish part 4"): `0004_journal.sql` (append-only by triggers),
  `journal.rs` (SHA-256 hash chain, length-prefixed fields; `verify`), written in the same transaction as each
  invoice, void and Z reading; Z readings print the head hash. Retention/export wait for CPA question 14.
- Ch. 16 (registration): described, not done; quotes `pos-core`'s `PosRegistration`/`SoftwareProvider` (new
  `registration` anchor) and lists what a real deployment still needs. **Part IV complete (2026-12-16).**
- Ch. 17 (icons, signing): Tauri CLI 2.13 as an npm dev-dependency in `ui/` (`ui/node_modules/.bin/tauri`);
  `icons/source.svg` → `tauri icon` (desktop files kept; copper outline added after the first icon vanished on dark).
  Signing described from Tauri's v2 docs, read from the tauri-docs GitHub repo (v2.tauri.app not reachable).
- Ch. 18 (installers): `bundle.active` on, targets all; deb/rpm/AppImage built and the deb installed in the
  container (`rust/book2/ch18/inspect.sh` saves the outputs; not part of --check). Found: Rust tauri was 2.11.6
  while npm @tauri-apps/api was 2.13 (resolver 3 held Rust back for `rust-version` 1.85); pos-till now declares
  1.92 and uses tauri 2.13.1. Before-commands no longer use `--prefix ui` (the CLI runs them in `ui/`).
  Disk: rust/target can reach 50+ GB from per-chapter builds; `rm -rf rust/target` and rerun if space runs out.
- Ch. 19 (auto-update): tauri-plugin-updater 2.12, used from Rust only (`check_update`, `install_update`);
  installs only with an empty cart and a closed day (`Store::day_closed`). The pubkey in tauri.conf.json is a
  **demonstration key whose private half was discarded**: the owner must generate their own pair for real releases
  (secret `TAURI_SIGNING_PRIVATE_KEY`). Signature test uses a fixture signed once with the demo key.
- Ch. 20 (logs, crashes): tauri-plugin-log (stdout + `logs/till.log`, 1 MB, keep 10); `diagnostics.rs`
  (privacy-safe `sale_line`, panic hook that writes `crash-*.txt` and exits, notice shown once); debug-only
  `TILL_PANIC_AFTER_SALE`. `screenshots.sh ch20` also writes out/ch20-till-log.txt and ch20-crash-report.txt
  (copied by hand from the output folder).
- Ch. 21 (CI): `.github/workflows/till.yml` (test matrix of three OSs, then installers; draft release on
  `till-v*` tags). Green on run 49759207052 after fixing two Windows-only test failures (CRLF on the signed fixture,
  the `http://tauri.localhost` origin) and empty signing secrets on macOS. Note: open PR jepzman/oni-alien#73 has
  `main` as its head, so pushes also start pull_request runs. Appendices A–C written. **Book 2 complete (2026-12-16).**
- **2026-12-16: Book 3 started** (owner: "start book 3 after appendix, write first chapter"). Outline in
  `content/rust/web/book.py` (24 chapters, four parts, as §Book 3). Cover `.book--rust3` (verdigris). Ch. 1 (HTTP):
  chapter crate `rust/book3/ch01` (lib with request-line parser and response builder; servers in `src/bin/`, not
  examples, because rust_outputs runs examples to completion); sessions start a server in the background, use curl
  and nc, and kill it. `--check` ignores HTTP `date:` headers. Next: ch. 2, where the back office becomes one app.
- Ch. 2 (routing): the back office is `rust/crates/back-office` (Axum 0.8; in-memory `Catalogue` behind
  `Arc<RwLock>` until ch. 3), snapshotted per chapter like the till: `rust_snapshot.py book3-chNN` (MAIN map:
  book2 → pos-till, book3 → back-office). Sessions start the server from `${CARGO_TARGET_DIR:-target}` (snapshot
  workspaces build into the shared target). API amounts are written without separators (`api_amount`).
- Ch. 3 (database): Postgres 16 (apt) with role `workshop`/`workshop` (CREATEDB needed by `#[sqlx::test]`),
  sqlx-cli 0.9.1 (`cargo install sqlx-cli --no-default-features --features postgres,rustls`). back-office uses
  `query!` macros; **after any query change run `cargo sqlx prepare -- --all-targets` in crates/back-office** (with
  DATABASE_URL pointing at a migrated database) and commit `.sqlx/`. DB tests are `#[ignore]`d; run them with
  `SQLX_OFFLINE=true DATABASE_URL=… cargo test -p back-office -- --include-ignored`. **`rust_outputs.py` now needs
  the local Postgres running** (`pg_ctlcluster 16 main start`) for Book 3's sessions.
- Ch. 4 (errors): `errors.rs` (`ApiError` → RFC 9457 problem details; `AppJson` reshapes Axum's rejections);
  validation collects every field; API under `/v1` with a JSON fallback. Ch. 5 (auth): migration 0002 (staff,
  sessions, till_tokens), `auth.rs` (Argon2id passwords, SHA-256-hashed random tokens, `Caller` extractor, roles),
  `back-office add-staff` / `new-till-token` commands. Sessions mask random tokens with sed.
- Ch. 6 (testing): fixtures in `src/fixtures/` (staff hash for "correct horse battery"), `tests/end_to_end.rs`
  (real port, reqwest with cookies), `.github/workflows/back-office.yml` (Postgres service, `prepare --check`,
  all tests; green first run). Ch. 7 (tracing): `telemetry.rs` (tracing-subscriber text/JSON, Prometheus metrics by
  route pattern via `route_layer`), tower-http request ids and trace spans, `/health`, `/metrics`.
  **Stopped after Book 3 ch. 7 (end of Part I) on the owner's request (2026-12-16).** Next: Part II (ch. 8, Wasm).
- **2026-12-16: Part II started** (owner: "Resume book 3", then "Stop before part 3": write chapters 8–13 only).
  Ch. 8 (Wasm): chapter crate `rust/book3/ch08` (`cdylib` + `rlib` on `pos-core`, `extern "C"` exports, a `shop.log`
  import compiled only on wasm32), `js/run.mjs` loads it in Node with the bare `WebAssembly` API. Needs
  `rustup target add wasm32-unknown-unknown` and `cargo install wasm-tools` (1.264). Workspace profile `wasm-small`
  (opt-level "s": "z" measured larger, 42 KB vs 31 KB). The native test reads `Cargo.toml` (tests run on Windows
  and macOS in till.yml, so no `/etc/...` paths).
- Ch. 9 (wasm-bindgen): chapter crate `rust/book3/ch09` (wasm-bindgen pinned `=0.2.130` to match
  `cargo install wasm-bindgen-cli --version 0.2.130`; trunk 0.22.2, which downloads wasm-opt on first build).
  `wasm-bindgen --target web` (the repo's root package.json is `"type": "module"`, so `--target nodejs`'s CommonJS
  fails under `rust/target`). `tests/in_node.rs` is `#![cfg(target_arch = "wasm32")]`, run with
  `wasm-bindgen-test-runner`. `session/page.sh` serves trunk's output (`Trunk.toml` writes to
  `rust/target/book3-ch09-dist`, no file hashes) and drives it with Playwright: **run rust_outputs with
  `CHROMIUM_PATH=/opt/pw-browsers/chromium`** here (the repo's node_modules Playwright wants another build).
- Ch. 10 (Leptos 0.8.23): back-office split by features: `ssr` (default; every server dependency optional) and
  `csr` (leptos/csr). Part I's lib.rs moved unchanged to `server.rs`; `lib.rs` gates modules; `FieldError` moved to
  `catalogue.rs` (errors re-exports it); `Product` derives Deserialize. `src/web/` (App, SignIn, Catalogue,
  ProductRow, PriceCheck; `api.rs` with gloo-net 0.6). back-office declares rust-version 1.92 and `leptos =
  "0.8.23"` (resolver 3 otherwise chose leptos 0.8.3, whose macros fail with current syn). trunk builds the
  `back-office` bin with `csr`, serves on 8080 and proxies `/v1` to 3000. Session `rust/book3/ch10/session/web-app.sh`
  + `rust/book3/ch10/drive.cjs` (Playwright; `SHOTS=content/rust/web/img` writes the two screenshots).
- Ch. 11 (full-stack, cargo-leptos 0.3.13, leptos_axum 0.8.10, leptos_router 0.8.17): features `ssr` (+ leptos/ssr,
  leptos_router/ssr, leptos_axum) and `hydrate` (+ wasm-bindgen =0.2.130); lib is `cdylib` + `rlib`;
  `[package.metadata.leptos]` (site in workspace `target/site`, lib-profile-release `wasm-small`). trunk files
  deleted. `server.rs::web_app` is the API router's `fallback_service` (leptos_routes_with_context with AppState in
  context, ServeDir for /pkg; `BACK_OFFICE_SITE` env, default `target/site`). `web/api.rs` = server functions with
  fixed endpoints (`/api/me` → fn `who_am_i`, because `#[server] fn me` generates a struct `Me`), `caller()` runs
  the Caller extractor on `Parts` from context, `refused()` sets the ApiError's status (`ApiError::status`/`detail`
  added). `auth::session_cookie`, `auth::session` now pub. Home route `SsrMode::Async` (out-of-order streaming
  shows only fallbacks without JS). `[lints.rust] unexpected_cfgs` allows `target_os = "qnx"` (from #[server]).
  Sessions' `DROP DATABASE … WITH (FORCE)`: a failed run leaves its server holding the database.
- Ch. 12 (forms, routing, state): `web/` split into mod.rs (shell, routes `/`, `/products/new`,
  `/products/:barcode`, all `SsrMode::Async`), session.rs (`Session` in context: ServerAction<SignIn>, `me`
  resource, `signed_in` memo; `SignedIn` wrapper provides `Me`), pages.rs (Catalogue with links, ProductPage +
  PriceForm with `parse_price` preview, NewProductPage with `validate` in a memo, navigate on success). Server fns
  `find_product` (endpoint `product`; `fn product` would generate a struct `Product`), `set_price`, `add_product`
  (require Manager). **Bug found:** `generate_route_list(App)` renders the app with no request; the session's
  resource then ran `who_am_i`, and `expect_context::<AppState>` panicked in a background task (at server start,
  and intermittently in any test that builds `app()`). Server fns now use `use_context` (`state()`). Web-app tests
  moved to `tests/web_app.rs` (real server, reqwest with `form` feature). Buttons are disabled only for visible
  problems (SSR renders empty forms; `required` covers empties), so forms post without JS; leptos_axum redirects a
  plain form post back to the referring page. Session `rust/book3/ch12/session/forms.sh` + `drive.cjs` (two
  screenshots).
- Ch. 13 (keep JS): chapter crate `rust/book3/ch13` (wasm-bindgen exports `priceProblem`, `priceBreakdown` with a
  `getter_with_clone` struct) and `web/` (TypeScript 7.0.2 + Vite 8.4.4, `package-lock.json` committed;
  `node_modules/` and `pkg/` ignored; build to `rust/target/book3-ch13-dist` without hashes). Built with `--release`,
  not `wasm-small`: `strip = true` removes the `target_features` section wasm-bindgen reads (it warns). Session runs
  `npm ci`, `tsc`, an expected-failure `tsc -p broken`, `vite build`, and Playwright. Size table in the chapter
  (measured: ch. 12's hydrate module 886 KB / 335 KB gz). **Part II complete (2026-12-16); stopped before Part III
  on the owner's request.**
- **2026-12-17: Part III started** (owner: "Start Part III", then "stop before part 4": chapters 14–19 only).
  Ch. 14 (ledger): migration 0003 (accounts with codes by kind and `contra`; `journal_entries`/`journal_lines`, one
  side per line; deferred constraint trigger `entries_balance`; `lines_only_with_their_entry` compares `xmin` with
  the current transaction; append-only triggers incl. TRUNCATE). `src/ledger.rs` (`check` reports every problem,
  `post_in` inside the caller's transaction for later chapters, `reverse` once via `reverses UNIQUE`, `balances` by
  normal side). Routes `/v1/accounts`, `/v1/journal[/{id}[/reverse]]`, `/v1/balances` (read: manager; post: owner).
  `Refused::{NoSuchEntry, AlreadyReversed}`; `Caller::name`; the owner refusal now reads "only the owner may do this"
  (was "this needs a owner or above"). Dates go to SQL as text (`$1::text::date`), no sqlx `time` feature.
  `build_handbooks.py` listings accept `-- ANCHOR:` (SQL).
- Ch. 15 (posting the till): migration 0004 (`till_sales` keyed by (till, invoice_no) with the document as
  normalized JSON text and its entry; `till_refunds` (credit memos, FK to the sale); `cash_counts`;
  `card_settlements`; all append-only). `src/posting.rs`: `breakdown` rebuilds the `InvoiceDraft` and refuses a sale
  whose amount due differs from pos-core's; `sale_lines` = Book 1's `sale_entry` with codes; `refund_lines` through
  4100 Sales returns; refunds priced from the original sale and limited by earlier refunds; cash count expected =
  float + cash sales − cash refunds → 6010; settlement refused above the 1100 balance. Routes `/v1/sales`,
  `/v1/refunds` (tills only), `/v1/cash-counts`, `/v1/card-settlements` (manager). `Refused::{Missing, Conflict}`.
  Session note: the back office logs to stdout, so `new-till-token … | tail -n 1` for the token; a failed session
  leaves its server on :3000 (`pkill -f 'debug/back-office$'`).
- Ch. 16 (inventory): migration 0005 (account 5020 Inventory shrinkage; `stock` with quantity, total value and last
  unit cost, quantity may go negative; append-only `stock_movements` with their entries). `src/inventory.rs`:
  `Stock::cost_out` = value × q ÷ on hand (last unit takes the rest; beyond stock at last unit cost); `receive`
  (Dr 1200 net, Dr 1300 input VAT per line, Cr 2010 or 1020); `issue_for_sale` / `return_for_refund` called from
  posting.rs inside the sale's or refund's transaction (separate "cost of sales" entries; returns at the sale's own
  cost); `count` → 5020. Only products with a `stock` row are tracked (cappuccinos aren't). `Posted.cost_entry`.
  Routes `/v1/stock`, `/v1/stock/receipts`, `/v1/stock/counts` (manager).
- Ch. 17 (closing): migration 0006 (`closed_periods`, append-only; trigger refuses entries dated in a closed month);
  `ledger::post_in` checks first and answers 409. `src/reports.rs`: types compiled in both builds, functions behind
  `ssr` (`sums` = debits − credits per account, optionally without `source = 'closing'`; trial balance; income
  statement 4/5/6 sections with one sign flip, contras fall out negative; balance sheet with "Earnings not yet
  closed"; `close` in order, December posts the closing entry to 3100; `latest_month`). Routes
  `/v1/reports/{trial-balance,income-statement,balance-sheet}`, `/v1/periods`, `/v1/periods/{month}/close` (owner).
  Web: server fn `statements` (type `MonthStatements`, the struct-name clash again), `src/web/reports.rs` at
  `/reports` with a GET month form, linked from the catalogue. Session builds with cargo-leptos (release server for
  everything) and saves `img/ch17-reports.png`. Disk filled up mid-chapter (target 53 GB): `rm -rf rust/target`.
- Ch. 18 (tax returns data): `src/taxes.rs` (`Quarter`; `documents` recomputes every sale and refund of the quarter
  with `posting::breakdown_of`, refunds negative; `vat_return` with output VAT checked against 2100; dated
  `percentage_tax_percent` 3% / 1% Jul 2020–Jun 2023; `summary_list_of_sales` by buyer TIN; `record_certificate`
  for 2307s, Dr 1400 Cr 1010, base = amount net of VAT). Migration 0007 (`withholding_certificates`). The cash
  count deducts certificates. Routes `/v1/tax/{vat-return,percentage-tax,summary-list-of-sales,certificates}`.
  CPA questions 15–17 added to pos-reference.md.
- Ch. 19 (books, audit trail; paused once for the session limit, finished 2026-12-17): migration 0008
  (`audit_log` with SHA-256 chain, append-only with its own refusal; one trigger function `audit_change(key)` on
  products, staff, till_tokens, journal_entries, closed_periods, cash_counts, stock counts, certificates; secrets
  stripped; `pg_advisory_xact_lock` orders the chain; actor from `app.actor` else "database user …").
  `src/audit.rs` (`act_as` via runtime `sqlx::query` because `query!` on a SELECT has no `.execute`; `trail`;
  `verify` recomputes with `sha2`). `db::insert`/`set_price` take an actor and use a transaction; `post_in`,
  `close`, cash counts and the CLI set it. `src/books.rs` (CSV with the `csv` crate: general journal, general
  ledger with brought/carried forward, sales book with credit memos negative). Routes `/v1/books/{book}.csv`
  (manager), `/v1/audit`, `/v1/audit/verify` (owner). CPA question 18. **Part III complete (2026-12-17); stopped
  before Part IV on the owner's request.**
- **2026-12-17: Part IV started** (owner: "Start Part IV").
  Ch. 20 (containers): `crates/back-office/Dockerfile` (context `rust/`: chef with cargo-chef 0.1.78 +
  cargo-leptos 0.3.13 + wasm32 → planner → builder cooking `--release --features ssr` and `--profile wasm-small
  --features hydrate --target wasm32` → runtime `gcr.io/distroless/cc-debian13:nonroot`, glibc matching
  rust:1.97-slim-trixie), `rust/.dockerignore`, `Dockerfile.static` (musl static-pie in `FROM scratch`), graceful
  shutdown in main.rs (tokio `signal`). Fix: `web::api::refused` sets a status only for `/api/` requests (the home
  page answered 401 to strangers since ch. 11); web_app test checks the page is 200. Measured: image 71.4 MB, Rust
  image 1.27 GB, static 27.8 MB; first build 13 min 15 s, rebuild after a code change 1 min 33 s.
  **Environment:** start `dockerd` first (`dockerd > log 2>&1 &`); containers can't reach the agent proxy or trust
  its CA, so sessions build `workshop/rust-builder:1.97` from `book3/ch20/session/agent-proxy.Dockerfile` (CA +
  HTTPS_PROXY) and pass `--build-arg BUILDER=… --network host`. Debian apt mirrors aren't allowed, hence distroless.
  musl: `rustup target add x86_64-unknown-linux-musl`, `apt-get install musl-tools`.
- Ch. 21 (deploying): `deploy/roles.sql` (`-v database=…`; owner and app roles, default privileges SELECT/INSERT
  and sequence USAGE), migration 0009 (UPDATE on products, stock, closed_periods; DELETE on sessions, only where
  the role exists), `back-office migrate` and `BACK_OFFICE_MIGRATE=false` → `db::connect_migrated` (refuses to start
  behind the migrations). `deploy/back-office.service` (sandboxed; `systemd-analyze security --offline` 1.3),
  `deploy/compose.yaml` + `initdb/00-roles.sh` + `Caddyfile` (`/metrics` 404 from outside). Edge:
  `rust/book3/ch21/edge` (own `[workspace]`, worker 0.9, worker-build 0.9.0 installed with cargo, wrangler 4.175
  via npm; `wrangler.jsonc` in its folder, or wrangler finds the repo root's site config; wasm 369 KB). Session
  gotchas: lines starting `cd ` are directory changes (split `cd x && y`); `pkill -f '[w]rangler dev'` (the plain
  pattern kills its own shell); `DROP OWNED BY` in every database before `DROP ROLE`; disk filled again (Docker
  build cache ~21 GB + rust/target 29 GB). I dropped the dev database `back_office` by mistake once and recreated
  it with `createdb` + `sqlx migrate run`.
- Ch. 22 (config and secrets): `src/config.rs` (figment 0.10.19: defaults → `BACK_OFFICE_CONFIG` TOML →
  `BACK_OFFICE_*` env → raw `DATABASE_URL`/`LOG_FORMAT` → `DATABASE_URL_FILE` or `$CREDENTIALS_DIRECTORY/database_url`;
  `deny_unknown_fields`; `Secret` prints `[redacted]`; `describe` labels sources "built-in default"/"file …").
  `back-office config`, `revoke-old-till-tokens`; `main` prints errors with Display and exits 1; `AppState.site`
  replaces the env read in the router; pool size configurable. deploy/: Compose `secrets:` from `make-secrets.sh`
  (folder 0700, files 0444: Compose bind-mounts keep host permissions, and owner-only files gave Postgres empty
  passwords), `LoadCredential=` in the unit. figment's test `Jail` sets env for the whole process: never set
  `DATABASE_URL` in it (raced the sqlx tests). Docker build cache hit 39 GB: `docker builder prune -af`.
- Ch. 23 (load, profiling, tuning): migration `0010_search_index.sql` (pg_trgm GIN on `products.name`), Argon2 check
  in `auth::sign_in` moved to `spawn_blocking`. Measured by `rust/book3/ch23/measure.sh BEFORE AFTER` (two release
  binaries built with `CARGO_PROFILE_RELEASE_DEBUG=line-tables-only`; 200k seeded products; oha; perf → rustfilt →
  inferno), not a replayed session: it writes `out/ch23-search.txt`, `out/ch23-storm.txt`, `img/ch23-flamegraph.svg`
  (build_handbooks now copies SVG images). One run on 4 CPUs: search 47 → 915 req/s; health during a sign-in storm
  p50 11.9 → 0.2 ms; sign-ins 197 → 137 req/s (said plainly in the text). `book.css`: `img { height: auto; }` (figures
  with width/height attributes stood 630 px tall on phones).
- Ch. 24 (CI/CD): `back-office.yml` gains `lint`, `image` (docker/build-push-action, `type=gha` cache, pushes to
  `ghcr.io/<repo>/back-office` from main only when the variable `PUBLISH_IMAGE=true`; this repo doesn't set it)
  and `deploy` (by digest over SSH; runs only with `DEPLOY_HOST`; skipped here). Concurrency cancels PR runs only.
  `/health` sends `back-office-version` (`server::VERSION`, from `option_env!("BACK_OFFICE_COMMIT")`); the
  Dockerfile takes `BACK_OFFICE_COMMIT` and labels the image `org.opencontainers.image.revision`.
  `deploy/deploy.sh IMAGE | --rollback` (migrate with the new image, `up -d --no-deps back-office caddy`, wait for
  the header to show the label, else roll back; `release`/`releases` gitignored), `deploy/authorized_keys.example`
  (`command=`, `restrict`). Session `release.sh` builds 1111111 (without migration 0010), 2222222 and a broken
  3333333 (listens on 3001). `out/ch24-ci.txt` is from `rust/book3/ch24/ci-timings.sh RUN_ID...` (real runs:
  cold image 18 min 47 s, same commit again 21 s). A broken `BACK_OFFICE_ADDR` fails `migrate` too (config loads
  first), which is why the broken image uses a wrong port.
- Appendices A–C (2026-12-17; **Book 3 complete**): A HTTP and REST (methods, statuses, headers, the cookie's
  attributes, conventions, every `/v1` route with its role, checked against `server.rs`'s `require` calls); B Postgres
  (install, psql, sqlx-cli, types incl. dates as text since the workspace's sqlx has no date feature, the SQL
  features by chapter, roles, error messages); C setup (tools and versions by part, commands, how the book was made,
  what isn't replayed, the `ch08-wasm` musl difference). No new code or sessions.
- **Book 4, ch. 1** (2026-12-18, "Three programs, one workspace"). Tooling: `rust_snapshot.py book4-chNN` copies
  the root `Cargo.toml`, `Cargo.lock` and every crate in `rust/crates/` to `rust/book4/chNN/snapshot/` (laid out as
  `rust/`); listings `@book4-chNN` resolve paths under `rust/` there; `rust_outputs.py` replays Book 4 sessions in
  `system_workspace()` (snapshot copied; pos-till's icons, ui/node_modules, ui/dist, gen and Slint's fonts linked).
  Code: workspace sqlx names no driver (pos-till adds "sqlite", back-office "postgres"; back-office alone 325 → 322
  packages, no libsqlite3-sys: 37 s of release build, 269,376 lines of C). `snapshot_workspace()` (Books 2–3 replays)
  puts "sqlite" back into its copy of the root manifest, because Book 2's till snapshots inherit it; book1/ch19 names
  it itself. `[workspace.dependencies]` gains pos-core, pos-till-logic, sha2 (now 0.11; a 0.10 remains via Leptos's
  wasm_split macros). `[workspace.lints]`: rust unsafe_code = "deny" (not forbid: Slint's generated code has
  `#[allow(unsafe_code)]`), unexpected_cfgs (qnx, moved from back-office), clippy dbg_macro/todo/print_stderr warn;
  the seven system crates opt in, chapter crates don't. Slint's `include_modules!` sits in `mod generated` with
  `#[allow(clippy::todo)]`; both `main`s `#[expect(clippy::print_stderr, reason = …)]`. pos-core gains `FromStr` for
  `Date` and `DateTime` (outside Book 1's live-quoted anchors); till-logic `clock::parse`, back-office
  `ledger::parse_date` and `posting::parse_at` call it. Whole-workspace clippy -D warnings and `cargo test --workspace`
  pass. Book 1 quotes `pos-core` live (no snapshots): keep its anchors' contents unchanged.
- **Book 4, ch. 2** (2026-12-18, "Keeping the core free of I/O"). `pos-till/src/readings.rs` moved to
  `pos-till-logic/src/readings.rs` (pos-till keeps a `pub use`), with a pure `reading(kind, at, Closed, &[Sold],
  hash)`; `Store::period` became its shell (queries `Closed` and the rows; sums now in Rust). Tests: two unit tests
  and a proptest (grand total grows by net; net + voided = all totals: the first version without that line passed a
  planted bug). `Clock` port in `pos-till-logic/src/clock.rs` (`SystemClock`, `FixedClock`, `from_setting`); the
  Tauri till manages `TillClock(Arc<dyn Clock>)`, chosen once from TILL_CLOCK; `install_panic_hook` takes a
  closure. Session `core.sh`: package counts (pos-till 310, pos-till-logic 11), the tests, a `sed`-planted bug and
  proptest's shrunk input (stable: `grep -A5`, since the "successes" line varies). The "before" listing quotes
  `store.rs#period@book2-ch20` (Book 2's last snapshot is ch. 20). Stretch goals leave the egui/Slint tills' clocks.
- **Book 4, ch. 3** (2026-12-18, "One wire format"). New crate `crates/pos-protocol` (workspace member and
  dependency): `Sale`, `SaleLine`, `SaleDiscount`, `SaleBuyer`, `Refund`, `RefundLine`, `Posted` (moved from
  back-office `posting.rs`, unchanged JSON), `amount_text` (was `catalogue::api_amount`, which now calls it),
  `Sale::from_invoice(&Invoice, &[barcode], paid_with)`, `MessageError`. back-office re-exports the messages;
  `Posting { posted, new }` keeps the 200/201 flag server-side. `Till::sale_message` (pos-till-logic) looks barcodes
  up by line description in the till's catalogue (assumes unique names: a stretch goal). Golden files in
  `pos-protocol/tests/golden/` (`UPDATE_GOLDEN=1 cargo test -p pos-protocol` rewrites them), built from invoices
  pos-core issues. `back-office/tests/contract.rs`: the till's message and every golden sale pass
  `posting::breakdown` (dev-dependency on pos-till-logic). ts-rs bindings in `pos-protocol/bindings/`, with
  `#[ts(type = "number")]` on u64/i64 (ts-rs's default `bigint` is wrong for JSON). CI: a `protocol` job at the end
  of back-office.yml (golden tests + `git diff --exit-code` on the bindings); its path filter adds pos-protocol and
  pos-till-logic. till.yml is quoted whole by Book 2 ch. 21: don't edit it for Book 4 until ch. 13. The golden
  files failed on Windows (CRLF checkout): `.gitattributes` pins them `text eol=lf`; the chapter tells it.
- **Book 4, ch. 4** (2026-12-18, "Offline first: the till's outbox"). New crate `crates/pos-sync` (no deps): `Message`
  (with `due_at`), `Reply`, `Kind::path`, ports `Outbox` (`waiting`/`delivered`/`retry_at`/`hold`) and `Uplink`
  (`send`), written as `fn … -> impl Future + Send` (clippy's async_fn_in_trait; the till spawns the task), `drain`
  (oldest first; stops at the first message not due or to retry), `policy::{verdict, backoff}` (200/201 delivered;
  none/401/403/408/429/5xx retry; other statuses hold; 5 s doubling to 15 min, jitter keeps 50–100 %); tests with a
  Vec outbox and a scripted uplink (the first version's `due(now)` sent out of order: caught by its own test).
  pos-till: migration `0005_outbox.sql`; `NewSale::save(invoice, receipt, message)` inserts the outbox row in the
  sale's transaction; checkout builds the message with `sale_message` ("cash": the till takes only cash);
  `src/sync.rs`: `SyncSettings` (settings.json "sync": server, name, token), `SqliteOutbox`, `HttpUplink` (request
  id `till-1-sale-1025`, 15 s timeout), `run` (every 10 s), `describe`; reqwest 0.13 `rustls-no-provider` like the
  updater, so `rustls::crypto::ring::default_provider().install_default()` (deprecated for lacking post-quantum;
  `#[expect]` with a reason) — without it HTTPS panicked. `examples/outbox.rs` drives store + logic + uplink for the
  session (sell / send / status / forget / tamper). Session `outbox.sh`: back office on Postgres DB
  `back_office_b4ch04`, offline sales, delivery, a lost answer (200), a tampered sale held (422).
- **Book 4, ch. 5** (2026-12-18, "Pulling the catalogue"). back-office migration `0011_catalogue_feed.sql`: products
  get `discountable` (ground coffee false; seed and fixture too, `catalogue::SAMPLE_NOT_DISCOUNTABLE`), table
  `catalogue_changes` (seq identity, full product state, `effective_at`, `applied`), seeded from products, filled by
  an AFTER INSERT/UPDATE trigger taking `pg_advisory_xact_lock(19021)` (commit order = seq order; schedule_price takes
  it too). `db::{catalogue_changes, schedule_price, apply_scheduled_prices}` (times as 'Asia/Manila', never '+08');
  routes `GET /v1/catalogue/changes?after=N` (100 a page) and `POST /v1/products/{barcode}/scheduled-prices`; main
  spawns a once-a-minute scheduler; `tests/feed.rs`. pos-protocol: `CatalogueChange`, `CatalogueChanges` + golden.
  pos-sync `catalogue::{Change, Item, apply_due}` (feed order; a change older than the item's seq brings only its
  price). pos-till migration `0006` (`catalogue_feed`, products.seq), `Store::{catalogue_cursor, record_changes,
  apply_due_changes}` (Store is Clone), `sync::pull`, `HttpUplink::changes`; `sync::run(store, uplink, clock,
  refresh)` drains, pulls, applies by the invoice Clock, refreshes `Till` and emits "catalogue-changed" (page
  reloads its buttons). pos-till-logic `Till::set_catalogue`; `Till::add` now merges only same name AND price
  (Book 2 merged by name: a 2nd cup after a price change took the old price). Example gains `pull … now` and
  `apply TIME`. Session `catalogue.sh` (DB `back_office_b4ch05`): first pull of 6, price/schedule/new product, pull
  of 3 applying 2, offline apply at 2030-01-01 05:59 (0) and 06:00 (1). Disk filled again: `rm -rf rust/target`.
- **Book 4, ch. 6** (2026-12-18, "When the till and the server disagree"). pos-sync `review::gaps` (+ proptest).
  back-office migration `0012_review.sql` (`refused_documents`, never deleted, resolved with a note), `src/review.rs`
  (`record_refusal`, `review`: per till gaps, sales more than 5 min ahead by `document::jsonb->>'at'`, unresolved
  refusals; `resolve` needs a note, once), server: `refused()` records 409/422 from /sales and /refunds in a spawned
  task after the rollback; `GET /v1/review`, `POST /v1/review/{id}/resolve` (managers); `tests/review.rs`;
  back-office depends on pos-sync (optional, ssr only). pos-till migration `0007` (outbox resolved_at, resolution),
  `Store::resolve_held`; example `sell N TIME`, `resolve N NOTE`. Session `review.sh` (DB `back_office_b4ch06`): a
  restored till (cp of till.db) reissues 1026 (409, held), a 2031 sale (flagged), a tampered 1028 (422, gap), then
  resolve on both sides. CPA question 19 (reused numbers after a restore; gaps). book.py topic "a review screen" became
  "a review list" (the screen is a stretch goal).
- **Book 4, ch. 7** (2026-12-18, "The tills in the field"). pos-protocol `Heartbeat` (version, invoice clock,
  waiting, held, catalogue_cursor, last_z: `ZSummary` with the journal hash of the Z reading's entry) and
  `CrashReport`, golden `heartbeat.json`. pos-sync `field::{Observed, Level, health}` (act: journal mismatch, held;
  look: unseen > 30 min, skew > 5 min, and only when online: > 20 waiting, feed behind; crashes this week).
  back-office migration `0013_field.sql` (`till_status`, `journal_heads` first report kept, `journal_mismatches`,
  `crash_reports`), `src/field.rs` (`heartbeat` upsert + skew via 'Asia/Manila', `crash_report`, `fleet`), routes
  `POST /v1/heartbeats`, `POST /v1/crash-reports` (tills), `GET /v1/tills` (managers), `tests/field.rs`. pos-till
  `VERSION`, `Store::heartbeat_facts`, `sync::{send_heartbeat, send_crash_reports}` (only with
  `sync.send_crash_reports: true`; files renamed `.sent`), `run(…, log_dir, refresh)` sends both every 6th round.
  Example: `z`, `heartbeat`, `verify`, `rewrite-journal SEQ FROM TO` (drops the journal triggers, recomputes the
  chain, restores them; uses `sqlx::AssertSqlSafe` for the stored trigger SQL), `crash`, `send-crashes … yes|no`.
  Session `field.sh` (DB `back_office_b4ch07`): look (6 behind) → rewrite → till says Intact → back office says act.
- **Book 4, ch. 8** (2026-12-18, "Electronic invoicing"; Part II done). Facts from secondary sources only (web
  search 2026-12-18), all to verify: CPA question 20. pos-protocol `EInvoice` (this book's shape, not the BIR's
  schema) + golden. back-office migration `0014_einvoice.sql` (`einvoice_outbox`), `src/einvoice.rs`: `payload`
  (the back office's own breakdown), `enqueue` in `post_sale`'s transaction, compact JWS `sign`/`verify` (Ed25519;
  RS256 reportedly expected), `read_key`, adapters `PgOutbox` + `ReceiverUplink` for pos-sync's `drain`, `run`
  every 5 s when config `einvoice_endpoint` and `einvoice_key` are set (new `Config` fields), and
  `install_crypto_provider` (ring; reqwest `rustls-no-provider` + rustls ring as on the till). Feature unification:
  the tests' reqwest then needed the provider too, so `tests/{end_to_end,web_app}.rs` call it in `spawn`.
  `back-office einvoice-key FILE` (0600, prints the public key). `examples/eis.rs`: a simulated receiver
  (EIS_FAIL_FIRST). New deps: ed25519-dalek 3, base64 0.23, reqwest, rustls. Session `einvoice.sh` (DB
  `back_office_b4ch08`): one 503, then both acknowledged. Disk filled twice in Part II: `rm -rf rust/target/debug`.
- **Book 4, ch. 9** (2026-12-22, "One test suite for three front ends"). New crate `crates/system-tests` (tests only;
  dev-deps back-office, pos-till, …): `tests/agreement.rs` (proptest, 500 cases: any catalogue/cart/mid-sale reprice,
  `posting::breakdown(&sale_message) == invoice.amounts`; the session plants ZeroRated → "E" in pos-protocol and it
  fails), `tests/a_day.rs` (`#[sqlx::test(migrations = "../back-office/migrations", fixtures(path =
  "../../back-office/src/fixtures", …))]`: back office router on port 0, a till Store in a temp dir, price change, pull,
  three sales offline (port 9), drain, Z reading = sum of till_sales = 850.00; first version used a fixed 2026-12-15
  day and the back office's real-clock price change wasn't due: the chapter tells it). `rust/book4/ch09/drive.cjs`
  (Playwright: web app price form) — the session builds the web app with `cargo leptos build --release` (slow).
  CI: `system` job at the end of back-office.yml (Postgres service, webkit libs, the till's page built); path filter
  adds pos-till, pos-sync, system-tests.
- **Book 4, ch. 10** (2026-12-22, "Mobile, briefly"). pos-till: `crate-type = ["staticlib","cdylib","rlib"]`,
  `#[cfg_attr(mobile, tauri::mobile_entry_point)]` on `run`, updater plugin a desktop-only target dependency (its
  code `#[cfg(desktop)]`), mobile `check_update`/`install_update` with the same types; on Android `HttpUplink` uses
  `tls_backend_preconfigured(android_tls())` (webpki-roots, ring provider) instead of rustls-platform-verifier (needs
  JNI init). Local check: flip the cfgs (desktop→any(), mobile/android→all()), clippy, flip back (clippy then complains
  of non_minimal_cfg: expected). New workflow `mobile.yml` ("Till on Android"): JDK 17, `aarch64-linux-android`,
  `export NDK_HOME="$ANDROID_NDK_LATEST_HOME"` in the shell (first run failed using `${{ env.… }}`), `tauri android
  init --ci`, debug and release APKs (`gen/android` not committed), lists the APK's contents. `out/ch10-apk.txt` comes
  from `rust/book4/ch10/apk-report.sh RUN_ID` (a real run: 50934931336), not a session; artifact downloads are
  blocked here (blob.core.windows.net). Debug 185 MB, release 20 MB (lib 18 MB). Not run on a device.
- **Book 4, ch. 11** (2026-12-22, "A performance budget across targets"). `rust/budget.toml` (sizes: three desktop
  tills, Android APK, back-office wasm gzip, server binary; times: `checkout`, `sale-message` benches) and
  `crates/budget` (`budget check FILE [--only PREFIX]... [--require]`; missing files are "not built", failing only
  with --require). Workflow `budget.yml` (desktop-and-web: release builds of the three tills, `cargo leptos build
  --release`, then the check). Its first run (50941495365) failed: Tauri till 20.2 MB > 18.6 MB (Book 2 measured 15.4):
  Part II's reqwest/rustls/ring/hyper; limit raised to 24,000 KB with the reason in the file. Local builds are
  bigger (25.7 MB, Rust 1.97) and fail it: the limits are for CI. mobile.yml now builds the release APK with
  `CARGO_PROFILE_RELEASE_{STRIP,LTO,CODEGEN_UNITS,OPT_LEVEL}` (20 → 11 MB; experiment run 50939750163 recorded in
  `out/ch11-android.txt`) and checks `--only android` (limit 14,000 KB). The session uses `cargo bloat` (installed
  with `cargo install --locked cargo-bloat`). rust_snapshot.py now copies budget.toml. The checkout "looked slow"
  (70 µs): 1.3 µs/scan, building the cart view; left alone, as the chapter says.
- **Book 4, ch. 12** (2026-12-22, "Versioning and releases"). Workspace version 0.2.0 (also tauri.conf.json,
  ui/package.json and its lock's root entries) and `rust/CHANGELOG.md`; `system-tests/tests/release.rs` checks they
  agree. back-office: migration 0015 (`till_policy`, one row, `min_version`), `src/releases.rs` (`check`, `minimum`,
  `left_behind` (tills seen in 30 days below a version), `set_minimum` (refuses unless force)),
  `ApiError::UpgradeRequired` → 426 `/problems/till-too-old`, `current_till` on `post_sale`/`post_refund` only
  (heartbeats, crash reports, catalogue stay open), command `back-office min-till-version [VERSION [--force]]`.
  pos-till: `till-version` header on every request, `HttpUplink::as_version` (outbox example: `TILL_AS_VERSION`), the
  heartbeat reports the uplink's version (the e2e test `an_old_till_waits_for_its_update` found it used the constant).
  pos-sync: 426 → Retry; retried answers keep the problem's `detail` ("HTTP 426: this till is 0.1.0; …"). Session
  database `back_office_b4ch12`; each session line is its own shell, so env vars go per command.
- **Book 4, ch. 13** (2026-12-22, "One CI pipeline"). `.github/workflows/system.yml` (jobs: changes (dorny/paths-filter,
  outputs rust/till/office, `base: github.event.before` on branch pushes because the default branch isn't main: the
  first run saw 7,532 files), lint, test (3 OS: clippy, tests, bindings diff), postgres (back-office + system-tests with
  --include-ignored, sqlx prepare --check), budget, android (release APK, size-tuned, checked), ci-passed (gate: jq over
  `toJSON(needs)`), image and deploy (after the gate, not on PRs), installers + release on `v*` tags (tag must equal the
  workspace version; notes from CHANGELOG via awk; draft)), `.github/actions/rust-setup/action.yml` (composite).
  Removed till.yml, back-office.yml, budget.yml, mobile.yml; their listings now read frozen copies (`@book2-ch21`,
  `@book3-ch06`, `@book3-ch24`, `@book4-ch09..11`; build_handbooks.py's listing resolves `.github/…@ref` to
  `rust/<book>/<ch>/snapshot/.github/…`; Book 4 snapshots copy `.github/workflows` and `.github/actions`). Pages verified
  byte-identical. Outputs from `rust/book4/ch13/run-report.sh`: full run 50972564140 (34 min), docs-only 50976248953
  (23 s). The release jobs have never run (no tag pushed).
- **Book 4, ch. 14** (2026-12-22, "What you built, and what's next"). Capstone: figure 14.1 (the system), the system in
  numbers (session `rust/book4/ch14/session/system.sh`: 11 crates, 15,481 lines, 137 tests, 22 migrations, 7 golden
  files; rust_outputs.py now links `pos-till-egui/fonts` into session workspaces), decisions table, what a real shop
  still needs (all legal points "to verify", pointing at pos-reference §4), operations, next steps. The next link
  goes to appendix A.
- **Book 4, appendices A–C** (2026-12-22). A "The sync protocol" (conventions, endpoints, golden files listed
  `@book4-ch14`, statuses and the outbox's verdicts, change rules). B "From teaching system to a shop's system" (BIR
  and the 20 CPA questions grouped by area, data privacy, payments, devices/operations/support, a checklist; every
  legal point "to verify"). C "Running the whole system" (installs, starting the back office, the Tauri till's
  settings.json `sync`, a second till from the outbox example, tests, how the book was made); its transcript is
  `rust/book4/ch14/session/two-tills.sh` (database `back_office_b4appc`). Book 4 is complete.

### How a Rust Workshop chapter is built

- Outline: `content/rust/<key>/book.py` (handbook format plus `label="Book"`, `body_class="handbook theme-rust"`,
  `pdf_name`); registered in `RUST_BOOKS` in `scripts/build_handbooks.py`; rendered by `build_rust()` into
  `public/rust/<key>/` (run by `scripts/build_notes.py`). Covers: `.book--rust<no>` in `bujo.css`; Books 2–4 show as
  planned covers from `RUST_PLANNED` in `build_notes.py`.
- Code: one crate per chapter, `rust/book<N>/ch<NN>/`, a member of the `rust/` workspace. Listings are included with
  `{{listing rust/<path>#anchor}}` (between `// ANCHOR: x` and `// ANCHOR_END: x`) and lightly highlighted;
  `broken/` files are labelled "does not compile (on purpose)".
- Outputs: `python3 scripts/rust_outputs.py` runs every example, `cargo test` and every broken file, and saves the
  results to `content/rust/<key>/out/`; chapters include them with `{{output chNN-name}}`. `--check` fails if any is
  out of date. Rebuild the site after.
- New boxes in `book.css` (theme block at the end): `.box-compiler` (a real rustc error + how to read it),
  `.box-from` (coming from other languages), `.box-build` (the build step) and `pre.output` (terminal strip).
- Checks per chapter: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`,
  `rust_outputs.py --check`; page at 1280 px and 375 px, light and dark, no page overflow (figures scroll inside their
  frame on phones, as in the handbooks).

## 9. Next steps

1. Outline file `content/rust/<book>/book.py` (handbook format) and register it; tile on the bookcase (`series` in
   `render_landing()`), cover CSS, `theme-rust` in `book.css` or a new `rust.css`.
2. `rust/` workspace with `pos-core`, `docs/pos-reference.md` and CI checks; the listing extractor in the build.
3. Sample chapter; owner review; then Book 1 part by part, with the per-part checks from the handbooks
   (unique ids, links, figures at 1280 px and 375 px, light and dark, print).
