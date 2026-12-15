//! Book 1, Chapter 16 · the till command's logic, kept out of main.rs so it can be tested without a terminal.
use std::collections::HashMap;
use std::io::Read;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

// ANCHOR: rows
/// One row of the price list CSV: `barcode,name,price_centavos`.
#[derive(Debug, Clone, Deserialize)]
pub struct PriceRow {
    pub barcode: u64,
    pub name: String,
    pub price_centavos: i64,
}

/// What `till ring` prints, or writes as JSON with `--json`.
#[derive(Debug, Serialize, PartialEq)]
pub struct Receipt {
    pub lines: Vec<ReceiptLine>,
    pub total_centavos: i64,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct ReceiptLine {
    pub name: String,
    pub quantity: u32,
    pub amount_centavos: i64,
}
// ANCHOR_END: rows

// ANCHOR: load
/// Reads a price list from any reader: a file, standard input, or a string in a test.
pub fn load_prices(reader: impl Read) -> Result<HashMap<u64, PriceRow>> {
    let mut prices = HashMap::new();
    for (i, row) in csv::Reader::from_reader(reader).deserialize().enumerate() {
        let row: PriceRow = row.with_context(|| format!("price list row {}", i + 1))?;
        prices.insert(row.barcode, row);
    }
    Ok(prices)
}
// ANCHOR_END: load

// ANCHOR: ring
/// A scan as typed: `BARCODE` or `BARCODE:QUANTITY`.
pub fn parse_scan(scan: &str) -> Result<(u64, u32)> {
    let (code, quantity) = scan.split_once(':').unwrap_or((scan, "1"));
    let code = code
        .parse()
        .with_context(|| format!("{scan:?} is not a barcode"))?;
    let quantity = quantity
        .parse()
        .with_context(|| format!("{scan:?} has a bad quantity"))?;
    Ok((code, quantity))
}

pub fn ring(prices: &HashMap<u64, PriceRow>, scans: &[String]) -> Result<Receipt> {
    if scans.is_empty() {
        bail!("nothing to ring up");
    }
    let mut lines = Vec::new();
    for scan in scans {
        let (code, quantity) = parse_scan(scan)?;
        let Some(row) = prices.get(&code) else {
            bail!("barcode {code} is not in the price list");
        };
        lines.push(ReceiptLine {
            name: row.name.clone(),
            quantity,
            amount_centavos: row.price_centavos * i64::from(quantity),
        });
    }
    let total_centavos = lines.iter().map(|line| line.amount_centavos).sum();
    Ok(Receipt {
        lines,
        total_centavos,
    })
}
// ANCHOR_END: ring

/// Centavos as pesos: 38_500 → "385.00".
pub fn pesos(centavos: i64) -> String {
    format!("{}.{:02}", centavos / 100, centavos % 100)
}

/// The EAN-13 check (Chapter 4).
pub fn barcode_is_valid(code: u64) -> bool {
    if code > 9_999_999_999_999 {
        return false;
    }
    let mut rest = code / 10;
    let mut sum = 0;
    for position in 0..12 {
        sum += if position % 2 == 0 {
            rest % 10 * 3
        } else {
            rest % 10
        };
        rest /= 10;
    }
    (10 - sum % 10) % 10 == code % 10
}

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: tests
    const CSV: &str = "barcode,name,price_centavos\n4801234567897,Ground coffee 250 g,39500\n";

    #[test]
    fn rings_up_from_a_csv_string() {
        let prices = load_prices(CSV.as_bytes()).unwrap();
        let receipt = ring(&prices, &["4801234567897:2".to_string()]).unwrap();
        assert_eq!(receipt.total_centavos, 79_000);
    }

    #[test]
    fn unknown_barcodes_and_bad_scans_are_errors() {
        let prices = load_prices(CSV.as_bytes()).unwrap();
        assert!(ring(&prices, &["4809876543217".to_string()]).is_err());
        assert!(parse_scan("two").is_err());
        assert_eq!(parse_scan("11:3").unwrap(), (11, 3));
    }
    // ANCHOR_END: tests
}
