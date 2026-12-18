//! Book 1, Chapter 14 · Modules: the POS core split by subject.
// ANCHOR: lib
pub mod catalogue; // src/catalogue.rs, which has a submodule of its own
pub mod money; // src/money.rs
mod rounding; // src/rounding.rs: private, only this crate uses it

// Re-exports: callers write b1_ch14::Pesos instead of b1_ch14::money::Pesos.
pub use catalogue::{Catalogue, Product};
pub use money::Pesos;
// ANCHOR_END: lib
