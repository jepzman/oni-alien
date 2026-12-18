//! The catalogue's types and rules: what the API sends and receives, and the checks every change must pass.
//! The products themselves live in Postgres (chapter 3, db.rs).
use pos_core::Money;

use serde::{Deserialize, Serialize};

/// One field that failed validation, by name, with a message a person can act on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FieldError {
    pub field: &'static str,
    pub message: String,
}

// ANCHOR: types
/// A product as the API sends it. Money goes over the wire as text ("150.00"), never as a float. The web app
/// (chapter 10) reads it back with the same type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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

/// Money as the API writes it: "1150.00", no thousands separator, so programs can read it back with one parse.
/// (`Money`'s own display, "1,150.00", is for people: receipts and screens.)
pub fn api_amount(m: Money) -> String {
    pos_protocol::amount_text(m) // one text format for amounts, shared with the tills (Book 4, chapter 3)
}

/// Why the back office refused a change.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    NoSuchProduct(String),
    AlreadyExists(String),
    /// Every field that failed, not just the first: a client fixes them all in one go.
    Invalid(Vec<FieldError>),
    /// The ledger (chapter 14): no journal entry with this number.
    NoSuchEntry(i64),
    /// The ledger: this entry was reversed already, by the entry given.
    AlreadyReversed {
        entry: i64,
        by: i64,
    },
    /// The tills' postings (chapter 15): something the request refers to doesn't exist.
    Missing(String),
    /// The tills' postings: the request clashes with what's already recorded.
    Conflict(String),
}

// ANCHOR: valid
/// A product that passed every check, ready for the database: the price is `Money` now, not text.
#[derive(Debug, PartialEq, Eq)]
pub struct ValidProduct {
    pub barcode: String,
    pub name: String,
    pub price: Money,
    pub vat: char,
}

/// Checks every field of a new product, collecting every problem, before anything is written.
pub fn validate(new: NewProduct) -> Result<ValidProduct, Refused> {
    let mut errors = Vec::new();
    let mut problem = |field, message: &str| {
        errors.push(FieldError {
            field,
            message: message.to_string(),
        })
    };
    let barcode = new.barcode.trim().to_string();
    if barcode.len() != 13 || !barcode.chars().all(|c| c.is_ascii_digit()) {
        problem("barcode", "must be 13 digits");
    }
    let name = new.name.trim().to_string();
    if name.is_empty() {
        problem("name", "must not be empty");
    } else if name.chars().count() > 80 {
        problem(
            "name",
            "must be at most 80 characters, to fit a receipt line",
        );
    }
    let price = parse_price(&new.price);
    if let Err(e) = &price {
        problem("price", &e.message);
    }
    if !matches!(new.vat, 'V' | 'E' | 'Z') {
        problem(
            "vat",
            "must be V (VATable), E (VAT-exempt) or Z (zero-rated)",
        );
    }
    match price {
        Ok(price) if errors.is_empty() => Ok(ValidProduct {
            barcode,
            name,
            price,
            vat: new.vat,
        }),
        _ => Err(Refused::Invalid(errors)),
    }
}

/// A price from the API: pesos and centavos as text, never negative.
pub fn parse_price(text: &str) -> Result<Money, FieldError> {
    match Money::parse(text) {
        Ok(price) if price >= Money::ZERO => Ok(price),
        Ok(_) => Err(FieldError {
            field: "price",
            message: "must not be negative".into(),
        }),
        Err(_) => Err(FieldError {
            field: "price",
            message: format!("{text:?} is not an amount like 150 or 150.50"),
        }),
    }
}
// ANCHOR_END: valid

/// The sample shop's products, the same as the till's (Book 2), for an empty database.
pub const SAMPLE: [(&str, &str, &str, char); 6] = [
    ("4801000000016", "Cappuccino 12 oz", "150", 'V'),
    ("4801000000023", "Iced coffee 16 oz", "165", 'V'),
    ("4801000000030", "Ensaymada, ube", "85", 'V'),
    ("4801000000047", "Pandesal, 10 pcs", "50", 'V'),
    ("4802000000051", "Lakatan bananas, kg", "120", 'E'),
    ("4801000000061", "Ground coffee 250 g", "395", 'V'),
];

/// The sample product the till treats as not taking a senior citizen or PWD discount (Book 2's catalogue). Which
/// goods the laws cover is still to verify (docs/pos-reference.md); the back office records it since Book 4.
pub const SAMPLE_NOT_DISCOUNTABLE: &str = "4801000000061";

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
    fn every_problem_is_reported_at_once() {
        let new = |barcode: &str, name: &str, price: &str, vat| NewProduct {
            barcode: barcode.into(),
            name: name.into(),
            price: price.into(),
            vat,
        };
        let fields = |r: Result<ValidProduct, Refused>| match r {
            Err(Refused::Invalid(errors)) => {
                errors.into_iter().map(|e| e.field).collect::<Vec<_>>()
            }
            other => panic!("expected Invalid, got {other:?}"),
        };
        assert_eq!(
            fields(validate(new("48010", " ", "12.345", 'X'))),
            ["barcode", "name", "price", "vat"]
        );
        assert_eq!(
            fields(validate(new("4801000000085", "Polvoron", "-12", 'V'))),
            ["price"]
        );
        let ok = validate(new("4801000000085", " Polvoron ", "12", 'V')).unwrap();
        assert_eq!((ok.name.as_str(), ok.price), ("Polvoron", Money::pesos(12)));
    }
    // ANCHOR_END: tests
}
