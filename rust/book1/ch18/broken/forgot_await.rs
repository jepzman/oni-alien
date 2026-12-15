async fn authorise(amount: i64) -> u64 {
    amount as u64 % 997
}

fn main() {
    let code: u64 = authorise(38_500);
    println!("{code}");
}
