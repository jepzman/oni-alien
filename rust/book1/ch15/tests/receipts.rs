//! An integration test: uses the crate only through its public API, like any other crate would.
// ANCHOR: integration
use b1_ch15::{split_evenly, vat_in};

#[test]
fn a_shared_table_bill() {
    let bill = 125_050; // ₱1,250.50 for four people
    let parts = split_evenly(bill, 4);
    assert_eq!(parts, [31_263, 31_263, 31_262, 31_262]);
    assert_eq!(parts.iter().sum::<i64>(), bill);
    assert_eq!(vat_in(bill), 13_398);
}
// ANCHOR_END: integration
