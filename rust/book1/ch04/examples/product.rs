//! Chapter 4 · making a struct, printing it, and the update syntax.
use b1_ch04::{Barcode, Product, TaxTreatment};

fn main() {
    // ANCHOR: make
    let coffee = Product {
        name: String::from("Ground coffee 250 g, Benguet"),
        price_centavos: 39_500,
        treatment: TaxTreatment::Vatable,
        barcode: Some(Barcode(4_801_234_567_897)),
    };
    println!("{}", coffee.name);
    println!("{:?}", coffee.treatment);
    println!("{coffee:#?}");
    // ANCHOR_END: make

    // ANCHOR: update
    let big_bag = Product {
        name: String::from("Ground coffee 1 kg, Benguet"),
        price_centavos: 145_000,
        barcode: Some(Barcode(4_800_001_112_223)),
        ..coffee // everything else as in `coffee`
    };
    println!("{}", big_bag.label());
    // ANCHOR_END: update
}
