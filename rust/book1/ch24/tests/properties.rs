//! Chapter 24 · every sale's entry balances, and so does the whole ledger.
// ANCHOR: properties
use pos_core::sample::{at, shop};
use pos_core::{
    Account, Buyer, Discount, DiscountKind, InvoiceDraft, InvoiceSeries, Ledger, Line, Money,
    TaxTreatment, VatStatus, sale_entry,
};
use proptest::prelude::*;

fn sale() -> impl Strategy<Value = (Vec<Line>, bool)> {
    let treatment = prop_oneof![
        Just(TaxTreatment::Vatable),
        Just(TaxTreatment::Exempt),
        Just(TaxTreatment::ZeroRated)
    ];
    let lines = prop::collection::vec((1u32..10, 1i64..200_000, treatment, any::<bool>()), 1..8)
        .prop_map(|items| {
            items
                .into_iter()
                .map(|(quantity, centavos, treatment, discountable)| Line {
                    description: "item".into(),
                    quantity,
                    unit_price: Money::centavos(centavos),
                    treatment,
                    discountable,
                })
                .collect::<Vec<_>>()
        });
    (lines, any::<bool>())
}

proptest! {
    #[test]
    fn the_ledger_always_balances(sales in prop::collection::vec(sale(), 1..20)) {
        let s = shop(VatStatus::VatRegistered);
        let mut series = InvoiceSeries::starting_at(1);
        let mut ledger = Ledger::new();
        for (lines, senior) in sales {
            let senior = senior && lines.iter().any(|l| l.discountable);
            let discount = senior.then(|| Discount { kind: DiscountKind::SeniorCitizen, holder_name: "A".into(), id_no: "1".into(), holder_tin: None });
            let draft = InvoiceDraft { at: at(9, 0), lines, buyer: Buyer::Consumer, discount };
            let invoice = draft.issue(&mut series, &s.rules, &s.seller, &s.pos, &s.provider).unwrap();
            ledger.post(sale_entry(&invoice, Account::Cash)); // sale_entry panics if an entry wouldn't balance
        }
        let total: Money = ledger.trial_balance().values().copied().sum();
        prop_assert_eq!(total, Money::ZERO);
    }
}
// ANCHOR_END: properties
