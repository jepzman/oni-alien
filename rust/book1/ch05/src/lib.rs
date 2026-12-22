//! Book 1, Chapter 5 · Ownership and moves: a cart whose API lets ownership do the checking.
//!
//! Every method here takes `self` by value: it owns the cart while it works and hands back what comes next.
//! Chapter 6 adds borrowing (`&self`, `&mut self`), which is how the real `pos-core` does it.

// ANCHOR: line
/// One line of a sale: what, how many, and the price of one in centavos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub description: String,
    pub quantity: u32,
    pub unit_centavos: i64,
}
// ANCHOR_END: line

// ANCHOR: cart
/// A cart that is still open: lines can be added.
#[derive(Debug, Default)]
pub struct Cart {
    lines: Vec<Line>,
}

/// A cart that has been checked out. It has no `with`: a sale can't grow after the customer has paid.
#[derive(Debug)]
pub struct Sale {
    pub lines: Vec<Line>,
    pub total_centavos: i64,
}

impl Cart {
    pub fn new() -> Cart {
        Cart { lines: Vec::new() }
    }

    /// Takes the cart and the line, puts the line in, and gives the cart back.
    pub fn with(mut self, line: Line) -> Cart {
        self.lines.push(line);
        self
    }

    /// Takes the cart for good and turns it into a sale.
    ///
    /// ```compile_fail,E0382
    /// use b1_ch05::Cart;
    /// let cart = Cart::new();
    /// let sale = cart.checkout();
    /// let again = cart.checkout(); // error[E0382]: use of moved value: `cart`
    /// ```
    pub fn checkout(self) -> Sale {
        let total_centavos = self
            .lines
            .iter()
            .map(|l| l.unit_centavos * i64::from(l.quantity))
            .sum();
        Sale {
            lines: self.lines,
            total_centavos,
        }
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

    // ANCHOR: test
    #[test]
    fn checkout_totals_the_lines() {
        let cart = Cart::new()
            .with(line("Cappuccino 12 oz", 2, 15_000))
            .with(line("Ensaymada, ube", 1, 8_500));
        let sale = cart.checkout();
        assert_eq!(sale.total_centavos, 38_500);
        assert_eq!(sale.lines.len(), 2);
    }
    // ANCHOR_END: test
}
