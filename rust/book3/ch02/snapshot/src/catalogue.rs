//! The catalogue the back office serves: products by barcode, with their prices and VAT treatment.
//! Held in memory for now; chapter 3 moves it into Postgres.
use std::collections::BTreeMap;

use pos_core::{Money, TaxTreatment};
use serde::{Deserialize, Serialize};

// ANCHOR: types
/// A product as the API sends it. Money goes over the wire as text ("150.00"), never as a float.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Product {
    pub barcode: String,
    pub name: String,
    pub price: String,
    /// "V" VATable, "E" VAT-exempt, "Z" zero-rated, as on the invoice.
    pub vat: char,
}

/// What a client sends to add a product.
#[derive(Debug, Deserialize)]
pub struct NewProduct {
    pub barcode: String,
    pub name: String,
    pub price: String,
    pub vat: char,
}
// ANCHOR_END: types

struct Entry {
    name: String,
    price: Money,
    treatment: TaxTreatment,
}

/// Why the catalogue refused a change. Chapter 4 turns these into proper HTTP error responses.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    NotABarcode(String),
    NoName,
    BadPrice(String),
    BadVat(char),
    AlreadyExists(String),
    NoSuchProduct(String),
}

#[derive(Default)]
pub struct Catalogue {
    products: BTreeMap<String, Entry>,
}

/// Money as the API writes it: "1150.00", no thousands separator, so programs can read it back with one parse.
/// (`Money`'s own display, "1,150.00", is for people: receipts and screens.)
pub fn api_amount(m: Money) -> String {
    let c = m.as_centavos();
    format!(
        "{}{}.{:02}",
        if c < 0 { "-" } else { "" },
        c.abs() / 100,
        c.abs() % 100
    )
}

fn marker(t: TaxTreatment) -> char {
    match t {
        TaxTreatment::Vatable => 'V',
        TaxTreatment::Exempt => 'E',
        TaxTreatment::ZeroRated => 'Z',
    }
}

impl Catalogue {
    /// The sample shop's products, the same as the till's (Book 2).
    pub fn sample() -> Catalogue {
        let mut c = Catalogue::default();
        for (barcode, name, price, vat) in [
            ("4801000000016", "Cappuccino 12 oz", "150", 'V'),
            ("4801000000023", "Iced coffee 16 oz", "165", 'V'),
            ("4801000000030", "Ensaymada, ube", "85", 'V'),
            ("4801000000047", "Pandesal, 10 pcs", "50", 'V'),
            ("4802000000051", "Lakatan bananas, kg", "120", 'E'),
            ("4801000000061", "Ground coffee 250 g", "395", 'V'),
        ] {
            let new = NewProduct {
                barcode: barcode.into(),
                name: name.into(),
                price: price.into(),
                vat,
            };
            c.add(new).expect("the sample products are valid");
        }
        c
    }

    fn view(barcode: &str, e: &Entry) -> Product {
        Product {
            barcode: barcode.into(),
            name: e.name.clone(),
            price: api_amount(e.price),
            vat: marker(e.treatment),
        }
    }

    // ANCHOR: queries
    /// Products whose name contains `search` (any case), in barcode order, one page at a time.
    pub fn list(&self, search: Option<&str>, page: usize, per_page: usize) -> Vec<Product> {
        let search = search.map(str::to_lowercase);
        self.products
            .iter()
            .filter(|(_, e)| {
                search
                    .as_ref()
                    .is_none_or(|s| e.name.to_lowercase().contains(s))
            })
            .skip(page.saturating_sub(1) * per_page)
            .take(per_page)
            .map(|(b, e)| Catalogue::view(b, e))
            .collect()
    }

    pub fn get(&self, barcode: &str) -> Option<Product> {
        self.products
            .get(barcode)
            .map(|e| Catalogue::view(barcode, e))
    }
    // ANCHOR_END: queries

    // ANCHOR: changes
    /// Adds a product, checking every field first.
    pub fn add(&mut self, new: NewProduct) -> Result<Product, Refused> {
        let barcode = new.barcode.trim().to_string();
        if barcode.len() != 13 || !barcode.chars().all(|c| c.is_ascii_digit()) {
            return Err(Refused::NotABarcode(barcode));
        }
        if new.name.trim().is_empty() {
            return Err(Refused::NoName);
        }
        let price = Money::parse(&new.price).map_err(|_| Refused::BadPrice(new.price.clone()))?;
        let treatment = match new.vat {
            'V' => TaxTreatment::Vatable,
            'E' => TaxTreatment::Exempt,
            'Z' => TaxTreatment::ZeroRated,
            other => return Err(Refused::BadVat(other)),
        };
        if self.products.contains_key(&barcode) {
            return Err(Refused::AlreadyExists(barcode));
        }
        let entry = Entry {
            name: new.name.trim().to_string(),
            price,
            treatment,
        };
        let product = Catalogue::view(&barcode, &entry);
        self.products.insert(barcode, entry);
        Ok(product)
    }

    /// Changes one product's price.
    pub fn set_price(&mut self, barcode: &str, price: &str) -> Result<Product, Refused> {
        let price = Money::parse(price).map_err(|_| Refused::BadPrice(price.into()))?;
        let entry = self
            .products
            .get_mut(barcode)
            .ok_or_else(|| Refused::NoSuchProduct(barcode.into()))?;
        entry.price = price;
        Ok(Catalogue::view(barcode, entry))
    }
    // ANCHOR_END: changes
}

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: tests
    #[test]
    fn amounts_go_over_the_wire_without_separators() {
        assert_eq!(api_amount(Money::centavos(115_000)), "1150.00");
        assert_eq!(api_amount(Money::centavos(5)), "0.05");
    }

    #[test]
    fn every_field_is_checked_before_anything_changes() {
        let mut c = Catalogue::sample();
        let new = |barcode: &str, price: &str, vat| NewProduct {
            barcode: barcode.into(),
            name: "Polvoron".into(),
            price: price.into(),
            vat,
        };
        assert_eq!(
            c.add(new("48010", "12", 'V')),
            Err(Refused::NotABarcode("48010".into()))
        );
        assert_eq!(
            c.add(new("4801000000085", "12.345", 'V')),
            Err(Refused::BadPrice("12.345".into()))
        );
        assert_eq!(
            c.add(new("4801000000085", "12", 'X')),
            Err(Refused::BadVat('X'))
        );
        assert_eq!(c.list(None, 1, 100).len(), 6); // nothing was added
        assert!(c.add(new("4801000000085", "12", 'V')).is_ok());
        assert_eq!(c.list(Some("polv"), 1, 100).len(), 1);
    }
    // ANCHOR_END: tests
}
