//! Money in Philippine pesos, held as a whole number of centavos.
//!
//! No floating point anywhere: `0.1 + 0.2 != 0.3` in binary floats, and a till that is off by one centavo
//! a day does not reconcile. Every division goes through [`Money::mul_ratio`], which rounds half away from zero.

use std::fmt;
use std::iter::Sum;
use std::ops::{Add, AddAssign, Neg, Sub, SubAssign};

/// An amount of money in centavos (₱1.00 = 100). Negative amounts are allowed (refunds, discounts).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Money(i64);

impl Money {
    pub const ZERO: Money = Money(0);

    /// From centavos: `Money::centavos(12_350)` is ₱123.50.
    pub const fn centavos(c: i64) -> Money {
        Money(c)
    }

    /// From whole pesos: `Money::pesos(1_000)` is ₱1,000.00.
    pub const fn pesos(p: i64) -> Money {
        Money(p * 100)
    }

    /// The amount in centavos.
    pub const fn as_centavos(self) -> i64 {
        self.0
    }

    /// `self × quantity`, for a line of several identical items.
    pub fn times(self, quantity: u32) -> Money {
        Money(self.0 * i64::from(quantity))
    }

    /// `self × numerator ÷ denominator`, rounded to the nearest centavo, halves away from zero.
    ///
    /// ```
    /// use pos_core::Money;
    /// // The VAT inside a VAT-inclusive ₱112.00 is 12/112 of it.
    /// assert_eq!(Money::pesos(112).mul_ratio(12, 112), Money::pesos(12));
    /// // ₱0.05 × 1/2 = 2.5 centavos, which rounds up to 3.
    /// assert_eq!(Money::centavos(5).mul_ratio(1, 2), Money::centavos(3));
    /// ```
    pub fn mul_ratio(self, numerator: i64, denominator: i64) -> Money {
        assert!(denominator > 0, "denominator must be positive");
        let product = i128::from(self.0) * i128::from(numerator);
        let d = i128::from(denominator);
        let half = d / 2;
        let rounded = if product >= 0 {
            (product + half) / d
        } else {
            (product - half) / d
        };
        Money(i64::try_from(rounded).expect("amount out of range"))
    }

    pub fn is_zero(self) -> bool {
        self.0 == 0
    }
}

impl Add for Money {
    type Output = Money;
    fn add(self, rhs: Money) -> Money {
        Money(self.0.checked_add(rhs.0).expect("amount out of range"))
    }
}

impl Sub for Money {
    type Output = Money;
    fn sub(self, rhs: Money) -> Money {
        Money(self.0.checked_sub(rhs.0).expect("amount out of range"))
    }
}

impl AddAssign for Money {
    fn add_assign(&mut self, rhs: Money) {
        *self = *self + rhs;
    }
}

impl SubAssign for Money {
    fn sub_assign(&mut self, rhs: Money) {
        *self = *self - rhs;
    }
}

impl Neg for Money {
    type Output = Money;
    fn neg(self) -> Money {
        Money(-self.0)
    }
}

impl Sum for Money {
    fn sum<I: Iterator<Item = Money>>(iter: I) -> Money {
        iter.fold(Money::ZERO, Add::add)
    }
}

/// Shows the amount without a currency sign, with thousands separators: `1,234.50`, `-0.05`.
impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        let abs = self.0.unsigned_abs();
        let pesos = (abs / 100).to_string();
        let mut grouped = String::new();
        for (i, ch) in pesos.chars().enumerate() {
            if i > 0 && (pesos.len() - i) % 3 == 0 {
                grouped.push(',');
            }
            grouped.push(ch);
        }
        let text = format!("{sign}{grouped}.{:02}", abs % 100);
        f.pad(&text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displays_with_separators() {
        assert_eq!(Money::centavos(123_456_789).to_string(), "1,234,567.89");
        assert_eq!(Money::centavos(5).to_string(), "0.05");
        assert_eq!(Money::centavos(-150).to_string(), "-1.50");
        assert_eq!(format!("{:>8}", Money::pesos(12)), "   12.00");
    }

    #[test]
    fn rounds_half_away_from_zero() {
        assert_eq!(Money::centavos(5).mul_ratio(1, 2), Money::centavos(3));
        assert_eq!(Money::centavos(-5).mul_ratio(1, 2), Money::centavos(-3));
        assert_eq!(Money::centavos(4).mul_ratio(1, 2), Money::centavos(2));
    }
}
