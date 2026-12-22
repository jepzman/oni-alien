//! Property tests: rules that must hold for every input, checked against hundreds of random ones.
// ANCHOR: properties
use b1_ch15::{split_evenly, vat_in};
use proptest::prelude::*;

proptest! {
    #[test]
    fn parts_add_up_and_differ_by_at_most_one(total in 0i64..10_000_000, people in 1u32..50) {
        let parts = split_evenly(total, people);
        prop_assert_eq!(parts.len(), people as usize);
        prop_assert_eq!(parts.iter().sum::<i64>(), total);
        let (min, max) = (parts.iter().min().unwrap(), parts.iter().max().unwrap());
        prop_assert!(max - min <= 1);
    }

    #[test]
    fn vat_is_never_more_than_an_eighth_of_the_price(gross in 0i64..100_000_000) {
        let vat = vat_in(gross);
        prop_assert!(vat >= 0);
        prop_assert!(vat * 112 <= gross * 12 + 56);
        prop_assert!(vat * 8 <= gross + 8);
    }
}
// ANCHOR_END: properties
