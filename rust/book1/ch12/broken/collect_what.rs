fn main() {
    let prices = [15_000, 8_500, 39_500];
    let cheap = prices.iter().filter(|&&p| p < 20_000).collect();
    println!("{cheap:?}");
}
