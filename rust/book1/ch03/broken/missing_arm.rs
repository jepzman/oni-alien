fn bulk_discount_percent(quantity: u32) -> u32 {
    match quantity {
        0..=9 => 0,
        10..=49 => 5,
    }
}

fn main() {
    println!("{}", bulk_discount_percent(60));
}
