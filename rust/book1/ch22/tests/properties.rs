//! Chapter 22 · the VAT breakdown always adds back to what the customer pays.
// ANCHOR: properties
use pos_core::sample::{at, shop};
use pos_core::{Buyer, InvoiceDraft, Line, Money, TaxTreatment, VatStatus};
use proptest::prelude::*;

fn treatment() -> impl Strategy<Value = TaxTreatment> {
    prop_oneof![
        Just(TaxTreatment::Vatable),
        Just(TaxTreatment::Exempt),
        Just(TaxTreatment::ZeroRated)
    ]
}

fn cart() -> impl Strategy<Value = Vec<Line>> {
    prop::collection::vec((1u32..20, 1i64..500_000, treatment()), 1..12).prop_map(|items| {
        items
            .into_iter()
            .map(|(quantity, centavos, treatment)| Line {
                description: "item".into(),
                quantity,
                unit_price: Money::centavos(centavos),
                treatment,
                discountable: false,
            })
            .collect()
    })
}

proptest! {
    #[test]
    fn the_four_parts_add_up_to_the_total(lines in cart()) {
        let draft = InvoiceDraft { at: at(9, 0), lines, buyer: Buyer::Consumer, discount: None };
        let b = draft.breakdown(&shop(VatStatus::VatRegistered).rules, VatStatus::VatRegistered);
        prop_assert_eq!(b.vatable_sales + b.vat_amount + b.vat_exempt_sales + b.zero_rated_sales, b.amount_due);
        prop_assert_eq!(b.amount_due, b.gross);
        prop_assert!(b.vat_amount.as_centavos() * 112 <= (b.vatable_sales + b.vat_amount).as_centavos() * 12 + 56);
    }
}
// ANCHOR_END: properties
