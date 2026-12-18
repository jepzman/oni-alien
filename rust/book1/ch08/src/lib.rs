//! Book 1, Chapter 8 · Strings, slices and collections: the catalogue and the day's tally.
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Product {
    pub name: String,
    pub price_centavos: i64,
}

// ANCHOR: normalise
/// Cleans a product name typed at the back office: trims the ends and squeezes runs of spaces.
/// Takes `&str`, so it accepts a `String`, a literal or part of either.
pub fn normalise_name(typed: &str) -> String {
    let mut clean = String::new();
    for word in typed.split_whitespace() {
        if !clean.is_empty() {
            clean.push(' ');
        }
        clean.push_str(word);
    }
    clean
}
// ANCHOR_END: normalise

// ANCHOR: catalogue
/// Every product the shop sells, found by barcode.
#[derive(Debug, Default)]
pub struct Catalogue {
    by_barcode: HashMap<u64, Product>,
}

impl Catalogue {
    pub fn new() -> Catalogue {
        Catalogue {
            by_barcode: HashMap::new(),
        }
    }

    /// Adds or replaces a product; returns the old one if the barcode was already there.
    pub fn add(&mut self, barcode: u64, product: Product) -> Option<Product> {
        self.by_barcode.insert(barcode, product)
    }

    pub fn find(&self, barcode: u64) -> Option<&Product> {
        self.by_barcode.get(&barcode)
    }

    pub fn len(&self) -> usize {
        self.by_barcode.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_barcode.is_empty()
    }
}
// ANCHOR_END: catalogue

// ANCHOR: tally
/// How many of each barcode were sold today, from the scans in the order they happened.
pub fn tally(scans: &[u64]) -> HashMap<u64, u32> {
    let mut counts = HashMap::new();
    for &barcode in scans {
        *counts.entry(barcode).or_insert(0) += 1;
    }
    counts
}
// ANCHOR_END: tally

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: tests
    #[test]
    fn names_are_cleaned() {
        assert_eq!(normalise_name("  Ensaymada,   ube "), "Ensaymada, ube");
        assert_eq!(normalise_name("Piña juice"), "Piña juice");
    }

    #[test]
    fn find_by_barcode() {
        let mut catalogue = Catalogue::new();
        let coffee = Product {
            name: "Ground coffee 250 g".into(),
            price_centavos: 39_500,
        };
        assert_eq!(catalogue.add(4_801_234_567_897, coffee), None);
        assert_eq!(
            catalogue.find(4_801_234_567_897).map(|p| p.price_centavos),
            Some(39_500)
        );
        assert_eq!(catalogue.find(4_809_876_543_217), None);
    }

    #[test]
    fn tally_counts_repeats() {
        let counts = tally(&[11, 22, 11, 11]);
        assert_eq!(counts[&11], 3);
        assert_eq!(counts.get(&22), Some(&1));
        assert_eq!(counts.get(&33), None);
    }
    // ANCHOR_END: tests
}
