//! Book 3, chapter 13: the shop's price rules for a front end that stays in TypeScript. Only the rules cross into
//! the browser, as one small module; the page, its routing and its forms stay in the JavaScript app
//! (rust/book3/ch13/web). Built with `cargo build --target wasm32-unknown-unknown --profile wasm-small`, then
//! `wasm-bindgen --target web --out-dir web/pkg`.
use pos_core::{Money, MoneyParseError, TaxRules};
use wasm_bindgen::prelude::*;

// ANCHOR: types
/// A price split as the till prints it. `getter_with_clone` gives JavaScript a read-only property per field.
#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, PartialEq)]
pub struct Breakdown {
    pub gross: String,
    pub net: String,
    pub vat: String,
}
// ANCHOR_END: types

// ANCHOR: rules
/// Plain Rust, tested natively: why a price typed by a manager isn't acceptable, or None if it is.
pub fn price_problem(text: &str) -> Option<String> {
    match Money::parse(text) {
        Ok(price) if price < Money::ZERO => Some("must not be negative".into()),
        Ok(_) => None,
        Err(MoneyParseError::TooManyDecimals(_)) => Some("has more than two decimals".into()),
        Err(_) => Some("is not an amount like 150 or 150.50".into()),
    }
}

/// Plain Rust, tested natively: the split of a price under a VAT code ("V", "E" or "Z").
pub fn split(text: &str, vat_code: &str) -> Result<Breakdown, String> {
    if let Some(problem) = price_problem(text) {
        return Err(format!("the price {problem}"));
    }
    let gross = Money::parse(text).map_err(|e| e.to_string())?;
    let vat = match vat_code {
        "V" => TaxRules::philippines_2026().vat_in(gross),
        "E" | "Z" => Money::ZERO,
        other => return Err(format!("{other:?} is not a VAT code: use V, E or Z")),
    };
    Ok(Breakdown {
        gross: gross.to_string(),
        net: (gross - vat).to_string(),
        vat: vat.to_string(),
    })
}
// ANCHOR_END: rules

// ANCHOR: exports
/// For a form: undefined if the price is acceptable, else why not.
#[wasm_bindgen(js_name = priceProblem)]
pub fn price_problem_js(text: &str) -> Option<String> {
    price_problem(text)
}

/// The split of a price under a VAT code; throws an Error if either is invalid.
#[wasm_bindgen(js_name = priceBreakdown)]
pub fn price_breakdown(price: &str, vat_code: &str) -> Result<Breakdown, JsError> {
    split(price, vat_code).map_err(|e| JsError::new(&e))
}
// ANCHOR_END: exports

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_vatable_price_splits_like_a_receipt() {
        let b = split("395", "V").unwrap();
        assert_eq!((b.net.as_str(), b.vat.as_str()), ("352.68", "42.32"));
    }

    #[test]
    fn bad_prices_and_codes_say_why() {
        assert_eq!(price_problem("-5").as_deref(), Some("must not be negative"));
        assert_eq!(
            price_problem("1.234").as_deref(),
            Some("has more than two decimals")
        );
        assert_eq!(
            split("120", "X").unwrap_err(),
            "\"X\" is not a VAT code: use V, E or Z"
        );
    }
}
