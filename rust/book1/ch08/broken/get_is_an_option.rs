use std::collections::HashMap;

fn main() {
    let mut prices = HashMap::new();
    prices.insert(4_801_234_567_897_u64, 39_500_i64);
    let price: i64 = prices.get(&4_801_234_567_897);
    println!("{price}");
}
