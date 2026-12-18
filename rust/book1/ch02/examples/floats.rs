//! Chapter 2 · why the till never uses floating point for money.
fn main() {
    // ANCHOR: floats
    let sum = 0.1 + 0.2;
    println!("0.1 + 0.2 = {sum}");
    println!("equal to 0.3? {}", sum == 0.3);

    let mut drawer = 0.0;
    for _ in 0..10 {
        drawer += 0.10; // ten 10-centavo coins
    }
    println!("ten 0.10 coins = {drawer}");

    let mut drawer_centavos = 0;
    for _ in 0..10 {
        drawer_centavos += 10;
    }
    println!("ten 10-centavo coins = {drawer_centavos} centavos");
    // ANCHOR_END: floats
}
