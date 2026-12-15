mod money {
    #[derive(Debug, Clone, Copy)]
    pub struct Money(i64);

    impl Money {
        pub fn pesos(p: i64) -> Money {
            Money(p * 100)
        }
    }
}

fn main() {
    let mut price = money::Money::pesos(150);
    price.0 = 15_049; // "just this once"
    println!("{price:?}");
}
