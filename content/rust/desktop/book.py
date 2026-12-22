# Series 7 · The Rust Workshop · Book 2 · Rust on the Desktop. The outline and book metadata.
# Rendered by scripts/build_handbooks.py (build_rust) into public/rust/desktop/. Plan: docs/PLAN-rust.md.
# The till is one app, rust/crates/pos-till (Tauri 2 + Svelte 5 + TypeScript), grown chapter by chapter. At the end
# of each chapter: python3 scripts/rust_snapshot.py book2-chNN copies its source to rust/book2/chNN/snapshot/, and
# listings quote that copy with {{listing rust/crates/pos-till/<file>#anchor@book2-chNN}}. (Git tags would be neater,
# but the build sessions can only push the main branch.)
# Screenshots: bash rust/crates/pos-till/screenshots.sh content/rust/desktop/img (real app, Xvfb, real clicks).

BOOK = dict(
    key="desktop",
    series="The Rust Workshop",
    label="Book",
    no=2,
    body_class="handbook theme-rust",
    pdf_name="rust-desktop.pdf",
    title="Rust on the Desktop",
    subtitle="The till on the shop's counter: a Tauri app with a Rust core and a TypeScript screen",
    shelf_blurb="Tauri 2 with Svelte and TypeScript: commands and state, local data, the barcode scanner, receipt printer and cash drawer, BIR-ready invoices, X and Z readings and the electronic journal, then egui and Slint compared, and shipping installers for Windows, macOS and Linux.",
    audience=("Readers of Book 1, or Rust programmers who know the language and want to ship a desktop app. You "
              "need a little HTML, CSS and TypeScript, which the book explains as it goes; the logic stays in Rust."),
    promise=("Twenty-one chapters in five parts. Part I explains how desktop apps draw their windows and compares "
             "the Rust options. Part II builds the till with Tauri 2: a Rust process with the point-of-sale core, and "
             "a Svelte and TypeScript screen in the system's web view. Part III builds the same screen twice more, in "
             "egui and in Slint, to compare. Part IV makes the till fit for a Philippine shop's counter: BIR-format "
             "invoices, serial numbers, X and Z readings and the electronic journal. Part V ships it: icons, "
             "signing, installers, updates and builds for three systems. Every screenshot is of the real app."),
    example=("The till for <b>Kape't Tinapay Cafe &amp; Pantry</b>, the made-up shop of Book 1, built on the same "
             "<code>pos-core</code>: products on buttons, a cart, VAT and senior citizen discounts, invoices and "
             "books. It is a teaching system: card payments and the BIR registration are simulated or described, "
             "never real."),
    parts=[
        dict(no="I", title="Choosing",
             blurb="How desktop apps draw their windows, and what Rust offers for each way.",
             chapters=[
                 (1, "how-guis-work", "How desktop GUIs work",
                  "Event loops, retained and immediate mode, native widgets and web views: the vocabulary for every choice that follows.",
                  "the event loop · retained vs immediate mode · native toolkits · web views · accessibility · what a till needs"),
                 (2, "landscape", "The Rust landscape",
                  "Tauri, egui, iced, Slint and gtk-rs compared on one screen: maturity, size, look, accessibility and licences.",
                  "Tauri · egui · iced · Slint · gtk-rs · binary size and memory · licences · choosing for the till"),
             ]),
        dict(no="II", title="The till with Tauri",
             blurb="A Rust process with the core, a TypeScript screen in the system's web view, and the line between them.",
             chapters=[
                 (3, "first-tauri-app", "A first Tauri 2 app",
                  "The till's first screen: a Tauri project file by file, commands that call pos-core, a Svelte page that calls them, and the two ways a build finds its pages.",
                  "what Tauri is · the project layout · tauri.conf.json · commands and State · invoke from TypeScript · dev server vs embedded pages · tests · build step"),
                 (4, "commands-and-types", "Commands, errors and shared types",
                  "Commands that take and return structs, errors that reach the screen as something better than a string, and TypeScript types generated from Rust.",
                  "arguments and serde · Result and error types · async commands · ts-rs or specta · build step"),
                 (5, "state-and-events", "State, events and background work",
                  "Shared state done right, events from Rust to the page, and work that mustn't freeze the screen.",
                  "managed state · Mutex vs channels · emitting events · spawn and spawn_blocking · build step"),
                 (6, "local-data", "Local data: SQLite and settings",
                  "The till's database from Book 1's chapter 19, in the app's data folder, with migrations on start and settings that survive updates.",
                  "app data paths · sqlx in Tauri · migrations on start · settings · backups · build step"),
                 (7, "till-hardware", "The till's hardware",
                  "A barcode scanner, a receipt printer and a cash drawer, each simulated when absent, behind traits.",
                  "keyboard-wedge scanners · ESC/POS printers · the cash drawer kick · serial and USB · simulated devices · build step"),
                 (8, "security", "Security: capabilities and the IPC boundary",
                  "What the web page may ask the Rust side to do, and how Tauri's capabilities and a content security policy enforce it.",
                  "the threat model · capabilities and permissions · CSP · validating every command · build step"),
             ]),
        dict(no="III", title="Native Rust UI",
             blurb="The same till screen built twice more, without a web view, to compare honestly.",
             chapters=[
                 (9, "egui", "egui: the till in immediate mode",
                  "The product grid and cart in egui: a frame-by-frame UI in pure Rust.",
                  "eframe · immediate mode in practice · layout · state · build step"),
                 (10, "slint", "Slint: a declarative native screen",
                  "The same screen in Slint's markup language with Rust behind it.",
                  "the .slint language · properties and callbacks · models · licences · build step"),
                 (11, "choosing", "When to choose which",
                  "Tauri, egui and Slint measured on the till: binary size, memory, start-up time, look and the work each took.",
                  "measurements · accessibility · team skills · the decision for the till"),
             ]),
        dict(no="IV", title="A BIR-ready till",
             blurb="What the till must print and keep to be a point-of-sale system in the Philippines, built and explained.",
             chapters=[
                 (12, "invoice", "The invoice",
                  "What the BIR requires on an invoice, the VAT breakdown, buyer details at ₱1,000 and over, printed on a real receipt layout.",
                  "required fields · the breakdown · buyer details · 58 and 80 mm layouts · build step"),
                 (13, "serial-numbers", "Serial numbers that never skip",
                  "Invoice numbers that survive crashes and restarts, and voids and returns that keep the series intact.",
                  "gap-free series · durability · voids · returns · build step"),
                 (14, "x-and-z", "X and Z readings",
                  "The mid-shift and end-of-day reports, the accumulated grand total and the reset counter.",
                  "X reading · Z reading · grand total · reset counter · build step"),
                 (15, "e-journal", "The electronic journal",
                  "An append-only copy of every printed document, kept for five years, and how to prove it wasn't changed.",
                  "what the journal holds · append-only storage · hashes · retention · build step"),
                 (16, "registration", "Registering a POS",
                  "Machine identification numbers, the acknowledgement certificate and software accreditation: what the process involves, described rather than done.",
                  "MIN and serial number · the acknowledgement certificate · accreditation · what this teaching system is not"),
             ]),
        dict(no="V", title="Shipping",
             blurb="From a folder of code to an app on the shop's laptop that updates itself.",
             chapters=[
                 (17, "icons-and-signing", "Icons, signing and notarising",
                  "App icons for every platform, code signing on Windows and macOS, and Apple's notarisation.",
                  "icons · Windows signing · macOS signing and notarisation · Linux · build step"),
                 (18, "installers", "Installers for Windows, macOS and Linux",
                  "MSI and NSIS, DMG and app bundles, deb, rpm and AppImage.",
                  "bundle targets · per-platform settings · testing installers · build step"),
                 (19, "auto-update", "Auto-update",
                  "Shipping fixes to a till that's always on, without losing a sale.",
                  "the updater plugin · signing updates · update windows · rollback · build step"),
                 (20, "logs-and-crashes", "Logs and crash reports",
                  "Finding out what happened on a laptop you can't see.",
                  "logging · panics · crash reports · privacy · build step"),
                 (21, "ci", "CI builds for three systems",
                  "One pipeline that tests and builds the till on Windows, macOS and Linux.",
                  "GitHub Actions matrix · caching · artifacts · releases · build step"),
             ]),
    ],
    appendices=[
        ("A", "web-for-rust", "Just enough HTML, CSS and TypeScript",
         "The web-page side of the till, for readers who know Rust but not the browser."),
        ("B", "platform-notes", "Platform notes",
         "What differs between Windows, macOS and Linux for a Tauri app, in one place."),
        ("C", "setup", "Setting up the till's code",
         "System libraries, Node, the Tauri CLI, and how this book's screenshots were taken."),
        ("D", "glossary", "Glossary", "Every key term in the book, in one place."),
        ("E", "answers", "Answers", "The answers to every chapter's questions."),
    ],
)
