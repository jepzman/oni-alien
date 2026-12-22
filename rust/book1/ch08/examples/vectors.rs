//! Chapter 8 · Vec: growing, reading safely, changing in place, sorting.
fn main() {
    // ANCHOR: vec
    let mut prices: Vec<i64> = Vec::new();
    prices.push(15_000);
    prices.push(8_500);
    prices.push(39_500);
    let also = vec![9_000, 12_000];
    prices.extend(also);

    println!("{} prices, first {}", prices.len(), prices[0]);
    println!("tenth: {:?}", prices.get(9)); // None instead of a panic

    for price in &mut prices {
        *price += 500; // a ₱5 rise on everything
    }
    prices.sort();
    prices.retain(|&p| p < 20_000); // keep only those under ₱200
    println!("{prices:?}");
    // ANCHOR_END: vec

    // ANCHOR: slice
    let morning = &prices[..2]; // a slice: a view into part of the Vec
    println!(
        "first two: {morning:?}, sum {}",
        morning.iter().sum::<i64>()
    );
    // ANCHOR_END: slice
}
