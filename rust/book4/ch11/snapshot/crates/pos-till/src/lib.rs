//! The till as a Tauri app. The commands are thin: each locks the till's state, calls one method of
//! `Till`, and returns what the screen needs, or an error the screen can show.
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_log::{RotationStrategy, Target, TargetKind};

pub mod diagnostics;
pub mod hardware;
pub mod journal;
pub mod readings;
pub mod store;
pub mod sync;

/// The till's version, from its Cargo.toml: in heartbeats and crash reports (Book 4, chapter 7).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
use hardware::{Printer, Settings, escpos};
use pos_core::invoice::DateTime;
/// The till's logic, shared with the egui and Slint tills (chapter 9 moved it out of this crate).
pub use pos_till_logic as till;
use store::Store;
use till::clock::Clock;
use till::{BuyerInput, CartView, CheckoutView, ProductView, Till, TillError};

// ANCHOR: command_error
/// What a failed command sends to the page: a kind the code can test, and a message for the cashier.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[cfg_attr(
    test,
    derive(ts_rs::TS),
    ts(export, export_to = "../ui/src/lib/bindings/")
)]
pub struct CommandError {
    pub kind: ErrorKind,
    pub message: String,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[cfg_attr(
    test,
    derive(ts_rs::TS),
    ts(export, export_to = "../ui/src/lib/bindings/")
)]
#[serde(rename_all = "camelCase")]
pub enum ErrorKind {
    UnknownProduct,
    NotABarcode,
    MisreadBarcode,
    UnknownBarcode,
    NoSuchLine,
    BadQuantity,
    EmptySale,
    InvoiceRefused,
    IncompleteBuyer,
    BadTin,
    VoidRefused,
    Update,
    Storage,
}

impl CommandError {
    fn storage(error: sqlx::Error) -> CommandError {
        log::error!("database: {error}");
        CommandError {
            kind: ErrorKind::Storage,
            message: format!("the till's database failed: {error}"),
        }
    }
}

impl From<TillError> for CommandError {
    fn from(error: TillError) -> CommandError {
        let kind = match &error {
            TillError::UnknownProduct(_) => ErrorKind::UnknownProduct,
            TillError::NotABarcode(_) => ErrorKind::NotABarcode,
            TillError::MisreadBarcode(_) => ErrorKind::MisreadBarcode,
            TillError::UnknownBarcode(_) => ErrorKind::UnknownBarcode,
            TillError::NoSuchLine(_) => ErrorKind::NoSuchLine,
            TillError::BadQuantity(_) => ErrorKind::BadQuantity,
            TillError::EmptySale => ErrorKind::EmptySale,
            TillError::InvoiceRefused(_) => ErrorKind::InvoiceRefused,
            TillError::IncompleteBuyer => ErrorKind::IncompleteBuyer,
            TillError::BadTin(_) => ErrorKind::BadTin,
        };
        CommandError {
            kind,
            message: error.to_string(),
        }
    }
}

type Answer = Result<CartView, CommandError>;
// ANCHOR_END: command_error

// ANCHOR: commands
#[tauri::command]
fn catalogue(till: State<'_, Mutex<Till>>) -> Vec<ProductView> {
    till.lock().expect("till state poisoned").catalogue()
}

#[tauri::command]
fn add_to_cart(id: usize, till: State<'_, Mutex<Till>>) -> Answer {
    Ok(till.lock().expect("till state poisoned").add(id)?)
}

#[tauri::command]
fn scan(code: String, till: State<'_, Mutex<Till>>) -> Answer {
    Ok(till.lock().expect("till state poisoned").scan(&code)?)
}

#[tauri::command]
fn set_quantity(index: usize, quantity: u32, till: State<'_, Mutex<Till>>) -> Answer {
    Ok(till
        .lock()
        .expect("till state poisoned")
        .set_quantity(index, quantity)?)
}

#[tauri::command]
fn remove_line(index: usize, till: State<'_, Mutex<Till>>) -> Answer {
    Ok(till
        .lock()
        .expect("till state poisoned")
        .remove_line(index)?)
}

#[tauri::command]
fn clear_cart(till: State<'_, Mutex<Till>>) -> CartView {
    till.lock().expect("till state poisoned").clear()
}
// ANCHOR_END: commands

// ANCHOR: events
/// Sent from Rust to the page while a receipt prints, as the "printer" event.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[cfg_attr(
    test,
    derive(ts_rs::TS),
    ts(export, export_to = "../ui/src/lib/bindings/")
)]
#[serde(
    tag = "status",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum PrinterEvent {
    Printing {
        invoice_number: String,
    },
    Printed {
        invoice_number: String,
    },
    Failed {
        invoice_number: String,
        reason: String,
    },
}
// ANCHOR_END: events

/// The first number of the till's invoice series (the sample's; a registered till's is on its acknowledgement).
const FIRST_INVOICE: u64 = 1_024;

// ANCHOR: now
/// The till's clock, as managed state: an adapter plugged into pos-till-logic's `Clock` port (Book 4, chapter 2).
/// Chosen once at start: the system's, or a fixed one when TILL_CLOCK="2026-12-15 09:42" is set, for screenshots
/// and demonstrations only, never on a till that issues real invoices.
#[derive(Clone)]
struct TillClock(Arc<dyn Clock>);

impl TillClock {
    fn from_env() -> TillClock {
        TillClock(till::clock::from_setting(
            std::env::var("TILL_CLOCK").ok().as_deref(),
        ))
    }

    fn now(&self) -> DateTime {
        self.0.now()
    }
}
// ANCHOR_END: now

// ANCHOR: checkout
/// Issues the invoice, answers the page at once, and prints in the background.
#[tauri::command]
async fn checkout(
    app: AppHandle,
    till: State<'_, Mutex<Till>>,
    store: State<'_, Store>,
    settings: State<'_, Settings>,
    clock: State<'_, TillClock>,
    buyer: BuyerInput,
) -> Result<CheckoutView, CommandError> {
    // The database's write lock, and the next number read inside it (chapter 13).
    let sale = store
        .begin_sale(FIRST_INVOICE)
        .await
        .map_err(CommandError::storage)?;
    let (invoice, view, message) = {
        let mut till = till.lock().expect("till state poisoned");
        let (invoice, view) =
            till.checkout_numbered(sale.number(), clock.now(), &buyer, settings.receipt_width)?;
        // refused? `sale` is dropped on the way out: rolled back, no number used
        // ANCHOR: message
        // The sale as the back office will receive it (Book 4, chapters 3 and 4), saved with the sale itself.
        match till.sale_message(&invoice, "cash") {
            Ok(sale) => {
                let json = serde_json::to_string(&sale).expect("a sale's message serializes");
                (invoice, view, json)
            }
            Err(error) => {
                till.restore(&invoice);
                return Err(CommandError {
                    kind: ErrorKind::InvoiceRefused,
                    message: error.to_string(),
                });
            }
        }
        // ANCHOR_END: message
    }; // the till's lock is released here, before anything slow happens
    if let Err(error) = sale.save(&invoice, &view.receipt, &message).await {
        till.lock().expect("till state poisoned").restore(&invoice); // the cart comes back for a retry
        return Err(CommandError::storage(error));
    } // saved before we say "done"
    log::info!("{}", diagnostics::sale_line(&invoice));
    if cfg!(debug_assertions) && std::env::var_os("TILL_PANIC_AFTER_SALE").is_some() {
        // Chapter 20's demonstration: a crash just after a sale was saved. Debug builds only.
        panic!(
            "TILL_PANIC_AFTER_SALE is set: stopping after invoice {}",
            invoice.number_text()
        );
    }
    let (number, receipt, drawer) = (
        invoice.number_text(),
        view.receipt.clone(),
        settings.open_drawer,
    );
    tauri::async_runtime::spawn_blocking(move || print_receipt(&app, number, &receipt, drawer));
    Ok(view)
}

// ANCHOR: print
/// Sends the receipt to whichever printer the settings chose, and reports how it went.
fn print_receipt(app: &AppHandle, invoice_number: String, receipt: &str, open_drawer: bool) {
    let _ = app.emit(
        "printer",
        PrinterEvent::Printing {
            invoice_number: invoice_number.clone(),
        },
    );
    let printer = app.state::<Mutex<Box<dyn Printer>>>();
    let result = printer
        .lock()
        .expect("printer state poisoned")
        .print(&escpos::receipt(receipt, open_drawer));
    let event = match result {
        Ok(()) => PrinterEvent::Printed { invoice_number },
        Err(error) => {
            log::warn!("invoice {invoice_number} not printed: {error}");
            PrinterEvent::Failed {
                invoice_number,
                reason: error.to_string(),
            }
        }
    };
    let _ = app.emit("printer", event);
}
// ANCHOR_END: print
// ANCHOR_END: checkout

// ANCHOR: summary
/// Today's sales so far, for the till's header.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[cfg_attr(
    test,
    derive(ts_rs::TS),
    ts(export, export_to = "../ui/src/lib/bindings/")
)]
pub struct DaySummary {
    /// A count, so a u32: ts-rs would make an i64 a TypeScript `bigint`, but JSON delivers plain numbers.
    pub sales: u32,
    pub total: String,
    pub voids: u32,
}

#[tauri::command]
async fn day_summary(
    store: State<'_, Store>,
    clock: State<'_, TillClock>,
) -> Result<DaySummary, CommandError> {
    let day = store
        .day_summary(&clock.now().date.to_string())
        .await
        .map_err(CommandError::storage)?;
    Ok(DaySummary {
        sales: u32::try_from(day.sales).unwrap_or(u32::MAX),
        total: day.total.to_string(),
        voids: u32::try_from(day.voids).unwrap_or(u32::MAX),
    })
}
// ANCHOR_END: summary

// ANCHOR: void_command
/// Voids an issued invoice, with a reason. The page sends the number as text, as it shows it ("0000001024").
#[tauri::command]
async fn void_invoice(
    store: State<'_, Store>,
    clock: State<'_, TillClock>,
    number: String,
    reason: String,
) -> Result<(), CommandError> {
    let n: u64 = number.trim().parse().map_err(|_| CommandError {
        kind: ErrorKind::VoidRefused,
        message: format!("{number:?} is not an invoice number"),
    })?;
    store
        .void_sale(n, &clock.now().to_string(), &reason)
        .await
        .map_err(|refused| CommandError {
            kind: ErrorKind::VoidRefused,
            message: refused.to_string(),
        })?;
    log::info!("invoice {n:010} voided"); // the reason stays in the database: it may name a customer
    Ok(())
}
// ANCHOR_END: void_command

// ANCHOR: reading_commands
/// A reading, ready to show: a title, and the report as printed.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[cfg_attr(
    test,
    derive(ts_rs::TS),
    ts(export, export_to = "../ui/src/lib/bindings/")
)]
pub struct ReadingView {
    pub title: String,
    pub text: String,
}

/// An X reading: the figures since the last Z reading. Changes nothing.
#[tauri::command]
async fn x_reading(
    store: State<'_, Store>,
    settings: State<'_, Settings>,
    clock: State<'_, TillClock>,
) -> Result<ReadingView, CommandError> {
    let reading = store
        .x_reading(&clock.now().to_string())
        .await
        .map_err(CommandError::storage)?;
    Ok(ReadingView {
        title: "X reading".into(),
        text: readings::render(&reading, settings.receipt_width),
    })
}

/// A Z reading: closes the period under the next reset counter.
#[tauri::command]
async fn z_reading(
    store: State<'_, Store>,
    settings: State<'_, Settings>,
    clock: State<'_, TillClock>,
) -> Result<ReadingView, CommandError> {
    let (reading, text) = store
        .z_reading(&clock.now().to_string(), settings.receipt_width)
        .await
        .map_err(CommandError::storage)?;
    log::info!(
        "Z reading {} taken: {} sale(s), net {}",
        reading.z_counter,
        reading.sales,
        reading.net
    );
    Ok(ReadingView {
        title: format!("Z reading {}", reading.z_counter),
        text,
    })
}
// ANCHOR_END: reading_commands

// ANCHOR: journal_command
/// The result of checking the electronic journal, for the page.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[cfg_attr(
    test,
    derive(ts_rs::TS),
    ts(export, export_to = "../ui/src/lib/bindings/")
)]
pub struct JournalCheck {
    pub intact: bool,
    pub message: String,
}

#[tauri::command]
async fn verify_journal(store: State<'_, Store>) -> Result<JournalCheck, CommandError> {
    let check = store
        .verify_journal()
        .await
        .map_err(CommandError::storage)?;
    Ok(match check {
        journal::Check::Intact { entries } => JournalCheck {
            intact: true,
            message: format!("Electronic journal intact: {entries} entries, every hash checked."),
        },
        journal::Check::BrokenAt { seq } => JournalCheck {
            intact: false,
            message: format!(
                "Electronic journal BROKEN at entry {seq}: it, or an entry before it, was changed."
            ),
        },
    })
}
// ANCHOR_END: journal_command

// ANCHOR: update
/// What the page shows about updates.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[cfg_attr(
    test,
    derive(ts_rs::TS),
    ts(export, export_to = "../ui/src/lib/bindings/")
)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current: String,
    /// The newer version on offer, if any.
    pub available: Option<String>,
    pub notes: Option<String>,
    /// Whether it may be installed now, and if not, why not.
    pub can_install_now: bool,
    pub reason: String,
}

/// The updater, with the endpoint from the config, or from TILL_UPDATE_ENDPOINT for local testing.
/// (Release builds accept only https endpoints, so a test server on http works in debug builds only.)
/// Desktop only: on a phone or tablet the app store updates the till (Book 4, chapter 10).
#[cfg(desktop)]
fn updater(app: &AppHandle) -> Result<tauri_plugin_updater::Updater, CommandError> {
    use tauri_plugin_updater::UpdaterExt;
    let failed = |error: tauri_plugin_updater::Error| CommandError {
        kind: ErrorKind::Update,
        message: format!("update check failed: {error}"),
    };
    let mut builder = app.updater_builder();
    if let Some(url) = std::env::var("TILL_UPDATE_ENDPOINT")
        .ok()
        .and_then(|u| u.parse().ok())
    {
        builder = builder.endpoints(vec![url]).map_err(failed)?;
    }
    builder.build().map_err(failed)
}

/// Why an update may not be installed right now, if it may not.
#[cfg(desktop)]
async fn install_blocker(
    till: &Mutex<Till>,
    store: &Store,
    clock: &TillClock,
) -> Result<Option<&'static str>, CommandError> {
    if !till
        .lock()
        .expect("till state poisoned")
        .cart_view()
        .lines
        .is_empty()
    {
        return Ok(Some("a sale is open"));
    }
    let closed = store
        .day_closed(&clock.now().date.to_string())
        .await
        .map_err(CommandError::storage)?;
    Ok((!closed).then_some("today's Z reading hasn't been taken yet"))
}

/// Looks for an update. Never installs: see `install_update`.
#[cfg(desktop)]
#[tauri::command]
async fn check_update(
    app: AppHandle,
    till: State<'_, Mutex<Till>>,
    store: State<'_, Store>,
    clock: State<'_, TillClock>,
) -> Result<UpdateInfo, CommandError> {
    let found = updater(&app)?.check().await.map_err(|error| CommandError {
        kind: ErrorKind::Update,
        message: format!("update check failed: {error}"),
    })?;
    let blocker = install_blocker(&till, &store, &clock).await?;
    Ok(UpdateInfo {
        current: app.package_info().version.to_string(),
        available: found.as_ref().map(|u| u.version.clone()),
        notes: found.and_then(|u| u.body),
        can_install_now: blocker.is_none(),
        reason: blocker.map_or("the day is closed".into(), |b| {
            format!("installs after the day is closed: {b}")
        }),
    })
}

/// Downloads, verifies and installs the update, then restarts: only between days, never with a sale open.
#[cfg(desktop)]
#[tauri::command]
async fn install_update(
    app: AppHandle,
    till: State<'_, Mutex<Till>>,
    store: State<'_, Store>,
    clock: State<'_, TillClock>,
) -> Result<(), CommandError> {
    let refuse = |message: String| CommandError {
        kind: ErrorKind::Update,
        message,
    };
    if let Some(blocker) = install_blocker(&till, &store, &clock).await? {
        return Err(refuse(format!("not now: {blocker}")));
    }
    let update = updater(&app)?
        .check()
        .await
        .map_err(|e| refuse(format!("update check failed: {e}")))?
        .ok_or_else(|| refuse("there is no update".into()))?;
    // The plugin checks the download's signature against the public key in tauri.conf.json before installing.
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| refuse(format!("the update was not installed: {e}")))?;
    app.restart()
}
// ANCHOR_END: update

// ANCHOR: mobile_update
/// On Android and iOS the app store updates the till, so the page's update commands answer for it (Book 4,
/// chapter 10). Same names and types as the desktop's, so the page needs no change.
#[cfg(mobile)]
#[tauri::command]
async fn check_update(app: AppHandle) -> Result<UpdateInfo, CommandError> {
    Ok(UpdateInfo {
        current: app.package_info().version.to_string(),
        available: None,
        notes: None,
        can_install_now: false,
        reason: "updates come from the app store".into(),
    })
}

#[cfg(mobile)]
#[tauri::command]
async fn install_update() -> Result<(), CommandError> {
    Err(CommandError {
        kind: ErrorKind::Update,
        message: "updates come from the app store".into(),
    })
}
// ANCHOR_END: mobile_update

// ANCHOR: crash_command
/// Where crash reports go: the app's log folder.
struct LogDir(std::path::PathBuf);

/// The newest crash report the cashier hasn't seen, if any: shown once, on the next start.
#[tauri::command]
fn crash_notice(dir: State<'_, LogDir>) -> Option<String> {
    diagnostics::take_crash_notice(&dir.0).map(|report| report.display().to_string())
}
// ANCHOR_END: crash_command

// ANCHOR: hardware_info
/// What the till is connected to, for its header.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[cfg_attr(
    test,
    derive(ts_rs::TS),
    ts(export, export_to = "../ui/src/lib/bindings/")
)]
#[serde(rename_all = "camelCase")]
pub struct HardwareInfo {
    pub printer: String,
    pub receipt_width: u32,
}

#[tauri::command]
fn hardware_info(
    printer: State<'_, Mutex<Box<dyn Printer>>>,
    settings: State<'_, Settings>,
) -> HardwareInfo {
    HardwareInfo {
        printer: printer.lock().expect("printer state poisoned").describe(),
        receipt_width: settings.receipt_width as u32,
    }
}
// ANCHOR_END: hardware_info

// ANCHOR: run
// ANCHOR: entry
// On Android and iOS, the app's native shell calls this function instead of main (Book 4, chapter 10).
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_updater::Builder::new().build());
    // ANCHOR_END: entry
    builder
        // ANCHOR: logging
        .plugin(
            tauri_plugin_log::Builder::new()
                .clear_targets()
                .targets([
                    Target::new(TargetKind::Stdout),
                    Target::new(TargetKind::LogDir {
                        file_name: Some("till".into()),
                    }),
                ])
                .level(log::LevelFilter::Info)
                .max_file_size(1_000_000) // about 1 MB, then a new file
                .rotation_strategy(RotationStrategy::KeepSome(10))
                .build(),
        )
        // ANCHOR_END: logging
        .setup(|app| {
            let version = app.package_info().version.to_string();
            let log_dir = app.path().app_log_dir()?;
            let clock = TillClock::from_env();
            let panic_clock = clock.clone();
            diagnostics::install_panic_hook(log_dir.clone(), version.clone(), move || {
                panic_clock.now().to_string()
            });
            app.manage(clock);
            app.manage(LogDir(log_dir));
            // The database lives in the app's own data folder, named after its identifier.
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let url = format!("sqlite://{}", dir.join("till.db").display());
            let (store, catalogue, next) = tauri::async_runtime::block_on(async {
                let store = Store::open(&url).await?;
                let catalogue = store.catalogue().await?;
                let next = store.next_invoice_number(FIRST_INVOICE).await?;
                Ok::<_, sqlx::Error>((store, catalogue, next))
            })?;
            app.manage(Mutex::new(Till::from_parts(catalogue, next)));
            let sync_store = store.clone();
            app.manage(store);
            // Settings live in the config folder; the printer they name becomes managed state too.
            let settings = Settings::load(&app.path().app_config_dir()?.join("settings.json"));
            app.manage(Mutex::new(settings.printer()));
            log::info!("till {version} started; {}", settings.printer().describe());
            // ANCHOR: start_sync
            // Book 4, chapter 4: the outbox's sender, for as long as the till runs.
            match settings.sync.clone() {
                Some(sync) => {
                    log::info!("sending sales to {}", sync.server);
                    let handle = app.handle().clone();
                    // A new catalogue goes to the till's state, and the page is told to reload its buttons.
                    let refresh = move |catalogue| {
                        handle
                            .state::<Mutex<Till>>()
                            .lock()
                            .expect("till state poisoned")
                            .set_catalogue(catalogue);
                        let _ = handle.emit("catalogue-changed", ());
                    };
                    let clock = app.state::<TillClock>().0.clone();
                    let log_dir = app.state::<LogDir>().0.clone();
                    tauri::async_runtime::spawn(sync::run(
                        sync_store,
                        sync::HttpUplink::new(sync),
                        clock,
                        log_dir,
                        refresh,
                    ));
                }
                None => log::info!("no \"sync\" in settings.json: sales stay in the outbox"),
            }
            // ANCHOR_END: start_sync
            app.manage(settings);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            catalogue,
            add_to_cart,
            scan,
            set_quantity,
            remove_line,
            clear_cart,
            checkout,
            day_summary,
            void_invoice,
            x_reading,
            z_reading,
            verify_journal,
            check_update,
            install_update,
            crash_notice,
            hardware_info
        ])
        .run(tauri::generate_context!())
        .expect("error while running the till");
}
// ANCHOR_END: run

#[cfg(test)]
mod tests {
    use super::*;
    use store::VoidRefused;

    // ANCHOR: error_test
    #[test]
    fn errors_reach_the_page_as_kind_and_message() {
        let error = CommandError::from(TillError::MisreadBarcode("4801000000031".into()));
        let json = serde_json::to_string(&error).unwrap();
        assert_eq!(
            json,
            r#"{"kind":"misreadBarcode","message":"barcode 4801000000031 was misread (wrong check digit): scan it again"}"#
        );
    }
    // ANCHOR_END: error_test

    // ANCHOR: store_test
    /// One sale through the store, the way the checkout command does it.
    async fn sell(store: &Store, till: &mut Till, product: usize) -> u64 {
        let sale = store.begin_sale(FIRST_INVOICE).await.unwrap();
        till.add(product).unwrap();
        let at = pos_core::sample::at(9, 42);
        let (invoice, view) = till
            .checkout_numbered(sale.number(), at, &Default::default(), 32)
            .unwrap();
        sale.save(&invoice, &view.receipt, "{}").await.unwrap();
        invoice.number
    }

    #[tokio::test]
    async fn sales_survive_in_the_store() {
        let store = Store::open("sqlite::memory:").await.unwrap();
        assert_eq!(store.catalogue().await.unwrap().len(), 6); // seeded on first open
        let mut till = Till::from_parts(store.catalogue().await.unwrap(), FIRST_INVOICE);
        assert_eq!(sell(&store, &mut till, 0).await, 1_024);
        assert_eq!(
            store.next_invoice_number(FIRST_INVOICE).await.unwrap(),
            1_025
        );
        let day = store.day_summary("2026-12-15").await.unwrap();
        assert_eq!(
            (day.sales, day.total.to_string()),
            (1, "150.00".to_string())
        );
    }
    // ANCHOR_END: store_test

    // ANCHOR: series_test
    #[tokio::test]
    async fn an_abandoned_sale_uses_no_number() {
        let store = Store::open("sqlite::memory:").await.unwrap();
        let mut till = Till::from_parts(store.catalogue().await.unwrap(), FIRST_INVOICE);
        let sale = store.begin_sale(FIRST_INVOICE).await.unwrap();
        assert_eq!(sale.number(), 1_024);
        drop(sale); // refused, or the till crashed before saving: rolled back
        assert_eq!(sell(&store, &mut till, 0).await, 1_024); // the same number, no gap
        assert_eq!(sell(&store, &mut till, 1).await, 1_025);
    }

    #[tokio::test]
    async fn a_void_keeps_the_number_and_is_counted_apart() {
        let store = Store::open("sqlite::memory:").await.unwrap();
        let mut till = Till::from_parts(store.catalogue().await.unwrap(), FIRST_INVOICE);
        let (first, second) = (
            sell(&store, &mut till, 0).await,
            sell(&store, &mut till, 1).await,
        );

        let at = "2026-12-15 09:50";
        let void = |n, reason| store.void_sale(n, at, reason);
        assert!(matches!(void(first, " ").await, Err(VoidRefused::NoReason)));
        assert!(matches!(
            void(9_999, "typo").await,
            Err(VoidRefused::NoSuchInvoice(9_999))
        ));
        void(first, "wrong item rung up").await.unwrap();
        assert!(matches!(
            void(first, "again").await,
            Err(VoidRefused::AlreadyVoided(_))
        ));

        let day = store.day_summary("2026-12-15").await.unwrap();
        assert_eq!(
            (day.sales, day.total.to_string()),
            (1, "165.00".to_string())
        ); // the iced coffee, invoice 1025
        assert_eq!(
            (day.voids, day.voided.to_string()),
            (1, "150.00".to_string())
        );
        assert_eq!(second, 1_025);
        assert_eq!(sell(&store, &mut till, 2).await, 1_026); // the voided number is never reused
    }
    // ANCHOR_END: series_test

    // ANCHOR: reading_test
    #[tokio::test]
    async fn z_readings_close_periods_and_carry_the_grand_total() {
        let store = Store::open("sqlite::memory:").await.unwrap();
        let mut till = Till::from_parts(store.catalogue().await.unwrap(), FIRST_INVOICE);
        sell(&store, &mut till, 0).await; // ₱150, invoice 1024
        let voided = sell(&store, &mut till, 1).await; // ₱165, invoice 1025, voided below
        sell(&store, &mut till, 4).await; // ₱120 bananas, VAT-exempt, invoice 1026
        store
            .void_sale(voided, "2026-12-15 12:00", "wrong item")
            .await
            .unwrap();

        let x = store.x_reading("2026-12-15 13:00").await.unwrap();
        assert_eq!(
            (x.z_counter, x.invoices, x.sales, x.voids),
            (1, Some((1_024, 1_026)), 2, 1)
        );
        assert_eq!(
            (x.net.to_string(), x.exempt.to_string()),
            ("270.00".into(), "120.00".into())
        );
        assert_eq!(store.x_reading("2026-12-15 13:01").await.unwrap().sales, 2); // X changes nothing

        let (z1, text) = store.z_reading("2026-12-15 21:00", 32).await.unwrap();
        assert_eq!(
            (z1.z_counter, z1.new_grand_total.to_string()),
            (1, "270.00".into())
        );
        assert!(text.starts_with("           Z READING"));

        sell(&store, &mut till, 0).await; // the next day: ₱150, invoice 1027
        let (z2, _) = store.z_reading("2026-12-16 21:00", 32).await.unwrap();
        assert_eq!(
            (z2.z_counter, z2.invoices, z2.sales),
            (2, Some((1_027, 1_027)), 1)
        );
        assert_eq!(z2.old_grand_total, z1.new_grand_total); // carried forward
        assert_eq!(z2.new_grand_total.to_string(), "420.00");

        let (z3, _) = store.z_reading("2026-12-17 21:00", 32).await.unwrap(); // a day with no sales
        assert_eq!((z3.z_counter, z3.invoices, z3.sales), (3, None, 0));
        assert_eq!(z3.new_grand_total, z2.new_grand_total);
    }
    // ANCHOR_END: reading_test

    // ANCHOR: journal_test
    #[tokio::test]
    async fn the_journal_refuses_edits_and_shows_tampering() {
        let store = Store::open("sqlite::memory:").await.unwrap();
        let mut till = Till::from_parts(store.catalogue().await.unwrap(), FIRST_INVOICE);
        sell(&store, &mut till, 0).await;
        let second = sell(&store, &mut till, 1).await;
        store
            .void_sale(second, "2026-12-15 12:00", "wrong item")
            .await
            .unwrap();
        store.z_reading("2026-12-15 21:00", 32).await.unwrap();
        let intact = journal::Check::Intact { entries: 4 }; // two invoices, a void, a Z reading
        assert_eq!(store.verify_journal().await.unwrap(), intact);
        let (_, z) = store.z_reading("2026-12-15 21:05", 32).await.unwrap(); // prints the journal's head
        println!("{z}");
        let intact = journal::Check::Intact { entries: 5 };
        assert_eq!(store.verify_journal().await.unwrap(), intact);

        let edit =
            "UPDATE journal SET document = replace(document, '165.00', '16.50') WHERE seq = 2";
        let refused = sqlx::query(edit).execute(store.pool()).await.unwrap_err();
        assert!(refused.to_string().contains("append-only"), "{refused}");

        // Someone with the file drops the trigger and edits anyway: the chain shows where.
        sqlx::query("DROP TRIGGER journal_no_update")
            .execute(store.pool())
            .await
            .unwrap();
        sqlx::query(edit).execute(store.pool()).await.unwrap();
        let broken = journal::Check::BrokenAt { seq: 2 };
        assert_eq!(store.verify_journal().await.unwrap(), broken);
    }
    // ANCHOR_END: journal_test

    // ANCHOR: update_test
    #[tokio::test]
    async fn updates_wait_until_the_day_is_closed() {
        let store = Store::open("sqlite::memory:").await.unwrap();
        let mut till = Till::from_parts(store.catalogue().await.unwrap(), FIRST_INVOICE);
        let today = "2026-12-15";
        assert!(!store.day_closed(today).await.unwrap()); // no Z reading yet
        sell(&store, &mut till, 0).await;
        store.z_reading("2026-12-15 21:00", 32).await.unwrap();
        assert!(store.day_closed(today).await.unwrap());
        sell(&store, &mut till, 1).await; // a late sale after the Z reading reopens the day
        assert!(!store.day_closed(today).await.unwrap());
        store.z_reading("2026-12-15 21:30", 32).await.unwrap();
        assert!(store.day_closed(today).await.unwrap());
        assert!(!store.day_closed("2026-12-16").await.unwrap()); // tomorrow isn't closed yet
    }

    /// The public key from tauri.conf.json, as the updater plugin reads it: base64 of a minisign key file.
    fn update_public_key() -> minisign_verify::PublicKey {
        use base64::Engine;
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let encoded = config["plugins"]["updater"]["pubkey"].as_str().unwrap();
        let text = base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .unwrap();
        minisign_verify::PublicKey::decode(std::str::from_utf8(&text).unwrap()).unwrap()
    }

    #[test]
    fn only_a_signed_unchanged_update_verifies() {
        use base64::Engine;
        let sig = include_str!("../tests/fixtures/update-demo.bin.sig");
        let sig = base64::engine::general_purpose::STANDARD
            .decode(sig.trim())
            .unwrap();
        let sig = minisign_verify::Signature::decode(std::str::from_utf8(&sig).unwrap()).unwrap();
        let package = include_bytes!("../tests/fixtures/update-demo.bin").to_vec();
        let key = update_public_key();
        assert!(key.verify(&package, &sig, false).is_ok());

        let mut tampered = package.clone();
        tampered[0] ^= 1; // one bit changed in transit, or by someone else
        assert!(key.verify(&tampered, &sig, false).is_err());
    }
    // ANCHOR_END: update_test

    // ANCHOR: acl_test
    /// Sends one IPC call from `page`, as the page's JavaScript would, and returns Tauri's answer.
    fn call(
        page: &tauri::WebviewWindow<tauri::test::MockRuntime>,
        cmd: &str,
    ) -> Result<(), String> {
        let request = tauri::webview::InvokeRequest {
            cmd: cmd.into(),
            callback: tauri::ipc::CallbackFn(0),
            error: tauri::ipc::CallbackFn(1),
            // the page's own origin: Windows serves it from http://tauri.localhost (chapter 21 found this in CI)
            url: if cfg!(windows) {
                "http://tauri.localhost"
            } else {
                "tauri://localhost"
            }
            .parse()
            .unwrap(),
            body: tauri::ipc::InvokeBody::default(),
            headers: Default::default(),
            invoke_key: tauri::test::INVOKE_KEY.to_string(),
        };
        tauri::test::get_ipc_response(page, request)
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    #[test]
    fn the_page_may_call_only_what_its_capability_grants() {
        // The real tauri.conf.json and capabilities/, with a mock window system instead of a screen.
        let app = tauri::test::mock_builder()
            .invoke_handler(tauri::generate_handler![hardware_info])
            .build(tauri::generate_context!(test = true))
            .unwrap();
        app.manage(Mutex::new(Settings::default().printer()));
        app.manage(Settings::default());
        let main = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        let other = tauri::WebviewWindowBuilder::new(&app, "other", Default::default())
            .build()
            .unwrap();

        assert_eq!(call(&main, "hardware_info"), Ok(())); // granted to "main"
        let refused = [
            call(&main, "plugin:path|resolve_directory"), // a core command the capability doesn't grant
            call(&other, "hardware_info"),                // a window no capability names
        ];
        for answer in refused {
            let message = answer.unwrap_err();
            println!("refused: {message}");
            assert!(message.contains("not allowed"), "{message}");
        }
    }
    // ANCHOR_END: acl_test
}
