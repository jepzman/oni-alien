//! The back office (Book 3): an Axum server the tills, the owner and the accountant talk to, and from chapter 10 the
//! web app the shop's staff use, in Rust as well.
//!
//! One crate, two builds. With the `ssr` feature (the default) it's the server: everything below. With
//! `--no-default-features --features csr` it's the web app, compiled to WebAssembly by trunk: only `catalogue`
//! (the types and rules both sides share) and `web`.

// ANCHOR: modules
pub mod catalogue;
pub mod web;

#[cfg(feature = "ssr")]
pub mod auth;
#[cfg(feature = "ssr")]
pub mod db;
#[cfg(feature = "ssr")]
pub mod errors;
#[cfg(feature = "ssr")]
mod server;
#[cfg(feature = "ssr")]
pub mod telemetry;
#[cfg(feature = "ssr")]
pub use server::{AppState, app};
// ANCHOR_END: modules
