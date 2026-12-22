//! Chapter 9 · an application with anyhow: importing a price list, with context on every error.
use anyhow::{Context, Result, bail};

// ANCHOR: import
/// Reads lines of `barcode,price in centavos`, as exported from the old spreadsheet.
fn import_prices(text: &str) -> Result<Vec<(u64, i64)>> {
    let mut prices = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let number = number + 1;
        let Some((code, price)) = line.split_once(',') else {
            bail!("line {number}: expected `barcode,price`, found {line:?}");
        };
        let code: u64 = code
            .trim()
            .parse()
            .with_context(|| format!("line {number}: bad barcode {code:?}"))?;
        let price: i64 = price
            .trim()
            .parse()
            .with_context(|| format!("line {number}: bad price {price:?}"))?;
        prices.push((code, price));
    }
    Ok(prices)
}
// ANCHOR_END: import

fn main() {
    // ANCHOR: main
    let good = "4801234567897,39500\n4800001112223,12000";
    let bad = "4801234567897,39500\n4800001112223,120.00";
    for text in [good, bad] {
        match import_prices(text) {
            Ok(prices) => println!("imported {} prices", prices.len()),
            Err(error) => println!("import failed: {error:#}"),
        }
    }
    // ANCHOR_END: main
}
