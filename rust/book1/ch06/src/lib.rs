//! Book 1, Chapter 6 · Borrowing and references: the cart again, now with methods that look (`&self`)
//! and methods that change (`&mut self`). Only checkout still takes the cart.

// ANCHOR: line
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub description: String,
    pub quantity: u32,
    pub unit_centavos: i64,
}

impl Line {
    pub fn amount(&self) -> i64 {
        self.unit_centavos * i64::from(self.quantity)
    }
}
// ANCHOR_END: line

// ANCHOR: cart
#[derive(Debug, Default)]
pub struct Cart {
    lines: Vec<Line>,
}

impl Cart {
    pub fn new() -> Cart {
        Cart { lines: Vec::new() }
    }

    /// Changes the cart: needs a mutable borrow.
    pub fn add(&mut self, line: Line) {
        self.lines.push(line);
    }

    /// Takes the last line back out, if there is one.
    pub fn remove_last(&mut self) -> Option<Line> {
        self.lines.pop()
    }

    /// Only looks: a shared borrow is enough.
    pub fn total(&self) -> i64 {
        let mut total = 0;
        for line in &self.lines {
            total += line.amount();
        }
        total
    }

    /// Lends out the lines, read-only.
    pub fn lines(&self) -> &[Line] {
        &self.lines
    }

    /// Still takes the cart: after checkout there is no cart to borrow.
    pub fn checkout(self) -> Vec<Line> {
        self.lines
    }
}
// ANCHOR_END: cart

#[cfg(test)]
mod tests {
    use super::*;

    fn line(description: &str, quantity: u32, unit_centavos: i64) -> Line {
        Line {
            description: description.to_string(),
            quantity,
            unit_centavos,
        }
    }

    // ANCHOR: tests
    #[test]
    fn add_total_and_remove() {
        let mut cart = Cart::new();
        cart.add(line("Cappuccino 12 oz", 2, 15_000));
        cart.add(line("Ensaymada, ube", 1, 8_500));
        assert_eq!(cart.total(), 38_500);

        let removed = cart.remove_last();
        assert_eq!(
            removed.map(|l| l.description),
            Some(String::from("Ensaymada, ube"))
        );
        assert_eq!(cart.total(), 30_000);
        assert_eq!(cart.lines().len(), 1);
    }
    // ANCHOR_END: tests
}
