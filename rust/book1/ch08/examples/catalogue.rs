//! Chapter 8 · the catalogue and the day's tally.
use b1_ch08::{Catalogue, Product, normalise_name, tally};

/// Centavos as pesos, as in Chapter 2: 38_500 → "385.00".
fn pesos(centavos: i64) -> String {
    format!("{}.{:02}", centavos / 100, centavos % 100)
}

fn main() {
    // ANCHOR: main
    let mut catalogue = Catalogue::new();
    catalogue.add(
        4_801_234_567_897,
        Product {
            name: normalise_name(" Ground coffee  250 g "),
            price_centavos: 39_500,
        },
    );
    catalogue.add(
        4_800_001_112_223,
        Product {
            name: normalise_name("Tablea, 100 g"),
            price_centavos: 12_000,
        },
    );

    let scans = [
        4_801_234_567_897,
        4_800_001_112_223,
        4_801_234_567_897,
        4_809_876_543_217,
    ];
    let counts = tally(&scans);

    let mut barcodes: Vec<&u64> = counts.keys().collect();
    barcodes.sort(); // a HashMap has no order: sort before printing a report
    for barcode in barcodes {
        let sold = counts[barcode];
        match catalogue.find(*barcode) {
            Some(product) => println!(
                "{sold} x {:<20} {:>8}",
                product.name,
                pesos(product.price_centavos * i64::from(sold))
            ),
            None => println!("{sold} x unknown barcode {barcode}"),
        }
    }
    // ANCHOR_END: main
}
