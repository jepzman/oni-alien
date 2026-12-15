//! Chapter 9 · Result by hand: match on Ok and Err.
use b1_ch09::{parse_quantity, pay_cash};

fn main() {
    // ANCHOR: match
    for typed in ["3", " 12 ", "two", "0"] {
        match parse_quantity(typed) {
            Ok(quantity) => println!("{typed:?}: {quantity}"),
            Err(problem) => println!("{typed:?}: {problem}"),
        }
    }
    // ANCHOR_END: match

    // ANCHOR: helpers
    let change = pay_cash(38_500, 100_000).unwrap_or(0);
    println!("change: {change}");
    let short = pay_cash(38_500, 20_000);
    println!("is it ok? {}", short.is_ok());
    if let Err(problem) = short {
        println!("tell the cashier: {problem}");
    }
    // ANCHOR_END: helpers
}
