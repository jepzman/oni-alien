//! Chapter 2 · blocks are expressions; tuples and arrays.
use b1_ch02::{format_pesos, line_total};

fn main() {
    // ANCHOR: block
    let total = {
        let coffee = line_total(15_000, 2);
        let bread = line_total(8_500, 1);
        coffee + bread // no semicolon: this is the block's value
    };
    println!("total = {}", format_pesos(total));
    // ANCHOR_END: block

    // ANCHOR: tuple
    let (pesos, centavos) = (total / 100, total % 100);
    println!("{pesos} pesos and {centavos} centavos");
    // ANCHOR_END: tuple

    // ANCHOR: array
    let bills = [1_000, 500, 200, 100, 50, 20];
    println!(
        "{} kinds of bill; the largest is ₱{}",
        bills.len(),
        bills[0]
    );
    // ANCHOR_END: array
}
