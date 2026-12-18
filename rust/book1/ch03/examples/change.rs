//! Chapter 3 · build step: count out the change for a sale.
use b1_ch03::{DENOMINATIONS, breakdown, label};

fn main() {
    // ANCHOR: main
    let due = 38_500; // ₱385.00
    let paid = 100_000; // a ₱1,000 bill
    let (counts, left) = breakdown(paid - due);
    println!("change: {}.{:02}", (paid - due) / 100, (paid - due) % 100);
    for (i, count) in counts.into_iter().enumerate() {
        if count > 0 {
            println!("  {count} x {}", label(DENOMINATIONS[i]));
        }
    }
    if left > 0 {
        println!("  {left} centavos not covered by a coin");
    }
    // ANCHOR_END: main
}
