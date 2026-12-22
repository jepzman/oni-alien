//! Chapter 12 · closures, and the three ways they capture.
fn main() {
    // ANCHOR: basic
    let add_vat = |net: i64| net * 112 / 100;
    println!("{}", add_vat(10_000));
    // ANCHOR_END: basic

    // ANCHOR: captures
    let rate = 12; // borrowed by the closure: Fn
    let vat_of = |gross: i64| gross * rate / (100 + rate);
    println!("VAT in 112.00: {}", vat_of(11_200));

    let mut running = 0; // borrowed mutably: FnMut
    let mut ring_up = |amount: i64| running += amount;
    ring_up(15_000);
    ring_up(8_500);
    println!("running total {running}");

    let receipt = String::from("Invoice 0000001024"); // moved in and given away: FnOnce
    let print_and_file = move || {
        println!("printing {receipt}");
        receipt
    };
    let filed = print_and_file();
    println!("filed {filed}");
    // ANCHOR_END: captures
}
