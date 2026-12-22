//! Chapter 4 · Option: a price lookup that may find nothing.
use b1_ch04::Barcode;

// ANCHOR: lookup
/// The shop's price list, by barcode (Chapter 8 replaces this with a HashMap).
fn price_of(code: Barcode) -> Option<i64> {
    match code.0 {
        4_801_234_567_897 => Some(39_500),
        4_800_001_112_223 => Some(145_000),
        _ => None,
    }
}
// ANCHOR_END: lookup

fn main() {
    // ANCHOR: main
    for scanned in [4_801_234_567_897, 4_809_876_543_217, 4_801_234_567_898] {
        let code = Barcode(scanned);
        if !code.is_valid() {
            println!("{scanned}: misread, scan again");
            continue;
        }
        match price_of(code) {
            Some(price) => println!("{scanned}: {}.{:02}", price / 100, price % 100),
            None => println!("{scanned}: not in the price list"),
        }
    }
    let price = price_of(Barcode(4_809_876_543_217)).unwrap_or(0);
    println!("unknown items ring up at {price} until priced");
    // ANCHOR_END: main
}
