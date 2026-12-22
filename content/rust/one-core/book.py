# Series 7 · The Rust Workshop · Book 4 · One Core, Every Screen. The outline and book metadata.
# Rendered by scripts/build_handbooks.py (build_rust) into public/rust/one-core/. Plan: docs/PLAN-rust.md (§ Book 4).
# The capstone: no new app. Each chapter changes the workspace's existing crates (pos-core, the till in
# rust/crates/pos-till*, the back office in rust/crates/back-office) and adds two: pos-protocol (the messages till and
# server exchange) and pos-sync (the till's outbox and catalogue sync, free of I/O). Several crates change per chapter,
# so a chapter's snapshot (rust/book4/chNN/snapshot/) holds every crate it touched; scripts/rust_snapshot.py needs a
# book4 mode for that before chapter 1 is written.
# Outline only (2026-12-18): no chapter written yet.

BOOK = dict(
    key="one-core",
    series="The Rust Workshop",
    label="Book",
    no=4,
    body_class="handbook theme-rust",
    pdf_name="rust-one-core.pdf",
    title="One Core, Every Screen",
    subtitle="The till and the back office as one system: sync, shared code, one pipeline",
    shelf_blurb="The capstone: the till sends its sales and pulls its catalogue through an offline-first outbox, the till and the server share one core and one wire format, and one test suite, one performance budget and one CI pipeline cover the desktop, the web and a tablet.",
    audience=("Readers of Books 2 and 3. The book changes the till and the back office those books built, so it "
              "assumes their code, and Book 1's pos-core under both. Nothing new about the language: the new "
              "ideas are about systems, such as offline sync, shared contracts, versions in the field and releases."),
    promise=("Fourteen chapters in four parts. Part I sorts out what the till and the back office share: one "
             "workspace, a core kept free of I/O, and one wire format for both, with TypeScript types for the "
             "till's page. Part II connects them: an outbox that keeps the till selling offline and sends every sale "
             "exactly once, the catalogue pulled the other way, what happens when the two disagree, the tills watched "
             "from the back office, and the data electronic invoicing will need. Part III tests and measures every "
             "screen together, and takes the till to a tablet. Part IV releases it all, from one pipeline."),
    example=("<b>Kape't Tinapay Cafe &amp; Pantry</b> again, now with both stores' tills talking to one back "
             "office. Still a teaching system: electronic invoicing is built up to the point of sending, against a "
             "simulated endpoint, with what's still to verify marked, and nothing is sent to the BIR."),
    parts=[
        dict(no="I", title="One core",
             blurb="What the till and the back office share, and how to keep it shareable.",
             chapters=[
                 (1, "one-workspace", "Three programs, one workspace",
                  "Taking stock of the code three books built: what's shared, what's copied, and a workspace that keeps it that way.",
                  "cargo tree · workspace dependencies and lints · features · MSRV and the resolver · build step"),
                 (2, "pure-core", "Keeping the core free of I/O",
                  "Ports and adapters in Rust: the rules in pure code, the clock, the disk and the network behind traits.",
                  "ports and adapters · traits as ports · fakes in tests · async at the edges · build step"),
                 (3, "protocol", "One wire format",
                  "A pos-protocol crate for every message the till and the server exchange, with its JSON pinned by tests and its TypeScript generated.",
                  "a protocol crate · serde · golden files · compatible changes · ts-rs · build step"),
             ]),
        dict(no="II", title="Sync",
             blurb="The till keeps selling without the network, and the books still receive every sale exactly once.",
             chapters=[
                 (4, "outbox", "Offline first: the till's outbox",
                  "Sales queued in the same transaction that records them, and sent by a background task that retries without ever sending twice.",
                  "the outbox pattern · retries with backoff · idempotent upload · request ids · the till's CSP · build step"),
                 (5, "catalogue-sync", "Pulling the catalogue",
                  "Prices and products flow the other way: a change feed with a cursor, and prices that take effect at a time.",
                  "change feeds · cursors · effective dates · the price at the time of sale · build step"),
                 (6, "conflicts", "When the till and the server disagree",
                  "Clock skew, a different sale under a used number, gaps in serials: what each side decides, and what waits for a person.",
                  "clocks · conflict rules · quarantine · gap detection · a review list · build step"),
                 (7, "field", "The tills in the field",
                  "The back office watches its tills: versions, last contact, Z readings and the e-journal's head hash, and crash reports sent only with consent.",
                  "heartbeats · versions in the field · head hashes off the machine · consent · build step"),
                 (8, "e-invoicing", "Electronic invoicing",
                  "What sending invoice data to the BIR will require of a POS, and the till and server built up to that point, against a simulated endpoint.",
                  "the BIR's e-invoicing rules (to verify) · the payload · signing · a sender behind a port · build step"),
             ]),
        dict(no="III", title="Every screen",
             blurb="The desktop, the web and a tablet, tested and measured as one system.",
             chapters=[
                 (9, "testing", "One test suite for three front ends",
                  "Tests that run the real back office and real tills together, property tests that both compute the same totals, and browsers driving both screens.",
                  "end-to-end with two programs · property tests across crates · Playwright · flaky tests · build step"),
                 (10, "mobile", "Mobile, briefly",
                  "The Tauri till on an Android tablet: what carries over, what changes, and what a phone can't do for a shop.",
                  "Tauri mobile · Android builds · touch and camera scanning · storage · build step"),
                 (11, "budget", "A performance budget across targets",
                  "Numbers each target must keep to, from the web app's download to the Android app's size and the core's time per sale, checked on every change.",
                  "budgets · binary, APK and Wasm size · timing on shared machines · size settings · budgets in CI · build step"),
             ]),
        dict(no="IV", title="One release",
             blurb="Versions, releases and one pipeline for the whole system, then a look back.",
             chapters=[
                 (12, "releases", "Versioning and releases",
                  "Tills in the field run older versions than the server: semver, compatible API changes, a minimum till version, and release notes.",
                  "semver · API compatibility · minimum versions · changelogs · coordinated releases · build step"),
                 (13, "one-ci", "One CI pipeline",
                  "The Till and Back office workflows become one: jobs chosen by what changed, shared caches, and a release that ships every program together.",
                  "path-based jobs · reusable workflows · caches · required checks · release jobs · build step"),
                 (14, "capstone", "What you built, and what's next",
                  "The whole system on one page, what a real shop would still need before using it, and where to go from here.",
                  "the system · accreditation and compliance · operations · next steps"),
             ]),
    ],
    appendices=[
        ("A", "sync-protocol", "The sync protocol",
         "Every message and endpoint between the till and the back office, with examples and the rules for changing them."),
        ("B", "real-shop", "From teaching system to a shop's system",
         "What separates this POS from one a shop may legally use: BIR accreditation, data privacy, payments, support."),
        ("C", "setup", "Running the whole system",
         "The back office, two tills and the web app on one machine, and how this book's outputs were captured."),
        ("D", "glossary", "Glossary", "Every key term in the book, in one place."),
        ("E", "answers", "Answers", "The answers to every chapter's questions."),
    ],
)
