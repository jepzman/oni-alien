//! Products, and the catalogue that finds them by barcode.
use std::collections::HashMap;

use crate::money::Pesos;

mod barcode; // src/catalogue/barcode.rs
pub use barcode::Barcode;

// ANCHOR: catalogue
#[derive(Debug, Clone, PartialEq)]
pub struct Product {
    pub name: String,
    pub price: Pesos,
}

/// The catalogue keeps its map private: callers go through `add` and `find`, which check barcodes.
#[derive(Debug, Default)]
pub struct Catalogue {
    by_barcode: HashMap<Barcode, Product>,
}

impl Catalogue {
    pub fn new() -> Catalogue {
        Catalogue::default()
    }

    /// Adds a product; refuses a barcode whose check digit is wrong.
    pub fn add(&mut self, barcode: Barcode, product: Product) -> bool {
        if !barcode.is_valid() {
            return false;
        }
        self.by_barcode.insert(barcode, product);
        true
    }

    pub fn find(&self, barcode: Barcode) -> Option<&Product> {
        self.by_barcode.get(&barcode)
    }
}
// ANCHOR_END: catalogue
