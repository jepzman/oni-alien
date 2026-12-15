//! Chapter 5 · the cart, end to end.
use b1_ch05::{Cart, Line};

/// 38_500 centavos → "385.00", with integer arithmetic only (Chapter 21 builds the real Money type).
fn pesos(centavos: i64) -> String {
    format!("{}.{:02}", centavos / 100, centavos % 100)
}

fn main() {
    // ANCHOR: main
    let coffee = Line {
        description: "Cappuccino 12 oz".to_string(),
        quantity: 2,
        unit_centavos: 15_000,
    };
    let bread = Line {
        description: "Ensaymada, ube".to_string(),
        quantity: 1,
        unit_centavos: 8_500,
    };

    let cart = Cart::new().with(coffee).with(bread); // both lines move into the cart
    let sale = cart.checkout(); // the cart moves into the sale

    for line in sale.lines {
        // each line moves out of the Vec, one at a time
        println!(
            "{:>2} x {:<20} {:>8}",
            line.quantity,
            line.description,
            pesos(line.unit_centavos)
        );
    }
    println!("total: {}", pesos(sale.total_centavos));
    // ANCHOR_END: main
}
