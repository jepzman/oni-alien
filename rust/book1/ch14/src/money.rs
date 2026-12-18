//! Amounts of money.
use std::fmt;

use crate::rounding::mul_ratio;

// ANCHOR: money
/// An amount in centavos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pesos(pub i64);

impl Pesos {
    /// The 12% VAT inside a VAT-inclusive amount.
    pub fn vat_in(self) -> Pesos {
        Pesos(mul_ratio(self.0, 12, 112))
    }
}

impl fmt::Display for Pesos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&format!("₱{}.{:02}", self.0 / 100, self.0 % 100))
    }
}
// ANCHOR_END: money

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vat_in_an_inclusive_price() {
        assert_eq!(Pesos(11_200).vat_in(), Pesos(1_200));
        assert_eq!(Pesos(15_000).vat_in(), Pesos(1_607));
    }
}
