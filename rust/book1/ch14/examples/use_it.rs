//! Chapter 14 · using the crate from outside, through its public paths.
// ANCHOR: use
use b1_ch14::catalogue::Barcode;
use b1_ch14::{Catalogue, Pesos, Product};
// ANCHOR_END: use

fn main() {
    // ANCHOR: main
    let mut catalogue = Catalogue::new();
    let coffee = Product {
        name: "Ground coffee 250 g".into(),
        price: Pesos(39_500),
    };
    println!(
        "added: {}",
        catalogue.add(Barcode(4_801_234_567_897), coffee.clone())
    );
    println!(
        "added: {}",
        catalogue.add(Barcode(4_801_234_567_898), coffee)
    );
    if let Some(product) = catalogue.find(Barcode(4_801_234_567_897)) {
        println!(
            "{} {} (VAT {})",
            product.name,
            product.price,
            product.price.vat_in()
        );
    }
    // ANCHOR_END: main
}
