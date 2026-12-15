//! Book 1, Chapter 7 · Lifetimes: functions and structs that hold references.

#[derive(Debug, Clone, PartialEq)]
pub struct Product {
    pub name: String,
    pub price_centavos: i64,
}

// ANCHOR: cheaper
/// The cheaper of two products. The result borrows from one of the arguments, so it can live only as long
/// as both of them: that is what the shared lifetime `'a` says.
pub fn cheaper<'a>(a: &'a Product, b: &'a Product) -> &'a Product {
    if b.price_centavos < a.price_centavos {
        b
    } else {
        a
    }
}
// ANCHOR_END: cheaper

// ANCHOR: first_word
/// The first word of a product name, for a narrow shelf label. No lifetime written: the elision rules fill it in.
pub fn first_word(name: &str) -> &str {
    match name.find(' ') {
        Some(space) => &name[..space],
        None => name,
    }
}
// ANCHOR_END: first_word

// ANCHOR: receipt_line
/// A line of a receipt that refers to a product in the catalogue instead of copying it.
/// It can't outlive the product it borrows: `'a` ties the two together.
#[derive(Debug)]
pub struct ReceiptLine<'a> {
    pub product: &'a Product,
    pub quantity: u32,
}

impl<'a> ReceiptLine<'a> {
    pub fn amount(&self) -> i64 {
        self.product.price_centavos * i64::from(self.quantity)
    }

    /// The name, borrowed from the product (not from the receipt line).
    pub fn name(&self) -> &'a str {
        &self.product.name
    }
}
// ANCHOR_END: receipt_line

// ANCHOR: static
/// Text built into the program lives for the whole run: its lifetime is `'static`.
pub const SHOP: &str = "Kape't Tinapay Cafe & Pantry";

pub fn footer() -> &'static str {
    "Thank you! Salamat po!"
}
// ANCHOR_END: static

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: tests
    #[test]
    fn picks_the_cheaper_product() {
        let tea = Product {
            name: "Calamansi tea".into(),
            price_centavos: 9_000,
        };
        let coffee = Product {
            name: "Cappuccino 12 oz".into(),
            price_centavos: 15_000,
        };
        assert_eq!(cheaper(&tea, &coffee).name, "Calamansi tea");
    }

    #[test]
    fn first_word_of_a_name() {
        assert_eq!(first_word("Ensaymada, ube"), "Ensaymada,");
        assert_eq!(first_word("Tablea"), "Tablea");
    }

    #[test]
    fn receipt_line_borrows_the_product() {
        let coffee = Product {
            name: "Cappuccino 12 oz".into(),
            price_centavos: 15_000,
        };
        let line = ReceiptLine {
            product: &coffee,
            quantity: 2,
        };
        assert_eq!(line.amount(), 30_000);
        assert_eq!(line.name(), "Cappuccino 12 oz");
    }
    // ANCHOR_END: tests
}
