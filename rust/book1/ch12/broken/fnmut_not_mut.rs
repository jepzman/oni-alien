fn main() {
    let mut running = 0;
    let ring_up = |amount: i64| running += amount;
    ring_up(15_000);
    println!("{running}");
}
