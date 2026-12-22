//! Book 1, Chapter 12 · Closures and iterators: the day's reports as iterator chains.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub description: String,
    pub quantity: u32,
    pub unit_centavos: i64,
    pub vatable: bool,
}

impl Line {
    pub fn amount(&self) -> i64 {
        self.unit_centavos * i64::from(self.quantity)
    }
}

// ANCHOR: reports
/// The total of every line.
pub fn total(lines: &[Line]) -> i64 {
    lines.iter().map(Line::amount).sum()
}

/// The total of the VATable lines only.
pub fn vatable_total(lines: &[Line]) -> i64 {
    lines
        .iter()
        .filter(|line| line.vatable)
        .map(|line| line.amount())
        .sum()
}

/// The line with the largest quantity.
pub fn best_seller(lines: &[Line]) -> Option<&Line> {
    lines.iter().max_by_key(|line| line.quantity)
}

/// Names of the lines that came to at least `min` centavos, most expensive first.
pub fn big_lines(lines: &[Line], min: i64) -> Vec<&str> {
    let mut big: Vec<&Line> = lines.iter().filter(|line| line.amount() >= min).collect();
    big.sort_by_key(|line| std::cmp::Reverse(line.amount()));
    big.iter().map(|line| line.description.as_str()).collect()
}
// ANCHOR_END: reports

// ANCHOR: numbers
/// Invoice numbers, one after another, for ever: an iterator of our own.
pub struct InvoiceNumbers {
    next: u64,
}

impl InvoiceNumbers {
    pub fn starting_at(first: u64) -> InvoiceNumbers {
        InvoiceNumbers { next: first }
    }
}

impl Iterator for InvoiceNumbers {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let n = self.next;
        self.next += 1;
        Some(n)
    }
}
// ANCHOR_END: numbers

// ANCHOR: apply
/// Applies a pricing rule, passed in as a closure, to every price.
pub fn reprice(prices: &mut [i64], rule: impl Fn(i64) -> i64) {
    for price in prices.iter_mut() {
        *price = rule(*price);
    }
}
// ANCHOR_END: apply

#[cfg(test)]
mod tests {
    use super::*;

    fn lines() -> Vec<Line> {
        vec![
            Line {
                description: "Cappuccino 12 oz".into(),
                quantity: 2,
                unit_centavos: 15_000,
                vatable: true,
            },
            Line {
                description: "Lakatan bananas, kg".into(),
                quantity: 3,
                unit_centavos: 12_000,
                vatable: false,
            },
            Line {
                description: "Ensaymada, ube".into(),
                quantity: 1,
                unit_centavos: 8_500,
                vatable: true,
            },
        ]
    }

    // ANCHOR: tests
    #[test]
    fn reports() {
        let lines = lines();
        assert_eq!(total(&lines), 74_500);
        assert_eq!(vatable_total(&lines), 38_500);
        assert_eq!(best_seller(&lines).map(|l| l.quantity), Some(3));
        assert_eq!(
            big_lines(&lines, 30_000),
            ["Lakatan bananas, kg", "Cappuccino 12 oz"]
        );
    }

    #[test]
    fn numbers_never_repeat() {
        let first_three: Vec<u64> = InvoiceNumbers::starting_at(1_024).take(3).collect();
        assert_eq!(first_three, [1_024, 1_025, 1_026]);
    }

    #[test]
    fn reprice_with_a_closure() {
        let mut prices = [15_000, 8_500];
        let increase = 500;
        reprice(&mut prices, |p| p + increase);
        assert_eq!(prices, [15_500, 9_000]);
    }
    // ANCHOR_END: tests
}
