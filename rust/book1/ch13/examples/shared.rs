//! Chapter 13 · two tills, one catalogue, one stock.
use std::cell::RefCell;
use std::rc::Rc;

use b1_ch13::{Catalogue, Promo, Stock, Till};

fn main() {
    // ANCHOR: promo
    let promo = Promo::Then(
        Box::new(Promo::PercentOff(10)),
        Box::new(Promo::AmountOff(500)),
    );
    println!("₱150.00 with {promo:?} = {}", promo.apply(15_000));
    // ANCHOR_END: promo

    // ANCHOR: rc
    let catalogue = Rc::new(Catalogue::from([(11, 9_000), (22, 15_000)]));
    let stock = Rc::new(RefCell::new(Stock::from([(11, 1), (22, 5)])));
    println!("owners of the catalogue: {}", Rc::strong_count(&catalogue));
    let front = Till::new("front", &catalogue, &stock);
    let back = Till::new("back", &catalogue, &stock);
    println!("owners of the catalogue: {}", Rc::strong_count(&catalogue));
    // ANCHOR_END: rc

    // ANCHOR: sell
    for (till, code) in [(&front, 11), (&back, 22), (&back, 11)] {
        match till.sell(code) {
            Some(price) => println!("{} sold {code} for {price}", till.name),
            None => println!("{} can't sell {code}: out of stock", till.name),
        }
    }
    println!("left on the shelf: {:?}", stock.borrow().get(&22));
    drop(front);
    drop(back);
    println!("owners of the catalogue: {}", Rc::strong_count(&catalogue));
    // ANCHOR_END: sell
}
