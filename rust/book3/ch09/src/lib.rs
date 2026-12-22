//! Book 3, chapter 9: the price breakdown of chapter 8, with wasm-bindgen writing the glue.
//!
//! `cargo build --lib --target wasm32-unknown-unknown --release`, then `wasm-bindgen --target web` makes a
//! JavaScript package of it (`js/use.mjs` loads that package in Node). `src/bin/price-page.rs` is the same code
//! in a web page, built with trunk (`index.html`, `Trunk.toml`).

use pos_core::{Money, MoneyParseError, TaxRules};
use wasm_bindgen::prelude::*;

// ANCHOR: core
/// A VAT-inclusive price split into net and VAT, the way the till prints it. Plain Rust: tested natively.
pub fn split(text: &str) -> Result<(Money, Money, Money), MoneyParseError> {
    let gross = Money::parse(text)?;
    let rules = TaxRules::philippines_2026();
    Ok((gross, rules.net_of_vat(gross), rules.vat_in(gross)))
}
// ANCHOR_END: core

// ANCHOR: exports
/// Reads an amount as a cashier types it. A parse error becomes a JavaScript `Error` with the reason.
#[wasm_bindgen(js_name = parseMoney)]
pub fn parse_money(text: &str) -> Result<i64, JsError> {
    Money::parse(text)
        .map(Money::as_centavos)
        .map_err(|e| JsError::new(&e.to_string()))
}

/// A price and its VAT, as a JavaScript class. The fields stay in Rust; JavaScript holds a handle.
#[wasm_bindgen]
pub struct PriceBreakdown {
    gross: Money,
    net: Money,
    vat: Money,
}

#[wasm_bindgen]
impl PriceBreakdown {
    #[wasm_bindgen(constructor)]
    pub fn new(text: &str) -> Result<PriceBreakdown, JsError> {
        let (gross, net, vat) = split(text).map_err(|e| JsError::new(&e.to_string()))?;
        Ok(PriceBreakdown { gross, net, vat })
    }

    #[wasm_bindgen(getter)]
    pub fn gross(&self) -> String {
        self.gross.to_string()
    }

    #[wasm_bindgen(getter)]
    pub fn net(&self) -> String {
        self.net.to_string()
    }

    #[wasm_bindgen(getter)]
    pub fn vat(&self) -> String {
        self.vat.to_string()
    }

    /// The VAT in centavos, for code that keeps computing.
    #[wasm_bindgen(getter, js_name = vatCentavos)]
    pub fn vat_centavos(&self) -> i64 {
        self.vat.as_centavos()
    }
}
// ANCHOR_END: exports

// ANCHOR: imports
// JavaScript functions Rust may call. wasm-bindgen generates the import and the glue that passes the text.
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(text: &str);
}

/// Logs a price check through console.log, and dates it with JavaScript's clock (chapter 8's module had none).
#[wasm_bindgen(js_name = logCheck)]
pub fn log_check(text: &str) {
    let now = js_sys::Date::new_0();
    let stamp = format!("{:04}-{:02}", now.get_full_year(), now.get_month() + 1);
    match split(text) {
        Ok((gross, _, vat)) => log(&format!("[{stamp}] {gross} includes VAT of {vat}")),
        Err(e) => web_sys::console::warn_1(&format!("[{stamp}] {e}").into()),
    }
}
// ANCHOR_END: imports

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: native_test
    #[test]
    fn a_112_peso_price_is_100_net_and_12_vat() {
        let (gross, net, vat) = split("112").unwrap();
        assert_eq!(
            (gross, net, vat),
            (Money::pesos(112), Money::pesos(100), Money::pesos(12))
        );
    }
    // ANCHOR_END: native_test
}
