//! Chapter 23 · the discount rules, checked for every cart.
// ANCHOR: properties
use pos_core::sample::{at, shop};
use pos_core::{Buyer, Discount, DiscountKind, InvoiceDraft, Line, Money, TaxTreatment, VatStatus};
use proptest::prelude::*;

fn cart() -> impl Strategy<Value = Vec<Line>> {
    let treatment = prop_oneof![Just(TaxTreatment::Vatable), Just(TaxTreatment::Exempt)];
    prop::collection::vec((1u32..10, 1i64..200_000, treatment, any::<bool>()), 1..10).prop_map(
        |items| {
            items
                .into_iter()
                .map(|(quantity, centavos, treatment, discountable)| Line {
                    description: "item".into(),
                    quantity,
                    unit_price: Money::centavos(centavos),
                    treatment,
                    discountable,
                })
                .collect()
        },
    )
}

proptest! {
    #[test]
    fn discount_never_exceeds_a_fifth_and_everything_adds_up(lines in cart(), pwd in any::<bool>()) {
        let kind = if pwd { DiscountKind::Pwd } else { DiscountKind::SeniorCitizen };
        let discount = Discount { kind, holder_name: "A".into(), id_no: "1".into(), holder_tin: None };
        let discountable: Money = lines.iter().filter(|l| l.discountable).map(|l| l.amount()).sum();
        let draft = InvoiceDraft { at: at(9, 0), lines, buyer: Buyer::Consumer, discount: Some(discount) };
        let b = draft.breakdown(&shop(VatStatus::VatRegistered).rules, VatStatus::VatRegistered);

        prop_assert_eq!(b.amount_due + b.less_vat + b.less_discount, b.gross);
        prop_assert!(b.less_discount.as_centavos() * 5 <= discountable.as_centavos() + 5);
        prop_assert!(b.amount_due >= Money::ZERO);
        prop_assert_eq!(
            b.vatable_sales + b.vat_amount + b.vat_exempt_sales + b.zero_rated_sales - b.less_discount,
            b.amount_due
        );
    }
}
// ANCHOR_END: properties
