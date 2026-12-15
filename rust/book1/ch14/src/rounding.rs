//! Rounding, shared by the modules of this crate and hidden from everyone else.

// ANCHOR: rounding
/// `value × numerator ÷ denominator`, rounded to the nearest whole number, halves away from zero.
pub(crate) fn mul_ratio(value: i64, numerator: i64, denominator: i64) -> i64 {
    let product = value * numerator;
    let half = denominator / 2;
    if product >= 0 {
        (product + half) / denominator
    } else {
        (product - half) / denominator
    }
}
// ANCHOR_END: rounding
