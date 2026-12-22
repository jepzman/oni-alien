//! Chapter 7 · receipt lines that borrow from the catalogue.
use b1_ch07::{Product, ReceiptLine, SHOP, cheaper, first_word, footer};

/// Centavos as pesos, as in Chapter 2: 38_500 → "385.00".
fn pesos(centavos: i64) -> String {
    format!("{}.{:02}", centavos / 100, centavos % 100)
}

fn main() {
    // ANCHOR: main
    let catalogue = [
        Product {
            name: "Cappuccino 12 oz".into(),
            price_centavos: 15_000,
        },
        Product {
            name: "Calamansi tea".into(),
            price_centavos: 9_000,
        },
    ];
    let receipt = [
        ReceiptLine {
            product: &catalogue[0],
            quantity: 2,
        },
        ReceiptLine {
            product: &catalogue[1],
            quantity: 1,
        },
    ];
    println!("{SHOP}");
    for line in &receipt {
        println!(
            "{:>2} x {:<18} {:>7}",
            line.quantity,
            line.name(),
            pesos(line.amount())
        );
    }
    let deal = cheaper(&catalogue[0], &catalogue[1]);
    println!("cheapest drink: {} ({})", deal.name, first_word(&deal.name));
    println!("{}", footer());
    // ANCHOR_END: main
}
