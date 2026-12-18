use std::thread;

fn main() {
    let prices = vec![15_000, 8_500];
    let handle = thread::spawn(|| prices.iter().sum::<i64>());
    println!("{}", handle.join().unwrap());
}
