//! The till and the back office agree on what a sale is (Book 4, chapter 3). Not a database test: the back office's
//! own check of a sale (it works the sale out again with pos-core and compares the till's total) runs on messages
//! made by the till's code, and on every golden file pos-protocol pins.
use back_office::posting;
use pos_core::sample::at;
use pos_protocol::{Sale, amount_text};
use pos_till_logic::{BuyerInput, Till};

// ANCHOR: contract
#[test]
fn what_the_till_sends_the_back_office_accepts() {
    let mut till = Till::new();
    for product in [0, 2, 4, 5] {
        till.add(product).unwrap();
    }
    let (invoice, _) = till
        .checkout(at(9, 42), &BuyerInput::default(), 32)
        .unwrap();
    let sale = till.sale_message(&invoice, "cash").unwrap();
    let worked_out = posting::breakdown(&sale).expect("the back office refused the till's sale");
    assert_eq!(
        worked_out, invoice.amounts,
        "the two programs disagree about the amounts"
    );
}

#[test]
fn every_golden_sale_is_accepted() {
    for name in ["sale", "sale-minimal"] {
        let path = format!(
            "{}/../pos-protocol/tests/golden/{name}.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let sale: Sale = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let worked_out =
            posting::breakdown(&sale).unwrap_or_else(|e| panic!("{name}.json refused: {e:?}"));
        assert_eq!(
            amount_text(worked_out.amount_due),
            sale.amount_due,
            "{name}.json"
        );
    }
}
// ANCHOR_END: contract
