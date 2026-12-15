//! The till as a Tauri app. The commands are thin: each locks the till's state, calls one method of
//! `Till`, and returns what the screen needs, or an error the screen can show.
use std::sync::Mutex;

use serde::Serialize;
use tauri::State;

pub mod till;
use till::{CartView, ProductView, Till, TillError};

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

// ANCHOR: run
pub fn run() {
    tauri::Builder::default()
        .manage(Mutex::new(Till::new()))
        .invoke_handler(tauri::generate_handler![
            catalogue,
            add_to_cart,
            scan,
            set_quantity,
            remove_line,
            clear_cart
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
}
