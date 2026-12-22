//! Book 1, Chapter 2 · Values, types and functions: the first two functions of the POS.

// ANCHOR: line_total
/// The amount for one line of a sale: the price of one item, in centavos, times how many.
pub fn line_total(unit_centavos: i64, quantity: u32) -> i64 {
    unit_centavos * i64::from(quantity)
}
// ANCHOR_END: line_total

// ANCHOR: format_pesos
/// Shows an amount in centavos as pesos with two decimals: 38_500 → "385.00".
pub fn format_pesos(centavos: i64) -> String {
    let pesos = centavos / 100;
    let rest = centavos % 100;
    format!("{pesos}.{rest:02}")
}
// ANCHOR_END: format_pesos

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: tests
    #[test]
    fn multiplies_price_by_quantity() {
        assert_eq!(line_total(15_000, 2), 30_000);
        assert_eq!(line_total(8_500, 0), 0);
    }

    #[test]
    fn formats_centavos_as_pesos() {
        assert_eq!(format_pesos(38_500), "385.00");
        assert_eq!(format_pesos(5), "0.05");
        assert_eq!(format_pesos(1_999), "19.99");
    }
    // ANCHOR_END: tests
}
