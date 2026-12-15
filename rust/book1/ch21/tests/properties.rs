//! Chapter 21 · rules the Money type must keep for every amount.
// ANCHOR: properties
use pos_core::Money;
use proptest::prelude::*;

proptest! {
    #[test]
    fn printing_then_parsing_gives_back_the_amount(centavos in -10_000_000_000i64..10_000_000_000) {
        let amount = Money::centavos(centavos);
        prop_assert_eq!(Money::parse(&amount.to_string()), Ok(amount));
    }

    #[test]
    fn rounding_is_never_off_by_more_than_half_a_centavo(centavos in -1_000_000_000i64..1_000_000_000, n in 1i64..1_000, d in 1i64..1_000) {
        let rounded = Money::centavos(centavos).mul_ratio(n, d).as_centavos();
        let exact_times_d = i128::from(centavos) * i128::from(n);
        let error_times_d = (i128::from(rounded) * i128::from(d) - exact_times_d).abs();
        prop_assert!(error_times_d * 2 <= i128::from(d)); // |rounded - exact| ≤ ½
    }

    #[test]
    fn adding_is_exact(a in -1_000_000_000i64..1_000_000_000, b in -1_000_000_000i64..1_000_000_000) {
        prop_assert_eq!((Money::centavos(a) + Money::centavos(b)).as_centavos(), a + b);
    }
}
// ANCHOR_END: properties
