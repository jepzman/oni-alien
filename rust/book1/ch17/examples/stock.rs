//! Chapter 17 · four tills, one shelf of 1,000 units.
use b1_ch17::{sell_from_tills, total_in_parallel};

fn main() {
    // ANCHOR: main
    let (sold, refused, left) = sell_from_tills(1_000, 4, 300);
    println!("sold {sold}, refused {refused}, left {left}");

    let day: Vec<i64> = (1..=1_000).map(|n| n * 100).collect();
    println!("day's total: {}", total_in_parallel(&day, 4));
    // ANCHOR_END: main
}
