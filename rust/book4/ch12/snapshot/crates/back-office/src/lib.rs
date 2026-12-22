//! The back office (Book 3): an Axum server the tills, the owner and the accountant talk to, and from chapter 10 the
//! web app the shop's staff use, in Rust as well.
//!
//! One crate, two builds (chapter 11). With the `ssr` feature (the default) it's the server: everything below,
//! including the web app rendered to HTML. With `hydrate` (cargo-leptos builds it for wasm32) it's the browser half:
//! only `catalogue` (the types and rules both sides share) and `web`, which takes over the server's HTML.

// ANCHOR: modules
pub mod catalogue;
pub mod reports;
pub mod web;

#[cfg(feature = "ssr")]
pub mod audit;
#[cfg(feature = "ssr")]
pub mod auth;
#[cfg(feature = "ssr")]
pub mod books;
#[cfg(feature = "ssr")]
pub mod config;
#[cfg(feature = "ssr")]
pub mod db;
#[cfg(feature = "ssr")]
pub mod einvoice;
#[cfg(feature = "ssr")]
pub mod errors;
#[cfg(feature = "ssr")]
pub mod field;
#[cfg(feature = "ssr")]
pub mod inventory;
#[cfg(feature = "ssr")]
pub mod ledger;
#[cfg(feature = "ssr")]
pub mod posting;
#[cfg(feature = "ssr")]
pub mod releases;
#[cfg(feature = "ssr")]
pub mod review;
#[cfg(feature = "ssr")]
mod server;
#[cfg(feature = "ssr")]
pub mod taxes;
#[cfg(feature = "ssr")]
pub mod telemetry;
#[cfg(feature = "ssr")]
pub use server::{AppState, app};

/// The browser's entry point: wasm-bindgen exports it, and the page's hydration script calls it once the module
/// has loaded. Leptos walks the server's HTML and attaches the components' signals and listeners to it.
#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once(); // a panic shows its message in the browser's console
    leptos::mount::hydrate_body(web::App);
}
// ANCHOR_END: modules
