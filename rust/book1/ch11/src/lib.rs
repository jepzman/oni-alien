//! Book 1, Chapter 11 · Generics: functions and types written once for many types.
use std::collections::HashMap;
use std::hash::Hash;

// ANCHOR: largest
/// The largest item of a slice of anything that can be compared and copied.
pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let mut best = *items.first()?;
    for &item in items {
        if item > best {
            best = item;
        }
    }
    Some(best)
}
// ANCHOR_END: largest

// ANCHOR: priced
/// Anything with a price in centavos.
pub trait Priced {
    fn price(&self) -> i64;
}

pub struct Product {
    pub name: String,
    pub price_centavos: i64,
}

pub struct Line {
    pub product: Product,
    pub quantity: u32,
}

impl Priced for Product {
    fn price(&self) -> i64 {
        self.price_centavos
    }
}

impl Priced for Line {
    fn price(&self) -> i64 {
        self.product.price_centavos * i64::from(self.quantity)
    }
}

/// The total price of a slice of anything priced.
pub fn total<T: Priced>(items: &[T]) -> i64 {
    let mut sum = 0;
    for item in items {
        sum += item.price();
    }
    sum
}

/// The most expensive item, by reference.
pub fn most_expensive<T>(items: &[T]) -> Option<&T>
where
    T: Priced,
{
    let mut best: Option<&T> = None;
    for item in items {
        match best {
            Some(b) if b.price() >= item.price() => {}
            _ => best = Some(item),
        }
    }
    best
}
// ANCHOR_END: priced

// ANCHOR: tally
/// Counts occurrences of any kind of key: barcodes, payment methods, cashier names.
#[derive(Debug, Default)]
pub struct Tally<K> {
    counts: HashMap<K, u32>,
}

impl<K: Eq + Hash> Tally<K> {
    pub fn new() -> Tally<K> {
        Tally {
            counts: HashMap::new(),
        }
    }

    pub fn add(&mut self, key: K) {
        *self.counts.entry(key).or_insert(0) += 1;
    }

    pub fn count(&self, key: &K) -> u32 {
        self.counts.get(key).copied().unwrap_or(0)
    }
}
// ANCHOR_END: tally

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: tests
    #[test]
    fn largest_works_for_any_comparable_type() {
        assert_eq!(largest(&[15_000, 8_500, 39_500]), Some(39_500));
        assert_eq!(largest(&['V', 'E', 'Z']), Some('Z'));
        assert_eq!(largest::<u32>(&[]), None);
    }

    #[test]
    fn total_and_most_expensive_for_products_and_lines() {
        let tea = Product {
            name: "Calamansi tea".into(),
            price_centavos: 9_000,
        };
        let coffee = Product {
            name: "Cappuccino 12 oz".into(),
            price_centavos: 15_000,
        };
        let lines = [
            Line {
                product: tea,
                quantity: 3,
            },
            Line {
                product: coffee,
                quantity: 1,
            },
        ];
        assert_eq!(total(&lines), 42_000);
        assert_eq!(
            most_expensive(&lines).map(|l| l.product.name.as_str()),
            Some("Calamansi tea")
        );
    }

    #[test]
    fn tally_any_key() {
        let mut methods = Tally::new();
        methods.add("cash");
        methods.add("gcash");
        methods.add("cash");
        assert_eq!(methods.count(&"cash"), 2);
        assert_eq!(methods.count(&"card"), 0);
    }
    // ANCHOR_END: tests
}
