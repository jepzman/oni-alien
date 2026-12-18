use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Money(i64);

impl Add for Money {
    type Output = Money;
    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

fn main() {
    let total = Money(38_500);
    let with_tip = total + 5_000;
    println!("{with_tip:?}");
}
