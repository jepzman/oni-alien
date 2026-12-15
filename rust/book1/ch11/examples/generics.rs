//! Chapter 11 · one function, many types.
use b1_ch11::{Line, Product, Tally, largest, total};

// ANCHOR: impl_trait
fn describe(item: &impl b1_ch11::Priced) -> String {
    format!("{}.{:02}", item.price() / 100, item.price() % 100)
}
// ANCHOR_END: impl_trait

fn main() {
    // ANCHOR: main
    println!("{:?}", largest(&[15_000, 8_500, 39_500])); // T = i32
    println!("{:?}", largest(&['V', 'E', 'Z'])); // T = char
    println!("{:?}", largest(&[0.25, 0.1])); // T = f64

    let lines = [
        Line {
            product: Product {
                name: "Calamansi tea".into(),
                price_centavos: 9_000,
            },
            quantity: 3,
        },
        Line {
            product: Product {
                name: "Cappuccino 12 oz".into(),
                price_centavos: 15_000,
            },
            quantity: 1,
        },
    ];
    println!("total {}", total(&lines));
    println!("first line {}", describe(&lines[0]));

    let mut by_method: Tally<&str> = Tally::new();
    let mut by_barcode: Tally<u64> = Tally::new();
    for (method, code) in [("cash", 11), ("gcash", 22), ("cash", 11)] {
        by_method.add(method);
        by_barcode.add(code);
    }
    println!(
        "cash {} times, barcode 11 {} times",
        by_method.count(&"cash"),
        by_barcode.count(&11)
    );
    // ANCHOR_END: main
}
