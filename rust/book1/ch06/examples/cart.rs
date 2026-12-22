//! Chapter 6 · the cart with borrowing methods.
use b1_ch06::{Cart, Line};

/// Centavos as pesos, as in Chapter 2: 38_500 → "385.00".
fn pesos(centavos: i64) -> String {
    format!("{}.{:02}", centavos / 100, centavos % 100)
}

fn main() {
    // ANCHOR: main
    let mut cart = Cart::new();
    cart.add(Line {
        description: "Cappuccino 12 oz".into(),
        quantity: 2,
        unit_centavos: 15_000,
    });
    cart.add(Line {
        description: "Ensaymada, ube".into(),
        quantity: 1,
        unit_centavos: 8_500,
    });
    cart.add(Line {
        description: "Tablea, 100 g".into(),
        quantity: 1,
        unit_centavos: 12_000,
    });
    println!("total before: {}", pesos(cart.total()));

    let oops = cart.remove_last(); // the cashier scanned the wrong item
    println!("removed: {:?}", oops.map(|line| line.description));

    for line in cart.lines() {
        println!(
            "{:>2} x {:<18} {:>7}",
            line.quantity,
            line.description,
            pesos(line.amount())
        );
    }
    println!("total after: {}", pesos(cart.total()));
    let lines = cart.checkout();
    println!("checked out {} lines", lines.len());
    // ANCHOR_END: main
}
