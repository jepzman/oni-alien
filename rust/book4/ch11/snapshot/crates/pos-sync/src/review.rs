//! What the back office checks about what a till sent (Book 4, chapter 6), as plain functions.

// ANCHOR: gaps
/// The numbers missing between the lowest and the highest of `numbers`, as inclusive ranges, lowest first. A till
/// numbers its invoices without gaps (Book 2, chapter 13), so a gap in what the back office received is a sale that
/// hasn't arrived: still in the till's outbox, held there, or lost.
pub fn gaps(numbers: &[u64]) -> Vec<(u64, u64)> {
    let mut sorted = numbers.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    sorted
        .windows(2)
        .filter(|pair| pair[1] > pair[0] + 1)
        .map(|pair| (pair[0] + 1, pair[1] - 1))
        .collect()
}
// ANCHOR_END: gaps

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn gaps_are_the_numbers_between_that_never_came() {
        assert_eq!(gaps(&[1_024, 1_025, 1_026]), []);
        assert_eq!(gaps(&[1_029, 1_024, 1_025, 1_025]), [(1_026, 1_028)]);
        assert_eq!(
            gaps(&[1_024, 1_026, 1_030]),
            [(1_025, 1_025), (1_027, 1_029)]
        );
        assert_eq!(gaps(&[]), []);
    }

    proptest! {
        /// The numbers received and the numbers in the gaps, together, are every number from the lowest to the highest.
        #[test]
        fn received_and_missing_cover_the_range(numbers in proptest::collection::vec(1_000u64..1_100, 1..40)) {
            let missing: usize = gaps(&numbers).iter().map(|(a, b)| (b - a + 1) as usize).sum();
            let mut unique = numbers.clone();
            unique.sort_unstable();
            unique.dedup();
            let span = (unique[unique.len() - 1] - unique[0] + 1) as usize;
            prop_assert_eq!(unique.len() + missing, span);
        }
    }
}
