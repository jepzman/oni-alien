//! The till as a Tauri app. The commands are thin: each locks the till's state, calls one method of
//! `Till`, and returns what the screen needs, or an error the screen can show.
use std::sync::Mutex;
use std::time::Duration;

use pos_core::Invoice;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

pub mod store;
pub mod till;
use store::Store;
use till::{CartView, CheckoutView, ProductView, Till, TillError};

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
    Storage,
}

impl CommandError {
    fn storage(error: sqlx::Error) -> CommandError {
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
    Printing { invoice_number: String },
    Printed { invoice_number: String },
}
// ANCHOR_END: events

// ANCHOR: checkout
/// Issues the invoice, answers the page at once, and prints in the background.
#[tauri::command]
async fn checkout(
    app: AppHandle,
    till: State<'_, Mutex<Till>>,
    store: State<'_, Store>,
) -> Result<CheckoutView, CommandError> {
    let (invoice, view) = {
        let mut till = till.lock().expect("till state poisoned");
        till.checkout(9, 42)? // the till uses Book 1's sample date until chapter 12 gives it a clock
    }; // the lock is released here, before anything slow happens
    store
        .save_sale(&invoice, &view.receipt)
        .await
        .map_err(CommandError::storage)?; // saved before we say "done"
    tauri::async_runtime::spawn_blocking(move || print_receipt(&app, &invoice));
    Ok(view)
}

/// Stands in for the receipt printer until chapter 7: takes as long as a real one, and reports progress.
fn print_receipt(app: &AppHandle, invoice: &Invoice) {
    let invoice_number = invoice.number_text();
    let _ = app.emit(
        "printer",
        PrinterEvent::Printing {
            invoice_number: invoice_number.clone(),
        },
    );
    std::thread::sleep(Duration::from_millis(1_500));
    let _ = app.emit("printer", PrinterEvent::Printed { invoice_number });
}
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
}

#[tauri::command]
async fn day_summary(store: State<'_, Store>) -> Result<DaySummary, CommandError> {
    let (sales, total) = store
        .day_summary("2026-12-15")
        .await
        .map_err(CommandError::storage)?;
    Ok(DaySummary {
        sales: u32::try_from(sales).unwrap_or(u32::MAX),
        total: total.to_string(),
    })
}
// ANCHOR_END: summary

// ANCHOR: run
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // The database lives in the app's own data folder, named after its identifier.
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let url = format!("sqlite://{}", dir.join("till.db").display());
            let (store, catalogue, next) = tauri::async_runtime::block_on(async {
                let store = Store::open(&url).await?;
                let catalogue = store.catalogue().await?;
                let next = store.next_invoice_number(1_024).await?;
                Ok::<_, sqlx::Error>((store, catalogue, next))
            })?;
            app.manage(Mutex::new(Till::from_parts(catalogue, next)));
            app.manage(store);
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
            day_summary
        ])
        .run(tauri::generate_context!())
        .expect("error while running the till");
}
// ANCHOR_END: run

#[cfg(test)]
mod tests {
    use super::*;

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
    #[tokio::test]
    async fn sales_survive_in_the_store() {
        let store = Store::open("sqlite::memory:").await.unwrap();
        assert_eq!(store.catalogue().await.unwrap().len(), 6); // seeded on first open
        assert_eq!(store.next_invoice_number(1_024).await.unwrap(), 1_024);

        let mut till = Till::from_parts(store.catalogue().await.unwrap(), 1_024);
        till.add(0).unwrap();
        let (invoice, view) = till.checkout(9, 42).unwrap();
        store.save_sale(&invoice, &view.receipt).await.unwrap();

        assert_eq!(store.next_invoice_number(1_024).await.unwrap(), 1_025);
        let (sales, total) = store.day_summary("2026-12-15").await.unwrap();
        assert_eq!((sales, total.to_string()), (1, "150.00".to_string()));
    }
    // ANCHOR_END: store_test
}
