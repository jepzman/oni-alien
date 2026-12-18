fn main() {
    let amounts = [15_000, 8_500, 39_500];
    let last = amounts.get_unchecked(2);
    println!("{last}");
}
