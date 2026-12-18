//! Book 1, Chapter 13 · Smart pointers: a promotion built from promotions (Box), a catalogue shared by two
//! tills (Rc) and stock both tills can change (RefCell).
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

// ANCHOR: promo
/// A promotion: a percentage off, a fixed amount off, or one promotion applied after another.
#[derive(Debug)]
pub enum Promo {
    PercentOff(i64),
    AmountOff(i64),
    Then(Box<Promo>, Box<Promo>),
}

impl Promo {
    pub fn apply(&self, price: i64) -> i64 {
        let after = match self {
            Promo::PercentOff(percent) => price - price * percent / 100,
            Promo::AmountOff(centavos) => price - centavos,
            Promo::Then(first, second) => second.apply(first.apply(price)),
        };
        after.max(0)
    }
}
// ANCHOR_END: promo

// ANCHOR: till
/// Prices by barcode. Large, read-only during the day, and shared by every till.
pub type Catalogue = HashMap<u64, i64>;

/// Units on the shelf by barcode. Shared by every till, and changed by each sale.
pub type Stock = HashMap<u64, u32>;

pub struct Till {
    pub name: String,
    catalogue: Rc<Catalogue>,
    stock: Rc<RefCell<Stock>>,
}

impl Till {
    pub fn new(name: &str, catalogue: &Rc<Catalogue>, stock: &Rc<RefCell<Stock>>) -> Till {
        Till {
            name: name.to_string(),
            catalogue: Rc::clone(catalogue),
            stock: Rc::clone(stock),
        }
    }

    /// Sells one unit: returns its price, or None if it's unknown or out of stock.
    pub fn sell(&self, barcode: u64) -> Option<i64> {
        let price = *self.catalogue.get(&barcode)?;
        let mut stock = self.stock.borrow_mut(); // a run-time checked &mut
        let on_shelf = stock.get_mut(&barcode)?;
        *on_shelf = on_shelf.checked_sub(1)?;
        Some(price)
    }
}
// ANCHOR_END: till

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: tests
    #[test]
    fn promotions_combine() {
        let promo = Promo::Then(
            Box::new(Promo::PercentOff(10)),
            Box::new(Promo::AmountOff(500)),
        );
        assert_eq!(promo.apply(15_000), 13_000); // 150.00 → 135.00 → 130.00
        assert_eq!(Promo::AmountOff(20_000).apply(15_000), 0); // never below zero
    }

    #[test]
    fn two_tills_share_one_stock() {
        let catalogue = Rc::new(Catalogue::from([(11, 9_000)]));
        let stock = Rc::new(RefCell::new(Stock::from([(11, 2)])));
        let front = Till::new("front", &catalogue, &stock);
        let back = Till::new("back", &catalogue, &stock);
        assert_eq!(front.sell(11), Some(9_000));
        assert_eq!(back.sell(11), Some(9_000));
        assert_eq!(front.sell(11), None); // sold out, whichever till asks
        assert_eq!(stock.borrow()[&11], 0);
    }
    // ANCHOR_END: tests
}
