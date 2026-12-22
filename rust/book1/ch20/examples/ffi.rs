//! Chapter 20 · calling C, and an unsafe read wrapped in a safe function.
use b1_ch20::{c_abs, c_length, sum_at};

fn main() {
    // ANCHOR: main
    println!("strlen: {}", c_length(c"Kape't Tinapay"));
    println!("abs:    {}", c_abs(-38_500));
    let amounts = [15_000, 8_500, 39_500];
    println!("sum_at [0, 2]: {:?}", sum_at(&amounts, &[0, 2]));
    println!("sum_at [0, 7]: {:?}", sum_at(&amounts, &[0, 7]));
    // ANCHOR_END: main
}
