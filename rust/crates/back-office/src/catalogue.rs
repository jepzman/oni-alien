//! The catalogue's types and rules: what the API sends and receives, and the checks every change must pass.
//! The products themselves live in Postgres (chapter 3, db.rs).
use pos_core::Money;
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

/// Why the back office refused a change. Chapter 4 turns these into proper HTTP error responses.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    NotABarcode(String),
    NoName,
    BadPrice(String),
    BadVat(char),
    AlreadyExists(String),
    NoSuchProduct(String),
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

/// Checks every field of a new product, before anything is written.
pub fn validate(new: NewProduct) -> Result<ValidProduct, Refused> {
    let barcode = new.barcode.trim().to_string();
    if barcode.len() != 13 || !barcode.chars().all(|c| c.is_ascii_digit()) {
        return Err(Refused::NotABarcode(barcode));
    }
    let name = new.name.trim().to_string();
    if name.is_empty() {
        return Err(Refused::NoName);
    }
    let price = parse_price(&new.price)?;
    if !matches!(new.vat, 'V' | 'E' | 'Z') {
        return Err(Refused::BadVat(new.vat));
    }
    Ok(ValidProduct {
        barcode,
        name,
        price,
        vat: new.vat,
    })
}

/// A price from the API: pesos and centavos as text, never negative.
pub fn parse_price(text: &str) -> Result<Money, Refused> {
    match Money::parse(text) {
        Ok(price) if price >= Money::ZERO => Ok(price),
        _ => Err(Refused::BadPrice(text.to_string())),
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
    fn every_field_is_checked() {
        let new = |barcode: &str, price: &str, vat| NewProduct {
            barcode: barcode.into(),
            name: " Polvoron ".into(),
            price: price.into(),
            vat,
        };
        assert_eq!(
            validate(new("48010", "12", 'V')),
            Err(Refused::NotABarcode("48010".into()))
        );
        assert_eq!(
            validate(new("4801000000085", "12.345", 'V')),
            Err(Refused::BadPrice("12.345".into()))
        );
        assert_eq!(
            validate(new("4801000000085", "-12", 'V')),
            Err(Refused::BadPrice("-12".into()))
        );
        assert_eq!(
            validate(new("4801000000085", "12", 'X')),
            Err(Refused::BadVat('X'))
        );
        let ok = validate(new("4801000000085", "12", 'V')).unwrap();
        assert_eq!((ok.name.as_str(), ok.price), ("Polvoron", Money::pesos(12)));
    }
    // ANCHOR_END: tests
}
