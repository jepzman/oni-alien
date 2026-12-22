//! Book 1, Chapter 3 · Control flow and pattern matching: counting out change.

// ANCHOR: denominations
/// Philippine bills and coins a till gives as change, largest first, in centavos:
/// ₱1000, ₱500, ₱200, ₱100, ₱50, ₱20, ₱10, ₱5, ₱1 and 25 sentimo.
pub const DENOMINATIONS: [i64; 10] = [
    100_000, 50_000, 20_000, 10_000, 5_000, 2_000, 1_000, 500, 100, 25,
];
// ANCHOR_END: denominations

// ANCHOR: breakdown
/// How many of each denomination make up `change` (in centavos), largest first, and what is left over
/// that no coin covers (anything under 25 sentimo).
pub fn breakdown(change: i64) -> ([u32; 10], i64) {
    let mut counts = [0; 10];
    let mut left = change;
    for (i, value) in DENOMINATIONS.into_iter().enumerate() {
        while left >= value {
            left -= value;
            counts[i] += 1;
        }
    }
    (counts, left)
}
// ANCHOR_END: breakdown

// ANCHOR: label
/// How a denomination is named on the till's screen.
pub fn label(centavos: i64) -> String {
    match centavos {
        25 => String::from("25 sentimo"),
        100..=2_000 => format!("₱{} coin", centavos / 100),
        _ => format!("₱{} bill", centavos / 100),
    }
}
// ANCHOR_END: label

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: tests
    #[test]
    fn change_for_a_thousand_peso_bill() {
        // ₱1,000 paid for ₱385.00: ₱615.00 change = 500 + 100 + 10 + 5
        let (counts, left) = breakdown(61_500);
        assert_eq!(counts, [0, 1, 0, 1, 0, 0, 1, 1, 0, 0]);
        assert_eq!(left, 0);
    }

    #[test]
    fn centavos_no_coin_covers_are_left_over() {
        let (counts, left) = breakdown(137); // ₱1.37 = ₱1 + 25 sentimo + 12 centavos
        assert_eq!(counts[8..], [1, 1]);
        assert_eq!(left, 12);
    }

    #[test]
    fn labels() {
        assert_eq!(label(50_000), "₱500 bill");
        assert_eq!(label(2_000), "₱20 coin");
        assert_eq!(label(25), "25 sentimo");
    }
    // ANCHOR_END: tests
}
