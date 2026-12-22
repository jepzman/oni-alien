//! The till and the back office agree on every sale (Book 4, chapter 9): a property test across the two programs'
//! crates, with no server and no database. For any catalogue the back office could send and any cart a cashier could
//! ring up, the back office's own check of the till's message comes to the invoice's amounts, to the centavo.
use back_office::posting;
use pos_core::sample::at;
use pos_core::{Line, Money, TaxTreatment};
use pos_till_logic::{BuyerInput, Till};
use proptest::prelude::*;

// ANCHOR: strategies
/// A product as the catalogue feed could deliver it: any price up to ₱5,000, any VAT treatment.
fn product() -> impl Strategy<Value = (i64, TaxTreatment, bool)> {
    let treatment = prop_oneof![
        Just(TaxTreatment::Vatable),
        Just(TaxTreatment::Exempt),
        Just(TaxTreatment::ZeroRated)
    ];
    (1i64..500_000, treatment, any::<bool>())
}

/// The sample catalogue's six barcodes and names, with generated prices and treatments.
fn catalogue(products: &[(i64, TaxTreatment, bool)]) -> Vec<(String, Line)> {
    let names = [
        "Cappuccino 12 oz",
        "Iced coffee 16 oz",
        "Ensaymada, ube",
        "Pandesal, 10 pcs",
        "Lakatan bananas, kg",
        "Ground coffee 250 g",
    ];
    let codes = [
        "4801000000016",
        "4801000000023",
        "4801000000030",
        "4801000000047",
        "4802000000051",
        "4801000000061",
    ];
    products
        .iter()
        .zip(names.iter().zip(codes))
        .map(|(&(price, treatment, discountable), (name, code))| {
            let line = Line {
                description: (*name).into(),
                quantity: 1,
                unit_price: Money::centavos(price),
                treatment,
                discountable,
            };
            (code.to_string(), line)
        })
        .collect()
}
// ANCHOR_END: strategies

// ANCHOR: property
proptest! {
    #![proptest_config(ProptestConfig::with_cases(500))]

    /// Whatever the prices, the treatments and the cart, including a price change in the middle of the sale, the
    /// back office works the till's sale out to exactly the till's amounts.
    #[test]
    fn the_back_office_agrees_with_the_till(
        before in proptest::collection::vec(product(), 6),
        after in proptest::collection::vec(product(), 6),
        scans in proptest::collection::vec((0usize..6, any::<bool>()), 1..15),
    ) {
        let mut till = Till::new();
        till.set_catalogue(catalogue(&before));
        for (product, reprice_first) in scans {
            if reprice_first {
                till.set_catalogue(catalogue(&after)); // the feed changed prices mid-sale (chapter 5)
            }
            till.add(product).unwrap();
        }
        let (invoice, _) = till.checkout(at(9, 42), &BuyerInput::default(), 32).unwrap();
        let sale = till.sale_message(&invoice, "cash").unwrap();
        let worked_out = posting::breakdown(&sale).expect("the back office refused the till's sale");
        prop_assert_eq!(worked_out, invoice.amounts);
    }
}
// ANCHOR_END: property
