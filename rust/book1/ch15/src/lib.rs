//! Book 1, Chapter 15 · Testing: money arithmetic checked by examples, by documentation and by properties.

// ANCHOR: vat
/// The 12% VAT inside a VAT-inclusive amount, in centavos, rounded half away from zero.
///
/// ```
/// use b1_ch15::vat_in;
/// assert_eq!(vat_in(11_200), 1_200); // ₱112.00 includes ₱12.00 VAT
/// assert_eq!(vat_in(15_000), 1_607); // ₱150.00 includes ₱16.07
/// ```
pub fn vat_in(gross: i64) -> i64 {
    let product = gross * 12;
    if product >= 0 {
        (product + 56) / 112
    } else {
        (product - 56) / 112
    }
}
// ANCHOR_END: vat

// ANCHOR: split
/// Splits a bill among `people`. When it doesn't divide exactly, the first few pay one centavo more,
/// so the parts always add up to the bill.
///
/// ```
/// use b1_ch15::split_evenly;
/// assert_eq!(split_evenly(100_000, 3), [33_334, 33_333, 33_333]);
/// ```
///
/// The number of people can't be negative: the type sees to that.
///
/// ```compile_fail
/// b1_ch15::split_evenly(100_000, -1);
/// ```
///
/// # Panics
///
/// If `people` is zero.
pub fn split_evenly(total: i64, people: u32) -> Vec<i64> {
    assert!(people > 0, "cannot split a bill among zero people");
    let n = i64::from(people);
    let share = total / n;
    let extra = total % n; // this many people pay one centavo more
    (0..n)
        .map(|i| if i < extra { share + 1 } else { share })
        .collect()
}
// ANCHOR_END: split

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: unit
    #[test]
    fn vat_rounds_half_away_from_zero() {
        assert_eq!(vat_in(0), 0);
        assert_eq!(vat_in(1), 0); // 0.107 centavos
        assert_eq!(vat_in(5), 1); // 0.536 centavos
        assert_eq!(vat_in(-15_000), -1_607); // a refund
    }

    #[test]
    fn exact_split() {
        assert_eq!(split_evenly(90_000, 3), [30_000, 30_000, 30_000]);
    }

    #[test]
    #[should_panic(expected = "zero people")]
    fn nobody_to_split_with() {
        split_evenly(100, 0);
    }

    #[test]
    #[ignore = "slow: run with cargo test -- --ignored"]
    fn every_bill_up_to_a_million_centavos() {
        for total in 0..1_000_000 {
            assert_eq!(split_evenly(total, 7).iter().sum::<i64>(), total);
        }
    }
    // ANCHOR_END: unit
}
