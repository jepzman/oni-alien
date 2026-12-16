//! The exports as JavaScript sees them, run in Node by wasm-bindgen-test-runner:
//! `cargo test -p book3-ch09 --target wasm32-unknown-unknown` (with the runner set in .cargo/config.toml or
//! CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER). Natively there is no JavaScript, so this file is empty there.
#![cfg(target_arch = "wasm32")]

// ANCHOR: wasm_tests
use book3_ch09::{PriceBreakdown, parse_money};
use wasm_bindgen::JsValue;
use wasm_bindgen_test::wasm_bindgen_test;

#[wasm_bindgen_test]
fn a_price_splits_into_net_and_vat() {
    let price = PriceBreakdown::new("1,120.00").unwrap();
    assert_eq!(
        (price.net(), price.vat()),
        ("1,000.00".to_string(), "120.00".to_string())
    );
}

#[wasm_bindgen_test]
fn a_bad_amount_becomes_a_javascript_error() {
    let error = JsValue::from(parse_money("12.345").unwrap_err());
    let message = js_sys::Error::from(error).message();
    assert_eq!(message, "\"12.345\" has more than two decimals");
}
// ANCHOR_END: wasm_tests
