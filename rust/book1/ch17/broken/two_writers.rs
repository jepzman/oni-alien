use std::thread;

fn main() {
    let mut drawer = 0;
    thread::scope(|s| {
        s.spawn(|| drawer += 15_000);
        s.spawn(|| drawer += 8_500);
    });
    println!("{drawer}");
}
