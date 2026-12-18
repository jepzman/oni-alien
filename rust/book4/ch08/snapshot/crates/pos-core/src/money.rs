//! Money in Philippine pesos, held as a whole number of centavos.
//!
//! No floating point anywhere: `0.1 + 0.2 != 0.3` in binary floats, and a till that is off by one centavo
//! a day does not reconcile. Every division goes through [`Money::mul_ratio`], which rounds half away from zero.

use std::fmt;
use std::iter::Sum;
use std::ops::{Add, AddAssign, Neg, Sub, SubAssign};

// ANCHOR: type
/// An amount of money in centavos (₱1.00 = 100). Negative amounts are allowed (refunds, discounts).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Money(i64); // private: the only ways in are the constructors below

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
}
// ANCHOR_END: type

// ANCHOR: times
impl Money {
    /// `self × quantity`, for a line of several identical items. Panics rather than wrap on overflow.
    pub fn times(self, quantity: u32) -> Money {
        Money(
            self.0
                .checked_mul(i64::from(quantity))
                .expect("amount out of range"),
        )
    }

    /// Addition that reports overflow instead of panicking, for totals built from outside data.
    pub fn checked_add(self, other: Money) -> Option<Money> {
        self.0.checked_add(other.0).map(Money)
    }
}
// ANCHOR_END: times

// ANCHOR: mul_ratio
impl Money {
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
}
// ANCHOR_END: mul_ratio

// ANCHOR: parse
impl Money {
    /// Reads an amount as people type it: `150`, `150.5`, `1,234.50`, `-3.05`. Never goes through a float.
    pub fn parse(text: &str) -> Result<Money, MoneyParseError> {
        let text = text.trim();
        let (negative, digits) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let digits = digits.replace(',', "");
        let (pesos, cents) = digits.split_once('.').unwrap_or((&digits, ""));
        let all_digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
        if !all_digits(pesos) || (!cents.is_empty() && !all_digits(cents)) {
            return Err(MoneyParseError::NotANumber(text.to_string()));
        }
        if cents.len() > 2 {
            return Err(MoneyParseError::TooManyDecimals(text.to_string()));
        }
        let pesos: i64 = pesos
            .parse()
            .map_err(|_| MoneyParseError::TooLarge(text.to_string()))?;
        let cents: i64 = format!("{cents:0<2}").parse().expect("two digits");
        let total = pesos
            .checked_mul(100)
            .and_then(|c| c.checked_add(cents))
            .ok_or_else(|| MoneyParseError::TooLarge(text.to_string()))?;
        Ok(Money(if negative { -total } else { total }))
    }
}
// ANCHOR_END: parse

impl Money {
    pub fn is_zero(self) -> bool {
        self.0 == 0
    }
}

/// Why some text isn't an amount of money.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoneyParseError {
    NotANumber(String),
    TooManyDecimals(String),
    TooLarge(String),
}

impl fmt::Display for MoneyParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MoneyParseError::NotANumber(t) => write!(f, "{t:?} is not an amount"),
            MoneyParseError::TooManyDecimals(t) => write!(f, "{t:?} has more than two decimals"),
            MoneyParseError::TooLarge(t) => write!(f, "{t:?} is too large"),
        }
    }
}

impl std::error::Error for MoneyParseError {}

// ANCHOR: ops
impl Add for Money {
    type Output = Money;
    fn add(self, rhs: Money) -> Money {
        Money(self.0.checked_add(rhs.0).expect("amount out of range"))
    }
}

// ANCHOR_END: ops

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

// ANCHOR: display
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
// ANCHOR_END: display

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
    fn parses_what_people_type() {
        assert_eq!(Money::parse("150"), Ok(Money::pesos(150)));
        assert_eq!(Money::parse(" 1,234.5 "), Ok(Money::centavos(123_450)));
        assert_eq!(Money::parse("-3.05"), Ok(Money::centavos(-305)));
        assert!(matches!(
            Money::parse("1.234"),
            Err(MoneyParseError::TooManyDecimals(_))
        ));
        assert!(matches!(
            Money::parse("12a"),
            Err(MoneyParseError::NotANumber(_))
        ));
        assert!(matches!(
            Money::parse("."),
            Err(MoneyParseError::NotANumber(_))
        ));
    }

    #[test]
    fn rounds_half_away_from_zero() {
        assert_eq!(Money::centavos(5).mul_ratio(1, 2), Money::centavos(3));
        assert_eq!(Money::centavos(-5).mul_ratio(1, 2), Money::centavos(-3));
        assert_eq!(Money::centavos(4).mul_ratio(1, 2), Money::centavos(2));
    }
}
