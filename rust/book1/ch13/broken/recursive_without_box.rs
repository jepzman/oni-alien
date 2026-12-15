enum Promo {
    PercentOff(i64),
    Then(Promo, Promo),
}

fn main() {
    let _p = Promo::PercentOff(10);
}
