//! The till as a Tauri app. The commands are thin: each locks the till's state, calls one method of
//! `Till`, and returns what the screen needs.
use std::sync::Mutex;

use tauri::State;

pub mod till;
use till::{CartView, ProductView, Till};

// ANCHOR: commands
#[tauri::command]
fn catalogue(till: State<'_, Mutex<Till>>) -> Vec<ProductView> {
    till.lock().expect("till state poisoned").catalogue()
}

#[tauri::command]
fn add_to_cart(id: usize, till: State<'_, Mutex<Till>>) -> Result<CartView, String> {
    till.lock().expect("till state poisoned").add(id)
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
        .invoke_handler(tauri::generate_handler![catalogue, add_to_cart, clear_cart])
        .run(tauri::generate_context!())
        .expect("error while running the till");
}
// ANCHOR_END: run
