//! Book 1, Chapter 9 · Error handling: a sale that can fail in five named ways.
use std::collections::HashMap;
use std::num::ParseIntError;

use thiserror::Error;

// ANCHOR: error
/// Everything that can go wrong while ringing up and paying for a sale.
#[derive(Debug, Error, PartialEq)]
pub enum SaleError {
    #[error("the cart is empty")]
    EmptyCart,
    #[error("barcode {0} is not in the catalogue")]
    UnknownBarcode(u64),
    #[error("{typed:?} is not a quantity")]
    BadQuantity {
        typed: String,
        #[source]
        cause: ParseIntError,
    },
    #[error("a quantity of zero makes no sense")]
    ZeroQuantity,
    #[error("₱{} tendered does not cover ₱{} due", pesos(.tendered), pesos(.due))]
    NotEnoughCash { due: i64, tendered: i64 },
}
// ANCHOR_END: error

/// Centavos as pesos for messages: 38_500 → "385.00".
fn pesos(centavos: &i64) -> String {
    format!("{}.{:02}", centavos / 100, centavos % 100)
}

// ANCHOR: quantity
/// Turns what the cashier typed into a quantity.
pub fn parse_quantity(typed: &str) -> Result<u32, SaleError> {
    let quantity: u32 = typed
        .trim()
        .parse()
        .map_err(|cause| SaleError::BadQuantity {
            typed: typed.to_string(),
            cause,
        })?;
    if quantity == 0 {
        return Err(SaleError::ZeroQuantity);
    }
    Ok(quantity)
}
// ANCHOR_END: quantity

// ANCHOR: ring_up
/// Prices each (barcode, typed quantity) pair and returns the total. Stops at the first problem.
pub fn ring_up(prices: &HashMap<u64, i64>, scans: &[(u64, &str)]) -> Result<i64, SaleError> {
    if scans.is_empty() {
        return Err(SaleError::EmptyCart);
    }
    let mut total = 0;
    for &(barcode, typed) in scans {
        let price = prices
            .get(&barcode)
            .ok_or(SaleError::UnknownBarcode(barcode))?;
        let quantity = parse_quantity(typed)?;
        total += price * i64::from(quantity);
    }
    Ok(total)
}
// ANCHOR_END: ring_up

// ANCHOR: pay
/// The change for a cash payment.
pub fn pay_cash(due: i64, tendered: i64) -> Result<i64, SaleError> {
    if tendered < due {
        return Err(SaleError::NotEnoughCash { due, tendered });
    }
    Ok(tendered - due)
}
// ANCHOR_END: pay

#[cfg(test)]
mod tests {
    use super::*;

    fn prices() -> HashMap<u64, i64> {
        HashMap::from([(4_801_234_567_897, 39_500), (4_800_001_112_223, 12_000)])
    }

    // ANCHOR: tests
    #[test]
    fn a_good_sale() {
        let total = ring_up(
            &prices(),
            &[(4_801_234_567_897, "1"), (4_800_001_112_223, "2")],
        );
        assert_eq!(total, Ok(63_500));
        assert_eq!(pay_cash(63_500, 100_000), Ok(36_500));
    }

    #[test]
    fn each_failure_has_a_name() {
        assert_eq!(ring_up(&prices(), &[]), Err(SaleError::EmptyCart));
        assert_eq!(
            ring_up(&prices(), &[(1, "1")]),
            Err(SaleError::UnknownBarcode(1))
        );
        assert_eq!(parse_quantity("0"), Err(SaleError::ZeroQuantity));
        assert!(matches!(
            parse_quantity("two"),
            Err(SaleError::BadQuantity { .. })
        ));
        assert_eq!(
            pay_cash(63_500, 50_000),
            Err(SaleError::NotEnoughCash {
                due: 63_500,
                tendered: 50_000
            })
        );
    }

    #[test]
    fn messages_read_well() {
        let err = pay_cash(63_500, 50_000).unwrap_err();
        assert_eq!(
            err.to_string(),
            "₱500.00 tendered does not cover ₱635.00 due"
        );
    }
    // ANCHOR_END: tests
}
